//! Specialty emulsions. A film owns exactly one optional look, on top of
//! its regular grade. All sampling uses visible-light RGB. No temperature
//! measurement or non-visible sensor data is implied.
use crate::{
    film::{hash, N},
    image::Photo,
    wrap::{Hsv, Print},
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Look {
    #[default]
    Off,
    Heat,
    Infrared,
    Mono,
    Warp,
    Retro,
    Duotone,
    Prism,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Effect {
    pub kind: Look,
    pub params: [i16; 4],
}
impl Default for Effect {
    fn default() -> Self {
        Self::new(Look::Off)
    }
}
pub const FIELDS: [usize; 4] = [N, N + 1, N + 2, N + 3];
#[derive(Clone, Copy)]
pub struct Param {
    pub label: &'static str,
    pub low: i16,
    pub high: i16,
    pub start: i16,
}
impl Param {
    fn new(label: &'static str, low: i16, high: i16, start: i16) -> Self {
        Self {
            label,
            low,
            high,
            start,
        }
    }
    fn amount(label: &'static str, start: i16) -> Self {
        Self::new(label, 0, 100, start)
    }
    fn signed(label: &'static str, start: i16) -> Self {
        Self::new(label, -100, 100, start)
    }
    fn angle(label: &'static str, start: i16) -> Self {
        Self::new(label, 0, 360, start)
    }
}
const PALETTES: [&str; 5] = ["Thermal", "Glacier", "Iron", "Spectrum", "Night"];
const FILTERS: [&str; 6] = ["Neutral", "Yellow", "Orange", "Red", "Green", "Blue"];
const HEAT: [[u32; 6]; 5] = [
    [0x09032d, 0x311694, 0xa41a88, 0xf64037, 0xffb520, 0xffffdc],
    [0x07071d, 0x142e6d, 0x1651a3, 0x00abba, 0x79f4d4, 0xf7fffc],
    [0x050209, 0x43113f, 0x99223c, 0xef6125, 0xffbd4f, 0xfff6c9],
    [0x071072, 0x065dfa, 0x05eccc, 0x94f42d, 0xff9928, 0xb00737],
    [0x000405, 0x032220, 0x073f32, 0x128956, 0x64ec85, 0xe5ffbf],
];
const MONO: [[i32; 3]; 6] = [
    [54, 183, 19],
    [105, 137, 14],
    [161, 87, 8],
    [208, 40, 8],
    [22, 225, 9],
    [20, 84, 152],
];
impl Look {
    pub const ALL: [Self; 8] = [
        Self::Off,
        Self::Heat,
        Self::Infrared,
        Self::Mono,
        Self::Warp,
        Self::Retro,
        Self::Duotone,
        Self::Prism,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Self::Off => "Original",
            Self::Heat => "Heat",
            Self::Infrared => "Infrared",
            Self::Mono => "B & W",
            Self::Warp => "Warp",
            Self::Retro => "Retro",
            Self::Duotone => "Duotone",
            Self::Prism => "Prism",
        }
    }
    pub fn caption(self) -> &'static str {
        match self {
            Self::Off => "Keep just the film adjustments.",
            Self::Heat => "False color based on visible brightness.",
            Self::Infrared => "Simulated infrared in visible light.",
            Self::Mono => "Shape tones with a colored lens filter.",
            Self::Warp => "Bend a lens or twist the frame.",
            Self::Retro => "Soft light, color bleed and scan lines.",
            Self::Duotone => "Remap shadows and light to two inks.",
            Self::Prism => "Separate red and blue around the edges.",
        }
    }
    pub fn stock(self) -> (&'static str, &'static str, u32, Print) {
        match self {
            Self::Off => ("Original", "RGB", 0xffc6c7ca, Print::Plain),
            Self::Heat => ("Heat", "HTR", 0xffff724d, Print::Ray),
            Self::Infrared => ("Infrared", "IFR", 0xffff688f, Print::Bloom),
            Self::Mono => ("Black & White", "B&W", 0xffececea, Print::Check),
            Self::Warp => ("Warp", "WRP", 0xff9a84ea, Print::Halo),
            Self::Retro => ("Retro", "VHS", 0xffeac277, Print::Stripe),
            Self::Duotone => ("Duotone", "DUO", 0xff89e7bc, Print::Dot),
            Self::Prism => ("Prism", "RGB", 0xff8bdcff, Print::Tide),
        }
    }
    pub fn controls(self) -> [Param; 4] {
        use Param as P;
        let mix = P::amount("Mix", 100);
        match self {
            Self::Off => [mix; 4],
            Self::Heat => [
                mix,
                P::new("Palette", 0, 4, 0),
                P::signed("Heat", 0),
                P::amount("Bands", 0),
            ],
            Self::Infrared => [
                mix,
                P::amount("Foliage", 85),
                P::amount("Sky", 58),
                P::amount("Blush", 68),
            ],
            Self::Mono => [
                mix,
                P::new("Filter", 0, 5, 0),
                P::signed("Depth", 16),
                P::signed("Tone", 0),
            ],
            Self::Warp => [
                mix,
                P::signed("Bend", 56),
                P::signed("Twist", 22),
                P::new("Radius", 10, 100, 96),
            ],
            Self::Retro => [
                mix,
                P::amount("Glow", 47),
                P::amount("Bleed", 32),
                P::amount("Lines", 17),
            ],
            Self::Duotone => [
                mix,
                P::angle("Shadows", 243),
                P::angle("Lights", 31),
                P::signed("Balance", 0),
            ],
            Self::Prism => [
                mix,
                P::amount("Split", 48),
                P::angle("Angle", 18),
                P::amount("Falloff", 62),
            ],
        }
    }
}
impl Effect {
    pub fn new(kind: Look) -> Self {
        Self {
            kind,
            params: kind.controls().map(|v| v.start),
        }
    }
    pub fn valid(&self) -> bool {
        self.params
            .iter()
            .zip(self.kind.controls())
            .all(|(v, p)| (p.low..=p.high).contains(v))
    }
    pub fn value(&self, i: usize) -> String {
        let v = self.params[i];
        let info = self.kind.controls()[i];
        match (self.kind, i) {
            (Look::Heat, 1) => PALETTES[v as usize].into(),
            (Look::Mono, 1) => FILTERS[v as usize].into(),
            _ if info.high == 360 => format!("{v}°"),
            _ if info.low < 0 => format!("{v:+}"),
            _ => format!("{v}%"),
        }
    }
    pub fn vary(&mut self, seed: u32, locks: u16) {
        for (i, p) in self.kind.controls().into_iter().enumerate() {
            if locks & (1 << (N + i)) != 0 {
                continue;
            }
            let (lo, hi) = match (self.kind, i) {
                (_, 0) => (70, 100),
                (Look::Heat, 2) => (-38, 34),
                (Look::Retro, 3) => (4, 49),
                (Look::Warp, 3) => (55, 100),
                (Look::Mono, 2) | (Look::Duotone, 3) => (-40, 56),
                _ => (p.low, p.high),
            };
            self.params[i] = lo + (hash(seed ^ ((i + 19) as u32)) % (hi - lo + 1) as u32) as i16;
        }
    }
    pub fn apply(self, photo: &mut Photo, strength: i16) {
        if self.kind == Look::Off || self.params[0] == 0 || strength <= 0 || !self.valid() {
            return;
        }
        let [mix, a, b, c] = self.params.map(i32::from);
        let amount = (mix * strength as i32 * 256 + 5000) / 10000;
        match self.kind {
            Look::Heat | Look::Mono | Look::Duotone => {
                let weights = if self.kind == Look::Mono {
                    MONO[a as usize]
                } else {
                    MONO[0]
                };
                let lut = self.ramp();
                for p in photo.rgb.as_chunks_mut::<3>().0 {
                    let v = (p[0] as i32 * weights[0]
                        + p[1] as i32 * weights[1]
                        + p[2] as i32 * weights[2])
                        >> 8;
                    mix_pixel(p, lut[v as usize], amount);
                }
            }
            Look::Infrared => infrared(photo, amount, a, b, c),
            Look::Warp => warp(photo, amount, a, b, c),
            Look::Retro => retro(photo, amount, a, b, c),
            Look::Prism => prism(photo, amount, a, b, c),
            Look::Off => {}
        }
    }
    fn ramp(self) -> [[u8; 3]; 256] {
        let [_, a, b, c] = self.params;
        let dark = hue(a, 0.76, 0.25);
        let light = hue(b, 0.41, 1.);
        std::array::from_fn(|i| {
            let v = i as f32 / 255.;
            match self.kind {
                Look::Heat => {
                    let mut v = (v + b as f32 * 0.005).clamp(0., 1.);
                    if c > 0 {
                        let bands = 2. + (1. - c as f32 / 100.).powi(3) * 126.;
                        v = (v * bands).round() / bands;
                    }
                    rgb(palette(&HEAT[a as usize], v))
                }
                Look::Mono => {
                    let l = 128. + (i as f32 - 128.) * (1. + b as f32 / 120.);
                    let sepia = c as f32 * 0.32 * 4. * v * (1. - v);
                    [l + sepia, l + sepia * 0.11, l - sepia].map(|x| x.round() as u8)
                }
                Look::Duotone => rgb(crate::draw::lerp(
                    dark,
                    light,
                    v + 4. * v * (1. - v) * c as f32 * 0.0025,
                )),
                _ => [i as u8; 3],
            }
        })
    }
}
fn rgb(c: u32) -> [u8; 3] {
    let [_, r, g, b] = c.to_be_bytes();
    [r, g, b]
}
fn hue(a: i16, s: f32, v: f32) -> u32 {
    Hsv([(a as f32 / 360.).rem_euclid(1.), s, v]).rgb()
}
fn palette(colors: &[u32], t: f32) -> u32 {
    let k = t.clamp(0., 1.) * (colors.len() - 1) as f32;
    let i = (k as usize).min(colors.len() - 2);
    crate::draw::lerp(colors[i], colors[i + 1], k - i as f32)
}
#[inline(always)]
fn mix_pixel(p: &mut [u8], out: [u8; 3], amount: i32) {
    for (old, v) in p.iter_mut().zip(out) {
        *old = ((*old as i32 * (256 - amount) + v as i32 * amount + 128) >> 8) as u8
    }
}
fn infrared(photo: &mut Photo, amount: i32, foliage: i32, sky: i32, blush: i32) {
    // A visible-green mask emulates the light foliage of infrared film.
    // Keep neutral areas neutral and weight blue sky independently.
    for p in photo.rgb.as_chunks_mut::<3>().0 {
        let (r, g, b) = (p[0] as i32, p[1] as i32, p[2] as i32);
        let leaves = ((g - b).max(0) * 3 + (g - r).max(0) * 4).min(255) * foliage / 100;
        let blue = ((b - r).max(0) * 2 + (b - g).max(0)).min(255) * sky / 100;
        let y = (r * 51 + g * 187 + b * 18) >> 8;
        let base = (y + (y - 100) / 6 - blue * 3 / 5 + leaves * 3 / 5).clamp(0, 255);
        let red = leaves * blush / 100;
        let tint = blue / 3;
        let out = [
            base + red / 2 - tint,
            base - red * 4 / 5 + tint / 2,
            base - red / 2 + tint,
        ];
        mix_pixel(p, out.map(|v| v.clamp(0, 255) as u8), amount)
    }
}

