//! The phone sends a rotated Bayer mosaic. This step stops at display RGB.
//! No tone preset, artificial detail, smoothing, grain or vignetting is here.
use crate::image::Photo;
use std::{io, sync::OnceLock};
type Lut = [[u8; 1024]; 3];

#[derive(Clone, Debug)]
pub struct Sensor {
    pub width: usize,
    pub height: usize,
    pub stride: usize,
    pub format: u32,
    pub id: u32,
    pub data: Vec<u8>,
}

impl Sensor {
    /// VCF1 is the public VioletOS camera frame format. A packet may be a
    /// status notification with no pixels, or a torn frame to skip.
    pub fn packet(bytes: &[u8]) -> io::Result<Option<Self>> {
        if bytes.len() < 32 || bytes[..4] != *b"VCF1" {
            return Err(io::Error::other("Bad camera header"));
        }
        let field = |n: usize| u32::from_le_bytes(bytes[n * 4..n * 4 + 4].try_into().unwrap());
        let state = field(7);
        if state & 255 == 3 {
            return Err(io::Error::other("Camera failed"));
        }
        if state & 255 != 2 || state & (1 << 31) != 0 {
            return Ok(None);
        }
        let raw = Self {
            width: field(2) as usize,
            height: field(3) as usize,
            stride: field(4) as usize,
            format: field(5),
            id: field(6),
            data: bytes[32..].to_vec(),
        };
        raw.validate()?;
        Ok(Some(raw))
    }
    pub fn validate(&self) -> io::Result<()> {
        let (w, h) = (self.width, self.height);
        if !(4..=4096).contains(&w)
            || !(4..=4096).contains(&h)
            || w % 2 != 0
            || h % 2 != 0
            || w * h > 4_194_304
            || self.format >> 8 > 3
        {
            return Err(io::Error::other("Invalid sensor size or mosaic"));
        }
        let row = match self.format & 255 {
            1 => w,
            2 if w % 4 == 0 => w / 4 * 5,
            _ => return Err(io::Error::other("Unknown sensor format")),
        };
        if self.stride < row || self.stride > 16384 || self.data.len() < self.stride * h {
            return Err(io::Error::other("Short sensor frame"));
        }
        Ok(())
    }
    /// Camera black level and fixed daylight gains. Keep the full ten bits
    /// until the final transfer into JPEG's eight-bit sRGB representation.
    fn transfer(&self) -> &'static Lut {
        static TABLES: [OnceLock<Lut>; 4] = [const { OnceLock::new() }; 4];
        let i = match self.id {
            0x5153 => 0,
            0x38ee => 1,
            0x0846 => 2,
            _ => 3,
        };
        TABLES[i].get_or_init(|| self.create_transfer())
    }
    fn create_transfer(&self) -> Lut {
        let (black, gains) = match self.id {
            0x5153 => (64., [1., 1., 1.]), // QEMU produces balanced RGB bars.
            0x38ee => (64., [1.78, 1., 1.55]),
            0x0846 => (64., [1.58, 1., 1.68]),
            _ => (64., [1.60, 1., 1.60]),
        };
        std::array::from_fn(|c| {
            std::array::from_fn(|i| {
                let x = (((i as f32 - black) * gains[c]) / (1023. - black)).clamp(0., 1.);
                let srgb = if x <= 0.0031308 {
                    x * 12.92
                } else {
                    1.055 * x.powf(1. / 2.4) - 0.055
                };
                (srgb * 255. + 0.5) as u8
            })
        })
    }
    #[inline]
    fn at(&self, x: usize, y: usize) -> u16 {
        if self.format & 255 == 1 {
            self.data[y * self.stride + x] as u16 * 4
        } else {
            let group = y * self.stride + x / 4 * 5;
            let lo = (self.data[group + 4] >> (2 * (x % 4))) & 3;
            self.data[group + x % 4] as u16 * 4 + lo as u16
        }
    }
    /// Cheap preview uses one sample from each 2x2 cell. The shutter keeps
    /// the very same raw frame for full-resolution bilinear reconstruction.
    pub fn render(&self, preview: bool) -> io::Result<Photo> {
        self.validate()?;
        let step = if preview { 2 } else { 1 };
        let (w, h) = (self.width, self.height);
        let mut photo = Photo::new(h / step, w / step);
        let red = (self.format >> 8) as usize;
        let lut = self.transfer();
        for row in 0..photo.h {
            let x = row * step;
            let left = if x == 0 { 1 } else { x - 1 };
            let right = if x + 1 == w { w - 2 } else { x + 1 };
            for col in 0..photo.w {
                let y = h - step - col * step;
                let channels = if preview {
                    let px = [
                        self.at(x, y),
                        self.at(x + 1, y),
                        self.at(x, y + 1),
                        self.at(x + 1, y + 1),
                    ];
                    [
                        px[red],
                        (px[red ^ 1] + px[red ^ 2]).div_ceil(2),
                        px[red ^ 3],
                    ]
                } else {
                    let up = if y == 0 { 1 } else { y - 1 };
                    let down = if y + 1 == h { h - 2 } else { y + 1 };
                    let val = self.at(x, y);
                    let horiz = self.at(left, y) + self.at(right, y);
                    let vert = self.at(x, up) + self.at(x, down);
                    let parity = red ^ ((y & 1) * 2 + (x & 1));
                    if parity == 0 || parity == 3 {
                        let cross = (horiz + vert + 2) / 4;
                        let diag = (self.at(left, up)
                            + self.at(left, down)
                            + self.at(right, up)
                            + self.at(right, down)
                            + 2)
                            / 4;
                        if parity == 0 {
                            [val, cross, diag]
                        } else {
                            [diag, cross, val]
                        }
                    } else if parity == 1 {
                        [horiz.div_ceil(2), val, vert.div_ceil(2)]
                    } else {
                        [vert.div_ceil(2), val, horiz.div_ceil(2)]
                    }
                };
                let at = (row * photo.w + col) * 3;
                for i in 0..3 {
                    photo.rgb[at + i] = lut[i][channels[i] as usize]
                }
            }
        }
        Ok(photo)
    }
}
