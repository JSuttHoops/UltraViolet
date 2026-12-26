//! Recessed illuminated strips with a milled, captive dial. The ramp for
//! each parameter illustrates its effect. All strips share a hit model.
use super::*;
use crate::{
    control::{Control, Scale},
    film::hash,
    wrap::Hsv,
};

pub(super) fn slider(d: &mut Draw, a: &App, y: i32, action: A) {
    let Some(c) = Control::read(a, action) else {
        return;
    };
    let paint = matches!(action, A::Paint(_));
    let compact = paint || action == A::QuickAdjust;
    let height = if compact { 30 } else { 44 };
    let r = R::mid(360, y, c.width + height, height);
    let rad = height / 2;
    // Lower rim catches the light while the upper lip casts a shadow.
    d.grad(r.inside(-7), rad + 7, 0xff050507, 0xff45444b);
    d.grad(r.inside(-5), rad + 5, 0xff030305, 0xff141317);
    d.round(r.inside(-2), rad + 2, 0xff030305);
    let plate = Plate::new(c, r);
    d.shade(r, rad, |i, j| {
        let mut color = plate.pixel(i, j);
        let end = i.min(r.2 - 1 - i);
        let edge = if end < rad {
            ((rad - end) * (rad - end)) / (2 * rad)
        } else {
            0
        };
        let lip = (j - edge).max(0);
        if lip < 10 {
            color = blend(color, BLACK, ((10 - lip).pow(2) * 135 / 100) as u32)
        }
        let bottom = r.3 - j - edge;
        if (1..5).contains(&bottom) {
            color = blend(color, WHITE, ((5 - bottom) * 8) as u32)
        }
        color
    });
    if !compact {
        // Small engraved registration marks sit in the housing, away from
        // the color. The zero detent has a stronger center mark.
        for n in 0..=40 {
            let x = c.x + n * c.width / 40;
            let big = n % 5 == 0;
            let neutral = c.center && n == 20;
            let len = if neutral {
                11
            } else if big {
                8
            } else {
                4
            };
            d.round(
                R(x - 1, r.bottom() + 11, if neutral { 3 } else { 2 }, len),
                1,
                if neutral {
                    LILAC
                } else if big {
                    0xff827f8d
                } else {
                    0xff46454f
                },
            )
        }
    }
    let enamel = if paint {
        a.design().map(|d| d.hsv().rgb())
    } else {
        None
    };
    knob(
        d,
        c.knob(),
        y,
        if compact { 29 } else { 36 },
        enamel,
        a.pressed == Some(action),
    );
    d.hit(
        R::mid(
            360,
            y,
            (c.width + 92).min(708),
            if paint { 81 } else { 101 },
        ),
        action,
    )
}