#[inline]
fn at(v: f32, size: usize) -> (usize, usize, i32) {
    let x = v.clamp(0., (size - 1) as f32);
    let low = x as usize;
    (
        low,
        (low + 1).min(size - 1),
        ((x - low as f32) * 256.) as i32,
    )
}
#[inline]
fn bilinear(a: u8, b: u8, c: u8, d: u8, tx: i32, ty: i32) -> u8 {
    let top = (256 - tx) * a as i32 + tx * b as i32;
    let bottom = (256 - tx) * c as i32 + tx * d as i32;
    ((top * (256 - ty) + bottom * ty + 32768) >> 16) as u8
}
fn warp(photo: &mut Photo, amount: i32, bend: i32, twist: i32, range: i32) {
    if bend == 0 && twist == 0 {
        return;
    }
    let (w, h) = (photo.w, photo.h);
    let x0 = (w - 1) as f32 * 0.5;
    let y0 = (h - 1) as f32 * 0.5;
    let radius = w.min(h) as f32 * range as f32 * 0.005;
    if radius < 1. {
        return;
    }
    let factor = 1024. / (radius * radius);
    // Precompute polar coordinates by squared distance. Feather both
    // displacement and rotation to zero at the edge of the lens.
    let table: Vec<_> = (0..1024)
        .map(|i| {
            let k = (1. - i as f32 / 1024.).powi(2) * amount as f32 / 256.;
            let scale = 1. - bend as f32 * 0.008 * k;
            let (s, c) = (twist as f32 * 0.038 * k).sin_cos();
            (scale * c, scale * s)
        })
        .collect();
    let src = photo.rgb.clone();
    let left = (x0 - radius).max(0.) as usize;
    let right = ((x0 + radius).ceil() as usize + 1).min(w);
    for y in (y0 - radius).max(0.) as usize..((y0 + radius).ceil() as usize + 1).min(h) {
        let dy = y as f32 - y0;
        for x in left..right {
            let dx = x as f32 - x0;
            let Some(&(c, s)) = table.get(((dx * dx + dy * dy) * factor) as usize) else {
                continue;
            };
            let (l, r, u) = at(x0 + c * dx - s * dy, w);
            let (t, b, v) = at(y0 + s * dx + c * dy, h);
            let i = (y * w + x) * 3;
            for channel in 0..3 {
                let value = |x, y| src[(y * w + x) * 3 + channel];
                photo.rgb[i + channel] =
                    bilinear(value(l, t), value(r, t), value(l, b), value(r, b), u, v)
            }
        }
    }
}

