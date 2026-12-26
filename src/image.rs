//! RGB8 storage, integer geometry and JPEG I/O. The same composition is
//! used for preview and capture. Preserve a whole sensor frame by default.
use serde::{Deserialize, Serialize};
use std::{io, io::Cursor};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Aspect {
    #[default]
    Sensor,
    Classic,
    Square,
    Wide,
}
impl Aspect {
    pub const ALL: [Self; 4] = [Self::Sensor, Self::Classic, Self::Square, Self::Wide];
    pub fn label(self) -> &'static str {
        match self {
            Self::Sensor => "Full",
            Self::Classic => "3:4",
            Self::Square => "1:1",
            Self::Wide => "9:16",
        }
    }
    pub fn next(self) -> Self {
        Self::ALL[(self as usize + 1) % 4]
    }
    pub fn fit(self, w: usize, h: usize) -> (usize, usize) {
        let (a, b) = match self {
            Self::Sensor => return (w, h),
            Self::Classic => (3, 4),
            Self::Square => (1, 1),
            Self::Wide => (9, 16),
        };
        let (a, b) = if w > h { (b, a) } else { (a, b) };
        (w.min(h * a / b).max(1), h.min(w * b / a).max(1))
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Crop {
    pub aspect: Aspect,
    pub rotate: u8,
    pub mirror: bool,
    /// Hundredths. Unit magnification is 100.
    pub zoom: u16,
    /// Center relative to the frame, in thousandths.
    pub center: [i32; 2],
}
impl Default for Crop {
    fn default() -> Self {
        Self {
            aspect: Aspect::Sensor,
            rotate: 0,
            mirror: false,
            zoom: 100,
            center: [500; 2],
        }
    }
}
impl Crop {
    pub fn rect(self, sw: usize, sh: usize) -> (usize, usize, usize, usize) {
        let (w, h) = if self.rotate.is_multiple_of(2) {
            (sw, sh)
        } else {
            (sh, sw)
        };
        let (cw, ch) = self.aspect.fit(w, h);
        let scale = |n: usize| (n * 100 / self.zoom.clamp(100, 600) as usize).max(1);
        let (cw, ch) = (scale(cw), scale(ch));
        let origin = |c: i32, n: usize, span: usize| {
            ((c.clamp(0, 1000) as usize * n / 1000).saturating_sub(span / 2)).min(n - span)
        };
        (
            origin(self.center[0], w, cw),
            origin(self.center[1], h, ch),
            cw,
            ch,
        )
    }
    pub fn turn(&mut self) {
        self.rotate = (self.rotate + 1) % 4;
        self.center = [1000 - self.center[1], self.center[0]];
        if self.mirror {
            self.center = [1000 - self.center[0], 1000 - self.center[1]]
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Photo {
    pub w: usize,
    pub h: usize,
    pub rgb: Vec<u8>,
}
impl Photo {
    pub fn new(w: usize, h: usize) -> Self {
        Self {
            w,
            h,
            rgb: vec![0; 3 * w * h],
        }
    }
    pub fn aspect_fit(&self, w: usize, h: usize) -> (usize, usize) {
        (
            w.min(h * self.w / self.h).max(1),
            h.min(w * self.h / self.w).max(1),
        )
    }
    pub fn pixel(&self, x: usize, y: usize) -> u32 {
        let i = (y * self.w + x) * 3;
        u32::from_be_bytes([255, self.rgb[i], self.rgb[i + 1], self.rgb[i + 2]])
    }
    /// Crop and orient before resampling. Center samples keep the framing
    /// identical between the camera, the editor and the resulting JPEG.
    pub fn compose(&self, c: Crop, max: usize) -> Self {
        let (x0, y0, cw, ch) = c.rect(self.w, self.h);
        let l = cw.max(ch);
        let (w, h) = if max >= l {
            (cw, ch)
        } else {
            ((cw * max / l).max(1), (ch * max / l).max(1))
        };
        if (w, h) == (self.w, self.h) && c.rotate == 0 && !c.mirror {
            return self.clone();
        }
        let mut out = Self::new(w, h);
        let cols: Vec<_> = (0..w)
            .map(|i| {
                let k = x0 + (2 * i + 1) * cw / (2 * w);
                if c.mirror {
                    (if c.rotate.is_multiple_of(2) {
                        self.w
                    } else {
                        self.h
                    }) - 1
                        - k
                } else {
                    k
                }
            })
            .collect();
        for (j, row) in out.rgb.chunks_exact_mut(w * 3).enumerate() {
            let y = y0 + (2 * j + 1) * ch / (2 * h);
            for (dst, &x) in row.as_chunks_mut::<3>().0.iter_mut().zip(&cols) {
                let (sx, sy) = match c.rotate % 4 {
                    0 => (x, y),
                    1 => (y, self.h - 1 - x),
                    2 => (self.w - 1 - x, self.h - 1 - y),
                    _ => (self.w - 1 - y, x),
                };
                let offset = 3 * (sy * self.w + sx);
                dst.copy_from_slice(&self.rgb[offset..offset + 3]);
            }
        }
        out
    }
    pub fn jpeg(&self, quality: u8) -> io::Result<Vec<u8>> {
        if self.w == 0
            || self.h == 0
            || self.w > 65535
            || self.h > 65535
            || self.rgb.len() != self.w * self.h * 3
        {
            return Err(io::Error::other("Invalid image dimensions"));
        }
        let mut bytes = Vec::with_capacity(self.w * self.h / 3);
        let mut enc = jpeg_encoder::Encoder::new(&mut bytes, quality.clamp(1, 100));
        if quality >= 95 {
            enc.set_sampling_factor(jpeg_encoder::SamplingFactor::F_1_1);
        }
        enc.encode(
            &self.rgb,
            self.w as u16,
            self.h as u16,
            jpeg_encoder::ColorType::Rgb,
        )
        .map_err(|e| io::Error::other(e.to_string()))?;
        Ok(bytes)
    }
    pub fn decode(bytes: &[u8], max: u16) -> io::Result<Self> {
        let err =
            |e: jpeg_decoder::Error| io::Error::new(io::ErrorKind::InvalidData, e.to_string());
        let bad = || io::Error::new(io::ErrorKind::InvalidData, "Invalid JPEG");
        let mut dec = jpeg_decoder::Decoder::new(Cursor::new(bytes));
        dec.read_info().map_err(err)?;
        let info = dec.info().ok_or_else(bad)?;
        let w = info.width as usize;
        let h = info.height as usize;
        if w == 0 || h == 0 || w * h > 24_000_000 {
            return Err(bad());
        }
        if max > 0 && w.max(h) > max as usize {
            let small = |size: usize| ((size * max as usize / w.max(h)).max(1)) as u16;
            dec.scale(small(w), small(h)).map_err(err)?;
        }
        let data = dec.decode().map_err(err)?;
        let info = dec.info().ok_or_else(bad)?;
        let rgb = match info.pixel_format {
            jpeg_decoder::PixelFormat::RGB24 => data,
            jpeg_decoder::PixelFormat::L8 => data.into_iter().flat_map(|x| [x; 3]).collect(),
            _ => return Err(bad()),
        };
        let img = Self {
            rgb,
            w: info.width as usize,
            h: info.height as usize,
        };
        if img.w * img.h * 3 != img.rgb.len() {
            return Err(bad());
        }
        if max != 0 && img.w.max(img.h) > max as usize {
            Ok(img.compose(Crop::default(), max as usize))
        } else {
            Ok(img)
        }
    }
}