struct Plate {
    kind: Scale,
    colors: Vec<Color>,
    r: R,
}
impl Plate {
    fn new(c: Control, r: R) -> Self {
        use Scale::*;
        let colors = (0..r.2)
            .map(|i| {
                let t = ((i + r.0 - c.x) as f32 / c.width as f32).clamp(0., 1.);
                let three = |l, m, h| {
                    if t < 0.5 {
                        lerp(l, m, 2. * t)
                    } else {
                        lerp(m, h, 2. * t - 1.)
                    }
                };
                match c.scale {
                    Special(effect, i) => effect.swatch(i, t),
                    Strength(stock) => lerp(0xff47464b, stock, t),
                    Exposure => three(0xff141216, 0xff89878b, 0xfffff9e8),
                    Contrast => 0xff827e83,
                    Warmth => three(0xff3d8bff, 0xfff5f2e6, 0xffff9a31),
                    Tint => three(0xff50d989, 0xffe0e2dc, 0xffe75cda),
                    Color => 0xff888389,
                    Shadows => three(0xff060810, 0xff41445b, 0xffa7afc3),
                    Highlights => three(0xff676366, 0xffdac5a6, 0xfffffef2),
                    Fade => three(0xff241f2a, 0xff876960, 0xffedd4b5),
                    Grain => 0xff949092,
                    Vignette => lerp(0xffefe5df, 0xff211b2c, t),
                    Zoom => {
                        if i + r.0 <= c.knob() {
                            0xff8061b3
                        } else {
                            0xff39373f
                        }
                    }
                    Hue => Hsv([t, 0.89, 1.]).rgb(),
                    Saturation(color) => Hsv([color.0[0], t, color.0[2].max(0.25)]).rgb(),
                    Brightness(color) => Hsv([color.0[0], color.0[1], t]).rgb(),
                }
            })
            .collect();
        Self {
            kind: c.scale,
            colors,
            r,
        }
    }
    fn pixel(&self, x: i32, y: i32) -> Color {
        use Scale::*;
        let base = self.colors[x as usize];
        let w = self.r.2;
        let h = self.r.3;
        let t = (x * 256 / w) as u32;
        let edge = y.min(h - y - 1);
        match self.kind {
            Special(effect, i) => {
                let f = ((x - h / 2) as f32 / (w - h) as f32).clamp(0., 1.);
                effect
                    .bands(i, f, y as f32 / h as f32)
                    .map_or(base, |v| over(base, v))
            }
            Strength(_) => {
                // Perforations in the stock increase in contrast with the mix.
                let p = x % 23;
                if (5..=16).contains(&p) && (5..10).contains(&edge) {
                    blend(base, BLACK, 98 + t / 2)
                } else if edge >= 13 && (x % 92) < 2 {
                    blend(base, BLACK, 54)
                } else {
                    base
                }
            }
            Exposure => {
                let mark = ((x - h / 2) * 16 + (w - h) / 2).rem_euclid(w - h) - (w - h) / 2;
                let stop = (x - h / 2) * 16 / (w - h);
                if mark.abs() < 15 && (edge < 6 || stop % 4 == 0 && edge < 11) {
                    if x < w / 2 {
                        blend(base, WHITE, 128)
                    } else {
                        blend(base, BLACK, 92)
                    }
                } else {
                    base
                }
            }
            Contrast => {
                // Two tones separating from the same middle gray.
                let u = y * 256 / h;
                let strength = (t as i32 - (u - 128).abs() / 2).clamp(0, 256) as u32;
                let stop = if y < h / 2 { 0xfffffbf2 } else { 0xff040309 };
                let transition = ((u - 128).abs() * 3 + t as i32 - 166).clamp(0, 64) as u32;
                blend(base, stop, strength.max(t * 4 / 5) * transition / 64)
            }
            Color => {
                // Same chroma ladder from grey on the left to pure pigments.
                let pigment = [
                    0xfffb626d, 0xffffb358, 0xffe9d86a, 0xff63c99a, 0xff52affd, 0xffb181f6,
                ][(6 * y / h) as usize];
                blend(base, pigment, t)
            }
            Shadows | Highlights => {
                let step = (x * 13 / w) * h / 13;
                if matches!(self.kind, Shadows) && y > h - 1 - step {
                    blend(base, 0xff1c1f2e, 108)
                } else if matches!(self.kind, Highlights) && y < h - 1 - step {
                    blend(base, 0xfffffae6, 113)
                } else {
                    base
                }
            }
            Fade => {
                let stripe = if y < h / 2 { 0xff523b3a } else { 0xffd0baa1 };
                blend(base, stripe, (256 - t) / 2)
            }
            Grain => {
                let size = 1 + (x * 4 / w);
                let n = hash(((y / size) * w + x / size) as u32);
                let v = ((n & 255) as i32 + ((n >> 8) & 255) as i32 - 255) * t as i32 / 450;
                let adjust = |channel: i32| (channel + v).clamp(0, 255) as u8;
                u32::from_be_bytes([255, adjust(145), adjust(142), adjust(151)])
            }
            Vignette => {
                let distance = (x % 81 - 40).pow(2) + (y - h / 2).pow(2) * 3;
                let weight = (distance * 256 / 1500).min(256) as u32;
                blend(0xffeee3df, 0xff171323, t * weight / 256)
            }
            Zoom => {
                let distance = (x - h / 2).rem_euclid(20);
                if distance < 2 && edge >= 8 {
                    blend(base, BLACK, 130)
                } else if distance < 4 && edge >= 8 {
                    blend(base, WHITE, 85)
                } else {
                    base
                }
            }
            _ => base,
        }
    }
}

fn knob(d: &mut Draw, x: i32, y: i32, rad: i32, enamel: Option<Color>, down: bool) {
    let radius = rad - i32::from(down) * 2;
    let disc = |n: i32| R::mid(x, y, 2 * (radius - n), 2 * (radius - n));
    let drop = if down { 2 } else { 6 };
    d.shadow(disc(0).moved(0, drop), radius, 12, 0xd0000000);
    d.grad(disc(-2), radius + 2, 0xff17171b, 0xff060609);
    // Two opposite softbox reflections on the bevel.
    d.shade(disc(0), radius, |u, v| {
        let i = u - radius;
        let j = v - radius;
        let a = (2 * i - j).abs();
        let b = (i + 2 * j).abs();
        let k = ((radius - a).max(0) * 165 + (radius - b).max(0) * 78) / radius;
        blend(
            0xff60616b,
            0xffffffff,
            (k + (-j + radius) * 29 / radius).clamp(0, 256) as u32,
        )
    });
    d.grad(disc(4), radius - 4, 0xff15151a, 0xff44414a);
    d.grad(disc(6), radius - 6, 0xff857f8c, 0xff09080e);
    if let Some(c) = enamel {
        d.grad(
            disc(8),
            radius - 8,
            lerp(c, WHITE, 0.06),
            lerp(c, BLACK, 0.14),
        );
        d.outline(disc(8), radius - 8, 2, 0x4cffffff)
    } else {
        d.grad(
            disc(7),
            radius - 7,
            if down { 0xff3a353f } else { 0xff56535c },
            0xff242329,
        );
        let height = if radius >= 33 { 24 } else { 18 };
        for dx in [-9, 0, 9] {
            d.round(R::mid(x + dx, y + 2, 4, height), 2, 0xff74717a);
            d.round(R::mid(x + dx, y, 4, height), 2, 0xff17151b);
        }
        d.round(
            R::mid(x, y - radius + 11, 5, 12),
            2,
            if down { WHITE } else { LILAC },
        );
    }
}