fn prism(photo: &mut Photo, amount: i32, split: i32, angle: i32, falloff: i32) {
    if split == 0 {
        return;
    }
    let (w, h) = (photo.w, photo.h);
    let length = w.min(h) as f32 * 0.00055 * split as f32;
    let (dy, dx) = (angle as f32).to_radians().sin_cos();
    let factor = falloff as f32 * 0.01;
    let source = photo.rgb.clone();
    let axis = |i: usize, n: usize| ((i as f32 + 0.5) * 2. / n as f32 - 1.).powi(2);
    let horizontal: Vec<_> = (0..w).map(|x| axis(x, w)).collect();
    for (y, row) in photo.rgb.chunks_exact_mut(w * 3).enumerate() {
        let v = axis(y, h);
        for (x, p) in row.as_chunks_mut::<3>().0.iter_mut().enumerate() {
            let dist = length * (1. - factor + factor * (horizontal[x] + v).min(1.));
            let sample = |direction: f32, ch: usize| {
                let (l, r, u) = at(x as f32 + dx * dist * direction, w);
                let (t, b, v) = at(y as f32 + dy * dist * direction, h);
                let value = |x, y| source[(y * w + x) * 3 + ch];
                bilinear(value(l, t), value(r, t), value(l, b), value(r, b), u, v)
            };
            let out = [sample(1., 0), p[1], sample(-1., 2)];
            mix_pixel(p, out, amount);
        }
    }
}

