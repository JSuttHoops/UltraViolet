//! A recipe is a set of controls, never a program. Reusing a recipe preserves
//! the grading. Each shutter press gets an independent, reproducible grain seed.
use crate::{
    effects::{Effect, Look},
    wrap::{Art, Print},
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum Mode {
    #[default]
    Film,
    Both,
    // Keep the serialized key used by existing albums, settings and exports.
    Clean,
}
impl Mode {
    pub const ORDER: [Self; 3] = [Self::Both, Self::Film, Self::Clean];
    pub fn label(self) -> &'static str {
        match self {
            Self::Film => "Film",
            Self::Both => "Both",
            Self::Clean => "Unprocessed",
        }
    }
}

pub const CLASSICS: usize = 8;
pub const LABELS: [&str; 11] = [
    "Strength",
    "Exposure",
    "Contrast",
    "Warmth",
    "Tint",
    "Color",
    "Shadows",
    "Highlights",
    "Fade",
    "Grain",
    "Vignette",
];
pub const N: usize = LABELS.len();
pub const NEUTRAL: [i16; N] = [100, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
pub fn range(i: usize) -> (i16, i16) {
    if i == 0 || i >= 8 {
        (0, 100)
    } else {
        (-100, 100)
    }
}
pub fn value(i: usize, v: i16) -> String {
    match i {
        1 if v == 0 => "0.00 EV".into(),
        1 => format!("{:+.2} EV", v as f32 / 50.),
        0 | 8.. => format!("{v}%"),
        _ if v != 0 => format!("{v:+}"),
        _ => "0".into(),
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Film {
    pub name: String,
    pub code: String,
    pub paper: u32,
    #[serde(default)]
    pub art: Art,
    #[serde(default)]
    pub effect: Effect,
    pub knobs: [i16; N],
}
impl Film {
    pub fn clean() -> Self {
        Self {
            name: Mode::Clean.label().into(),
            code: "JPG".into(),
            paper: 0xffd8d7da,
            art: Art {
                print: Print::Plain,
                ink: None,
            },
            effect: Effect::default(),
            knobs: NEUTRAL,
        }
    }
    pub fn validate(&self) -> bool {
        self.effect.valid()
            && !self.name.trim().is_empty()
            && self.name.chars().count() <= 24
            && !self.name.chars().any(char::is_control)
            && !self.code.is_empty()
            && self.code.len() <= 6
            && self.code.is_ascii()
            && self.knobs.iter().enumerate().all(|(i, &x)| {
                let (a, b) = range(i);
                (a..=b).contains(&x)
            })
    }
    pub fn sample(&self, seed: u32, base: &mut crate::image::Photo) {
        if self.knobs[0] == 0 {
            return;
        }
        if self.knobs[1..] != NEUTRAL[1..] {
            Grade::new(&self.knobs).apply(seed, base)
        }
        self.effect.apply(base, self.knobs[0]);
    }
    pub fn vary(&mut self, seed: u32, locked: u16) {
        let mut s = seed;
        // Pick a family first so the controls cooperate. An emulsion is
        // warm, cool, muted or monochrome rather than arbitrary RGB noise.
        let mut rand = |a: i16, b: i16| {
            s = s.wrapping_add(0x9E3779B9);
            a + (hash(s) % (b - a + 1) as u32) as i16
        };
        let family = rand(0, 6);
        let warm = match family {
            0 | 1 => rand(22, 60),
            2 | 3 => rand(-55, -12),
            _ => rand(-18, 20),
        };
        let color = match family {
            5 => -100,
            4 => rand(-60, -25),
            3 => rand(10, 38),
            _ => rand(-21, 18),
        };
        let fade = rand(1, 46);
        let values = [
            rand(78, 100),
            rand(-16, 16),
            rand(-18, 32) + fade / 3,
            warm,
            rand(-22, 23),
            color,
            rand(-22, 32),
            rand(-38, 6),
            fade,
            rand(2, 44),
            rand(3, 46),
        ];
        for (i, &v) in values.iter().enumerate() {
            if locked & (1 << i) == 0 {
                self.knobs[i] = v;
            }
        }
    }
}

pub fn stocks() -> Vec<Film> {
    // Strength, light, contrast, warmth, tint, saturation, shadows,
    // highlight roll-off, lifted blacks, grain and edge falloff.
    let classic = [
        (
            "Solstice 200",
            "SOL",
            0xffffc335,
            [100, 4, 14, 21, 5, 6, 9, -20, 13, 14, 16],
        ),
        (
            "Velvet 400",
            "VLT",
            0xffb49bed,
            [100, -5, 23, -8, 19, -8, 12, -18, 15, 21, 25],
        ),
        (
            "Tide 100",
            "TDE",
            0xff71ced5,
            [100, 6, 13, -19, -8, 13, -5, -29, 7, 7, 6],
        ),
        (
            "Apricot 160",
            "APR",
            0xffff9561,
            [100, 11, -8, 32, 12, -3, 14, -16, 20, 12, 8],
        ),
        (
            "Carbon 800",
            "CBN",
            0xffc6cad1,
            [100, 2, 35, 0, 0, -100, -12, -20, 10, 38, 21],
        ),
        (
            "Juniper 50",
            "JUN",
            0xff95c481,
            [100, -3, 16, 5, -15, -20, 19, -18, 18, 11, 17],
        ),
        (
            "Nightfall 800",
            "NCT",
            0xff789cec,
            [100, -6, 27, -35, 4, 26, 22, -12, 9, 31, 42],
        ),
        (
            "Bloom 320",
            "BLM",
            0xfff69bb1,
            [100, 9, -13, 14, 17, -10, 18, -35, 22, 19, 10],
        ),
    ]
    .into_iter()
    .zip([
        Print::Stripe,
        Print::Halo,
        Print::Tide,
        Print::Ray,
        Print::Check,
        Print::Dot,
        Print::Plain,
        Print::Bloom,
    ])
    .map(|((name, code, paper, knobs), print)| Film {
        name: name.into(),
        code: code.into(),
        paper,
        art: Art { print, ink: None },
        effect: Effect::default(),
        knobs,
    });
    let special = Look::ALL.into_iter().skip(1).map(|kind| {
        let (name, code, paper, print) = kind.stock();
        Film {
            name: name.into(),
            code: code.into(),
            paper,
            art: Art { print, ink: None },
            effect: Effect::new(kind),
            knobs: NEUTRAL,
        }
    });
    classic.chain(special).collect()
}

pub fn hash(mut x: u32) -> u32 {
    x ^= x >> 16;
    x = x.wrapping_mul(0x7feb352d);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846ca68b);
    x ^ (x >> 16)
}
/// Global tone curve and tint are a table lookup. Everything remaining in
/// the inner loop is integer math, including luminance-weighted grain.
struct Grade {
    curve: [[i32; 3]; 256],
    sat: i32,
    mix: i32,
    grain: i32,
    edge: i32,
}
impl Grade {
    fn new(k: &[i16; N]) -> Self {
        let f = |i: usize| k[i] as f32 * 0.01;
        let gain = (f(1) * 2.).exp2();
        let warmth = f(3) * 0.15;
        let magenta = f(4) * 0.11;
        let offset = [warmth + magenta * 0.35, -magenta, -warmth + magenta * 0.4];
        let curve = std::array::from_fn(|v| {
            let l = v as f32 / 255.;
            let mut x = l * gain;
            let low = (1. - l).powi(2) * l.sqrt() * 1.05;
            x += f(6) * low + f(7) * l * l * (1.1 - l) * 1.8;
            x += (x - 0.46) * f(2) * 0.83;
            x = x * (1. - f(8) * 0.28) + f(8) * 0.22;
            let weight = 0.28 + 2.55 * l * (1. - l);
            offset.map(|c| ((x + c * weight) * 255.).round() as i32)
        });
        Self {
            curve,
            sat: (256 * (100 + k[5] as i32)) / 100,
            mix: 256 * k[0] as i32 / 100,
            grain: k[9] as i32,
            edge: k[10] as i32,
        }
    }
    fn apply(&self, seed: u32, im: &mut crate::image::Photo) {
        let w = im.w as i32;
        let h = im.h as i32;
        let xv: Vec<i32> = (0..w)
            .map(|x| ((x * 2 + 1 - w) * 256 / w).pow(2) >> 8)
            .collect();
        for (y, row) in im.rgb.chunks_exact_mut(3 * w as usize).enumerate() {
            let yy = ((y as i32 * 2 + 1 - h) * 256 / h).pow(2) >> 8;
            let mut noise_seed = seed.wrapping_add(y as u32 * (w as u32));
            for (p, &xx) in row.as_chunks_mut::<3>().0.iter_mut().zip(&xv) {
                let rgb = [
                    self.curve[p[0] as usize][0],
                    self.curve[p[1] as usize][1],
                    self.curve[p[2] as usize][2],
                ];
                let lum = (rgb[0] * 54 + rgb[1] * 183 + rgb[2] * 19) >> 8;
                let edge = 256 - (((yy + xx).pow(2) * self.edge) >> 17);
                noise_seed = noise_seed.wrapping_add(1);
                let n = hash(noise_seed);
                let grain = (((n & 255) as i32 + ((n >> 8) & 255) as i32 - 255)
                    * self.grain
                    * (265 - (lum - 128).abs().min(198)))
                    >> 16;
                for (ch, c) in p.iter_mut().zip(rgb) {
                    let val = (((lum + (((c - lum) * self.sat) >> 8)) * edge) >> 8) + grain;
                    *ch = ((((val - *ch as i32) * self.mix + 128) >> 8) + *ch as i32).clamp(0, 255)
                        as u8;
                }
            }
        }
    }
}
