//! Label artwork lives in the recipe. Color picker state only lives for the
//! duration of a Studio session. In particular, the hue survives dragging
//! a slider to grey or black and back.
use crate::film::{hash, Film};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Print {
    #[default]
    Stripe,
    Halo,
    Tide,
    Check,
    Dot,
    Bloom,
    Ray,
    Plain,
}
impl Print {
    pub const ALL: [Self; 8] = [
        Self::Stripe,
        Self::Halo,
        Self::Tide,
        Self::Check,
        Self::Dot,
        Self::Bloom,
        Self::Ray,
        Self::Plain,
    ];
    pub fn title(self) -> &'static str {
        match self {
            Self::Stripe => "Stripes",
            Self::Halo => "Orbit",
            Self::Tide => "Waves",
            Self::Check => "Checkers",
            Self::Dot => "Halftone",
            Self::Bloom => "Bloom",
            Self::Ray => "Sunrise",
            Self::Plain => "Plain",
        }
    }
}

pub const SWATCHES: [u32; 8] = [
    0xffffc335, 0xffff8452, 0xfff58caa, 0xffbaa1ff, 0xff6498fc, 0xff74dcbb, 0xfff5f0de, 0xff252433,
];
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Art {
    pub print: Print,
    pub ink: Option<u32>,
}
impl Art {
    pub fn text(paper: u32) -> u32 {
        let [_, r, g, b] = paper.to_be_bytes();
        if 299 * r as u32 + 587 * g as u32 + 114 * (b as u32) < 140_000 {
            0xfffffbef
        } else {
            0xff1a1423
        }
    }
    pub fn color(self, paper: u32) -> u32 {
        self.ink.unwrap_or_else(|| {
            if paper == SWATCHES[0] {
                0xffbb3110
            } else {
                Self::text(paper)
            }
        }) | 0xff000000
    }
    pub fn random(seed: u32) -> (u32, Self) {
        let paper = SWATCHES[hash(seed) as usize % SWATCHES.len()];
        let print = Print::ALL[hash(seed ^ 0xc16) as usize % (Print::ALL.len() - 1)];
        (paper, Self { print, ink: None })
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Layer {
    Paper,
    Ink,
}
#[derive(Clone, Copy, Debug)]
pub struct Hsv(pub [f32; 3]);
impl Hsv {
    pub fn from_rgb(rgb: u32) -> Self {
        let [_, r, g, b] = rgb.to_be_bytes().map(|v| v as f32 / 255.);
        let value = r.max(g).max(b);
        let delta = value - r.min(g).min(b);
        if delta == 0. {
            return Self([0., 0., value]);
        }
        let hue = if value == r {
            ((g - b) / delta).rem_euclid(6.)
        } else if value == g {
            2. + (b - r) / delta
        } else {
            4. + (r - g) / delta
        };
        Self([hue / 6., delta / value, value])
    }
    pub fn rgb(self) -> u32 {
        let [h, s, v] = self.0;
        let hue = h * 6.;
        let f = hue.fract();
        let a = v * (1. - s);
        let b = v * (1. - s * f);
        let c = v * (1. - s * (1. - f));
        let rgb = match hue as u8 % 6 {
            0 => [v, c, a],
            1 => [b, v, a],
            2 => [a, v, c],
            3 => [a, b, v],
            4 => [c, a, v],
            _ => [v, a, b],
        };
        let [r, g, b] = rgb.map(|n| (255. * n + 0.5) as u8);
        u32::from_be_bytes([255, r, g, b])
    }
}
#[derive(Debug, Clone)]
pub struct Design {
    pub film: Film,
    original: (String, u32, Art),
    pub layer: Layer,
    pub sliders: [Hsv; 2],
}
impl Design {
    pub fn new(film: Film) -> Self {
        let sliders = [
            Hsv::from_rgb(film.paper),
            Hsv::from_rgb(film.art.color(film.paper)),
        ];
        Self {
            original: (film.name.clone(), film.paper, film.art),
            film,
            layer: Layer::Paper,
            sliders,
        }
    }
    pub fn changed(&self) -> bool {
        self.film.name != self.original.0
            || self.film.paper != self.original.1
            || self.film.art != self.original.2
    }
    pub fn hsv(&self) -> Hsv {
        self.sliders[self.layer as usize]
    }
    pub fn paint(&mut self, c: u32) {
        self.sliders[self.layer as usize] = Hsv::from_rgb(c);
        self.apply()
    }
    pub fn adjust(&mut self, i: usize, v: f32) {
        if i >= 3 {
            return;
        }
        self.sliders[self.layer as usize].0[i] = v.clamp(0., 1.);
        self.apply()
    }
    fn apply(&mut self) {
        let c = self.hsv().rgb();
        match self.layer {
            Layer::Paper => {
                self.film.paper = c;
                if self.film.art.ink.is_none() {
                    self.auto()
                }
            }
            Layer::Ink => self.film.art.ink = Some(c),
        }
    }
    pub fn auto(&mut self) {
        self.film.art.ink = None;
        self.sliders[1] = Hsv::from_rgb(self.film.art.color(self.film.paper))
    }
    pub fn shuffle(&mut self, seed: u32) {
        let (mut paper, art) = Art::random(seed);
        if (paper, art) == (self.film.paper, self.film.art) {
            paper =
                SWATCHES[(SWATCHES.iter().position(|&c| c == paper).unwrap() + 1) % SWATCHES.len()];
        }
        self.film.paper = paper;
        self.film.art = art;
        self.sliders[0] = Hsv::from_rgb(paper);
        self.auto();
    }
}