fn retro(photo: &mut Photo, amount: i32, glow: i32, bleed: i32, lines: i32) {
    let (w, h) = (photo.w, photo.h);
    // A small highlight mask, softened and bilinearly expanded. One row
    // of RGB scratch space is enough for the horizontal tape misalignment.
    let block = (w.min(h) / 46).max(1);
    let (bw, bh) = (w.div_ceil(block), h.div_ceil(block));
    let mut light = vec![0u8; bw * bh];
    if glow != 0 {
        for ty in 0..bh {
            for tx in 0..bw {
                let mut sum = 0;
                let mut n = 0;
                for y in ty * block..((ty + 1) * block).min(h) {
                    for x in tx * block..((tx + 1) * block).min(w) {
                        let i = (y * w + x) * 3;
                        let v = (photo.rgb[i] as i32
                            + photo.rgb[i + 1] as i32 * 2
                            + photo.rgb[i + 2] as i32)
                            / 4;
                        sum += (v - 154).max(0);
                        n += 1
                    }
                }
                light[ty * bw + tx] = (sum / n) as u8;
            }
        }
        let old = light.clone();
        for (i, value) in light.iter_mut().enumerate() {
            let (x, y) = (i % bw, i / bw);
            let row = |y: usize| {
                old[y * bw + x.saturating_sub(1)] as i32
                    + 2 * old[y * bw + x] as i32
                    + old[y * bw + (x + 1).min(bw - 1)] as i32
            };
            *value =
                ((row(y.saturating_sub(1)) + 2 * row(y) + row((y + 1).min(bh - 1))) / 16) as u8;
        }
    }
    let grid = |i: usize, n| at((i as f32 + 0.5) / block as f32 - 0.5, n);
    let column: Vec<_> = (0..w).map(|x| grid(x, bw)).collect();
    let shift = (w * bleed as usize + 4999) / 10000;
    let pitch = (h / 190).max(3);
    let mut src = vec![0u8; w * 3];
    for (y, row) in photo.rgb.chunks_exact_mut(w * 3).enumerate() {
        let (t, b, v) = grid(y, bh);
        src.copy_from_slice(row);
        let gain = if y % pitch < pitch / 3 {
            256 - lines
        } else {
            256
        };
        for (x, p) in row.as_chunks_mut::<3>().0.iter_mut().enumerate() {
            let (l, r, u) = column[x];
            let halo = bilinear(
                light[t * bw + l],
                light[t * bw + r],
                light[b * bw + l],
                light[b * bw + r],
                u,
                v,
            ) as i32
                * glow
                / 100;
            let red = src[3 * x.saturating_sub(shift)] as i32;
            let green = src[3 * x + 1] as i32;
            let blue = src[3 * (x + shift).min(w - 1) + 2] as i32;
            let out = [
                ((red * 227) >> 8) + 20 + halo,
                ((green * 217) >> 8) + 17 + halo / 2,
                ((blue * 202) >> 8) + 29 + halo / 4,
            ];
            mix_pixel(p, out.map(|n| ((n * gain) >> 8).min(255) as u8), amount)
        }
    }
}

// The track is calibrated in the same units as the effect. Categorical
// choices use stepped swatches at their exact detents.
impl Effect {
    pub fn swatch(self, index: usize, t: f32) -> u32 {
        use crate::draw::lerp;
        let angle = (t * 360.).round() as i16;
        let wheel = |a| hue(a, 0.72, 1.);
        let ramp = |colors: &[u32]| palette(colors, t);
        match (self.kind, index) {
            (_, 0) => lerp(0xff45434a, self.kind.stock().2, t),
            (Look::Heat, 1) => HEAT[(t * 4.).round() as usize][3] | 0xff000000,
            (Look::Heat, 2) => ramp(&HEAT[self.params[1] as usize]),
            (Look::Heat, 3) => palette(&HEAT[self.params[1] as usize], (t * 11.).floor() / 11.),
            (Look::Infrared, 1) => ramp(&[0x31573f, 0x9aa363, 0xffeef6]),
            (Look::Infrared, 2) => ramp(&[0xbce8e9, 0x266093, 0x0d102e]),
            (Look::Infrared, 3) => ramp(&[0xfaf5ef, 0xe497ae, 0xe62c67]),
            (Look::Mono, 1) => [
                0xffc9c9c9, 0xffffd742, 0xffff842a, 0xffe43731, 0xff58bd78, 0xff4b81ed,
            ][(t * 5.).round() as usize],
            (Look::Mono, 2) => ramp(&[0x817e82, 0xeeeef2, 0x19191c]),
            (Look::Mono, 3) => ramp(&[0x5c86ae, 0xe6e4e7, 0xd09d63]),
            (Look::Warp, 1) => ramp(&[0x503ca7, 0xdbcbff, 0x7b4bc7]),
            (Look::Warp, 2) => ramp(&[0x2f7398, 0x33333d, 0xd378a6]),
            (Look::Warp, 3) => ramp(&[0x26202e, 0xbba2fa]),
            (Look::Retro, 1) => ramp(&[0x34232b, 0xc18462, 0xffefc6]),
            (Look::Retro, 2) => ramp(&[0x353744, 0xca6e63, 0x76f7ef]),
            (Look::Retro, 3) => ramp(&[0xd2c3b3, 0x6e686a, 0x2b292c]),
            (Look::Duotone, 1) => hue(angle, 0.83, 0.64),
            (Look::Duotone, 2) => hue(angle, 0.42, 1.),
            (Look::Duotone, 3) => lerp(
                hue(self.params[1], 0.76, 0.25),
                hue(self.params[2], 0.41, 1.),
                t,
            ),
            (Look::Prism, 1) => ramp(&[0x48404f, 0xff5548, 0x97e4ff]),
            (Look::Prism, 2) => wheel(angle),
            (Look::Prism, 3) => ramp(&[0xc7beff, 0x75589c, 0x242332]),
            _ => 0xff808086,
        }
    }
    pub fn bands(self, i: usize, t: f32, v: f32) -> Option<u32> {
        use crate::draw::blend;
        match (self.kind, i) {
            (Look::Heat, 1) => Some(palette(&HEAT[(t * 4.).round() as usize], 1. - v)),
            (Look::Warp, 1 | 2) => {
                let wave = if i == 1 {
                    (2. * t - 1.) * (v - 0.5).powi(2) * 1.6
                } else {
                    (t - 0.5) * (v - 0.5) * 1.9
                };
                if ((t * 20. + wave).rem_euclid(1.)) < 0.10 {
                    Some(0x75ffffff)
                } else {
                    None
                }
            }
            (Look::Retro, 3) if (v * 7.).fract() < 0.35 => {
                Some(blend(self.swatch(i, t), 0xff0a0811, (t * 231.) as u32))
            }
            _ => None,
        }
    }
}
