//! Machined body, glazed film back and cartridge. Baked into a reusable
//! surface when the finish or roll changes, never a bitmap skin or UI font.
use crate::{
    draw::*,
    film::{self, Film},
    icon::Icon,
    store::Finish,
    wrap::{Art, Print},
};
pub const MAT: R = R(28, 186, 664, 922);
pub const GLASS: R = R(530, 1156, 153, 263);
pub const SHUTTER: R = R(254, 1180, 212, 212);
pub const PLAY: R = R(49, 1158, 142, 142);
pub const FLIP: R = R(59, 1325, 122, 80);
pub const TIMER: R = R(43, 88, 83, 78);
pub const SETTINGS: R = R(595, 88, 83, 78);

#[derive(PartialEq, Eq, Clone)]
pub struct Body {
    pub finish: Finish,
    pub texture: bool,
    pub art: Art,
    pub code: String,
    pub color: Color,
    pub name: String,
}
impl Body {
    pub fn new(finish: Finish, texture: bool, film: &Film) -> Self {
        Self {
            finish,
            texture,
            art: film.art,
            code: film.code.clone(),
            color: film.paper,
            name: film.name.clone(),
        }
    }
    pub fn bake(&self, d: &mut Draw) {
        self.housing(d);
        self.window(d)
    }
    fn housing(&self, d: &mut Draw) {
        let white = self.finish == Finish::Pearl;
        let grain = grain(self.texture);
        let (dark, light) = if white {
            (0xffdbdbda, 0xfff9f8f6)
        } else {
            (0xff0d0d0e, 0xff303032)
        };
        let ramp: Vec<_> = (0..=256).map(|i| blend(dark, light, i)).collect();
        let row: Vec<_> = (0..W)
            .map(|x| {
                let v = (x as f32 / W as f32 - 0.42) * 1.8;
                (v * v * 0.27 * 256.).round() as i32
            })
            .collect();
        for y in 0..H {
            let gloss = 154 - 46 * y / H;
            let cut = y > MAT.1 + 51 && y < MAT.bottom() - 51;
            for x in 0..W {
                if cut && x > MAT.0 && x < MAT.right() {
                    continue;
                }
                let noise = grain[((y % TILE) * TILE + x % TILE) as usize] as i32;
                let shade = gloss - row[x as usize] + noise * (if white { 8 } else { 5 });
                d.px[(y * W + x) as usize] = ramp[shade.clamp(0, 256) as usize];
            }
        }
        // A very shallow polished edge around a blackened metal finder.
        let r = MAT;
        let (rim0, rim1) = if white {
            (0xff979797, 0xffdcdcdc)
        } else {
            (0xff09090a, 0xff363637)
        };
        d.grad(r.inside(-3), 59, rim0, rim1);
        d.grad(
            r,
            56,
            if white { 0xff555454 } else { 0xff303032 },
            if white { 0xff959493 } else { 0xff09090b },
        );
        d.grad(
            r.inside(3),
            53,
            if white { 0xff0d0d0e } else { 0xff020203 },
            if white { 0xff101011 } else { 0xff070707 },
        );
        d.outline(r.inside(5), 51, 1, 0x24000000);
        key(d, SHUTTER, white, None, 0.);
        key(d, FLIP, white, Some(Icon::Flip), 0.);
        d.shadow(
            PLAY.moved(0, 7),
            33,
            16,
            if white { 0x44000000 } else { 0xc2000000 },
        );
        d.grad(PLAY.inside(-2), 35, rim0, rim1);
        d.grad(PLAY, 33, 0xff080809, 0xff555457);
        d.grad(PLAY.inside(5), 29, 0xff242326, 0xff0c0b0d);
        d.icon(Icon::Gallery, PLAY.cx(), PLAY.cy() - 7, 47, 0xffd9d9dc);
        d.round(R::mid(PLAY.cx(), PLAY.bottom() - 27, 40, 4), 2, 0xff9285ad);
    }
    fn window(&self, d: &mut Draw) {
        film_back(
            d,
            &Film {
                name: self.name.clone(),
                paper: self.color,
                art: self.art,
                code: self.code.clone(),
                ..Film::clean()
            },
            self.finish == Finish::Pearl,
        )
    }
}

/// Changing a roll only invalidates the small glass window. Keep its
/// backing separately so the edge shadow never accumulates on roll swaps.
pub struct Shell {
    key: Body,
    pub pixels: Vec<Color>,
    back: Vec<Color>,
}
impl Shell {
    pub fn paint(cache: &mut Option<Self>, body: Body, d: &mut Draw) {
        let panel = GLASS.inside(-37);
        let rect = || {
            (panel.1..panel.bottom())
                .map(|y| (y * W + panel.0) as usize..(y * W + panel.right()) as usize)
        };
        if let Some(shell) = cache
            .as_mut()
            .filter(|s| s.key.finish == body.finish && s.key.texture == body.texture)
        {
            d.px.copy_from_slice(&shell.pixels);
            if shell.key != body {
                for (r, p) in rect().zip(shell.back.chunks_exact(panel.2 as usize)) {
                    d.px[r].copy_from_slice(p)
                }
                body.window(d);
                for r in rect() {
                    shell.pixels[r.clone()].copy_from_slice(&d.px[r])
                }
                shell.key = body;
            }
        } else {
            body.housing(d);
            let back = rect().flat_map(|r| d.px[r].iter().copied()).collect();
            body.window(d);
            *cache = Some(Self {
                key: body,
                pixels: d.px.clone(),
                back,
            })
        }
    }
}

// A wrapped, jittered Voronoi cellular texture lit from upper left.
// Generate one 220-pixel tile, then modulate it with a soft body gradient.
const TILE: i32 = 220;
fn grain(pebbled: bool) -> &'static [i8] {
    static TILES: [std::sync::OnceLock<Vec<i8>>; 2] = [const { std::sync::OnceLock::new() }; 2];
    TILES[pebbled as usize].get_or_init(|| make_grain(pebbled))
}
fn make_grain(pebbled: bool) -> Vec<i8> {
    let field = |x: i32, y: i32| {
        let (ix, iy) = (x.div_euclid(11), y.div_euclid(11));
        let mut a = 1e5f32;
        let mut b = a;
        for j in iy - 1..=iy + 1 {
            for i in ix - 1..=ix + 1 {
                let h = film::hash((j.rem_euclid(20) * 20 + i.rem_euclid(20)) as u32 + 7);
                let u = (i * 11 - x) as f32 + (h & 255) as f32 * (11. / 255.);
                let v = (j * 11 - y) as f32 + ((h >> 8) & 255) as f32 * (11. / 255.);
                let g = u * u + v * v;
                if g < a {
                    b = a;
                    a = g
                } else if g < b {
                    b = g
                }
            }
        }
        (b.sqrt() - a.sqrt()).min(3.)
    };
    let count = (TILE * TILE) as usize;
    let height: Vec<_> = (0..count)
        .map(|i| {
            if pebbled {
                field(i as i32 % TILE, i as i32 / TILE)
            } else {
                0.
            }
        })
        .collect();
    (0..count)
        .map(|i| {
            let n = film::hash(i as u32 + 775);
            let slope = height[(i + TILE as usize + 1) % count] - height[i];
            (slope * 1.65 + ((n & 255) as f32 - 127.) / 58.).round() as i8
        })
        .collect()
}

// The chassis, index and outer shadow stay still. The cap travels inside
// the machined well and reveals more of its shaded upper wall.
pub(crate) fn key(d: &mut Draw, r: R, pearl: bool, icon: Option<Icon>, depth: f32) {
    let press = depth.clamp(0., 1.);
    let shutter = icon.is_none();
    let rad = r.3 / 2;
    let (edge, lip, top, bottom) = if pearl {
        (0xffaaa9a8, 0xffd6d6d6, 0xfffdfdfd, 0xffe4e3e4)
    } else {
        (0xff050506, 0xff414142, 0xff49494b, 0xff19191b)
    };
    if depth == 0. {
        d.shadow(
            r.moved(0, if shutter { 14 } else { 9 }),
            rad,
            if shutter { 29 } else { 20 },
            if pearl { 0x45000000 } else { 0xbc000000 },
        );
        d.shadow(
            r.moved(-1, -2),
            rad,
            12,
            if pearl { 0x7bffffff } else { 0x10ffffff },
        );
    }
    d.grad(r, rad, if pearl { 0xffa4a3a3 } else { 0xff030304 }, lip);
    d.grad(
        r.inside(3),
        rad - 3,
        lerp(edge, if pearl { 0xff625e6b } else { BLACK }, press),
        if pearl { 0xffc0c0bf } else { 0xff09090a },
    );
    let (inset, travel) = if shutter {
        (
            10 + (depth * 12.).round() as i32,
            (depth * 9.).round() as i32,
        )
    } else {
        (6 + (depth * 3.).round() as i32, 0)
    };
    let face = r.inside(inset).moved(0, travel);
    let rad = face.3 / 2;
    let (a, b) = if shutter {
        (bottom, top)
    } else {
        (top, bottom)
    };
    let a = lerp(a, BLACK, press * 0.22);
    let b = lerp(b, BLACK, press * 0.12);
    d.grad(
        face.inside(-2),
        rad + 2,
        lerp(if pearl { WHITE } else { 0xff58585a }, BLACK, press * 0.36),
        lerp(
            if pearl { 0xffd7d6d6 } else { 0xff18181a },
            WHITE,
            press * 0.15,
        ),
    );
    d.grad(face, rad, a, b);
    if let Some(i) = icon {
        d.icon(
            i,
            r.cx(),
            r.cy() + (2. * press) as i32,
            if i == Icon::Gallery { 42 } else { 39 },
            if pearl { 0xff747476 } else { 0xffe2e2e3 },
        )
    } else {
        let c = if pearl { 0xff9666d7 } else { 0xffb7a1df };
        d.outline(
            r.inside(4),
            r.3 / 2 - 4,
            2 + (press * 2.).round() as i32,
            alpha(c, 120 + (press * 135.) as u32),
        );
        // A radial shutter index, with one enamel violet inlay.
        for i in -9..=9 {
            let t = i as f32 * 0.124;
            let pos = |radius: f32| {
                (
                    r.cx() as f32 + t.sin() * radius,
                    r.cy() as f32 - t.cos() * radius,
                )
            };
            let major = i % 3 == 0;
            d.stroke(
                pos(112.),
                pos(if major { 123. } else { 117. }),
                if i == 0 { 4. } else { 2. },
                if i == 0 {
                    c
                } else if pearl {
                    0x7c6d6870
                } else {
                    0x827f7b87
                },
            );
        }
        d.round(R::mid(face.cx(), face.1 + 16, 26, 6), 3, alpha(c, 200));
        if press > 0. {
            d.round(face, rad, alpha(0xffb393fa, (press * 28.) as u32))
        }
    }
}

fn film_back(d: &mut Draw, film: &Film, pearl: bool) {
    let r = GLASS;
    d.shadow(
        r.moved(0, 10),
        48,
        24,
        if pearl { 0x51000000 } else { 0xa4000000 },
    );
    d.grad(
        r.inside(-3),
        52,
        if pearl { 0xffaaa9a8 } else { 0xff080809 },
        if pearl { 0xffdbdbda } else { 0xff222223 },
    );
    d.grad(
        r,
        49,
        if pearl { 0xff939393 } else { 0xff080809 },
        if pearl { 0xffc4c3c5 } else { 0xff353537 },
    );
    d.grad(
        r.inside(5),
        44,
        if pearl { 0xff383739 } else { 0xff303032 },
        0xff07070a,
    );
    let inner = r.inside(9);
    d.grad(inner, 40, 0xff211e27, 0xff08070a);
    d.shadow(R::mid(r.cx() + 1, r.cy() + 6, 94, 184), 8, 24, 0xe8000000);
    cartridge(d, r.cx() + 1, r.cy() + 4, 111, film);
    // Off-axis sapphire reflection, broad at the top, with a dark edge.
    d.shade(inner, 40, |x, y| {
        let u = x as f32 / inner.2 as f32;
        let v = y as f32 / inner.3 as f32;
        let light = (1. - (u - 0.73 + v * 0.13).abs() * 1.45 - v * 1.6).max(0.);
        let darkness = (1. - u).powi(5) * 0.54 + u.powi(6) * 0.25 + v.powi(8) * 0.58;
        let refl = light * light * 0.68 + u * u * (1. - v) * 0.17;
        if refl > darkness {
            alpha(0xffa3b9de, ((refl - darkness) * 255.) as u32)
        } else {
            alpha(BLACK, ((darkness - refl) * 225.) as u32)
        }
    });
    d.outline(inner, 40, 2, 0x48000000);
    d.outline(inner.inside(2), 38, 1, 0x11ffffff);
}

/// A 35 mm-style canister with an offset spine, black end caps, contact
/// blocks, label stock and a shared cylindrical highlight across the print.
pub fn cartridge(d: &mut Draw, x: i32, y: i32, width: i32, film: &Film) {
    let k = width as f32 / 120.;
    let f = |v: i32| (v as f32 * k).round() as i32;
    let r = |l, t, w, h| R(x + f(l), y + f(t), f(w), f(h));
    let cylinder = |d: &mut Draw, r: R, base, bright| {
        d.shade(r, 3, |i, _| {
            let u = i as f32 / r.2 as f32;
            let t = 0.23
                + (1. - (u - 0.4).abs() * 1.9).max(0.) * 0.41
                + (1. - (u - 0.72).abs() * 11.).max(0.) * 0.51;
            lerp(base, bright, t)
        })
    };
    cylinder(d, r(-20, -109, 42, 23), 0xff040407, 0xff676671);
    d.fill(r(-19, -109, 40, 2), 0x62ffffff);
    cylinder(d, r(-57, -94, 114, 12), 0xff030307, 0xff44444b);
    cylinder(d, r(-55, 83, 110, 12), 0xff030305, 0xff4c4b53);
    d.fill(r(-48, -92, 95, 2), 0x49ffffff);
    d.fill(r(-50, 87, 97, 1), 0x44ffffff);
    d.fill(r(-60, -83, 118, 166), 0xff171419);
    d.fill(r(-60, -82, 6, 164), 0xff07070a);
    d.fill(r(-51, -82, 2, 164), 0x8bffffff);
    let paper = film.paper | 0xff000000;
    d.fill(r(-34, -83, 89, 166), paper);
    d.fill(r(-32, -83, 1, 166), 0x98ffffff);
    for i in 0..12 {
        let col = if i % 3 == 1 { 0xff656263 } else { 0xffd2c698 };
        d.fill(r(-47, -74 + i * 6, 5, 4), col);
    }
    d.vertical(x - f(43), y + f(39), "UV / 01", Mono, f(9), 0xffe0d7b6);
    let ink = film.art.color(paper);
    let text = Art::text(paper);
    // Free choice of decorative ink. Keep the code legible even if a user
    // picks matching ink and paper for a minimal, tone-on-tone finish.
    let dark = if film.art.ink.is_some() { text } else { ink };
    let size = if film.code.len() <= 3 { f(42) } else { f(34) };
    d.vertical(x - f(12), y + f(24), &film.code, Strong, size, dark);
    d.vertical(x + f(13), y + f(14), "ULTRAVIOLET", Stamp, f(10), text);
    d.fill(r(22, -83, 18, 166), 0xff343139);
    let name = d.fit_text(&film.name.to_uppercase(), Mono, f(10), f(146));
    d.vertical(x + f(31), y, &name, Mono, f(10), 0xfff6f2eb);
    d.fill(r(42, -83, 2, 166), 0xffefd7bc);
    decoration(d, r(-30, -75, 36, 36), film.art.print, ink);
    if film.art.print != Print::Plain {
        d.fill(r(45, -83, 10, 166), lerp(paper, ink, 0.25));
        for i in 0..9 {
            let y = -82 + i * 19;
            decoration(d, r(45, y, 10, 13), film.art.print, ink);
        }
    }
    d.shade(r(-59, -84, 117, 168), 1, |i, j| {
        let u = i as f32 / f(117) as f32;
        let v = j as f32 / f(168) as f32;
        let high = (1. - (u - 0.66).abs() * 5.5).max(0.).powi(2) * 0.35;
        let shade = (u - 0.58).abs().powi(3) * 4.9 + (v - 0.5).abs().powi(6) * 12.;
        if high > shade {
            alpha(WHITE, ((high - shade) * 255.) as u32)
        } else {
            alpha(BLACK, ((shade - high) * 229.) as u32)
        }
    });
    for t in [-83, 81] {
        d.fill(r(-54, t, 109, 2), 0x48000000)
    }
}

/// One normalized print plate, scaled for the design picker, the miniature
/// shelf, the glass window, and the studio's enlarged product view.
pub fn decoration(d: &mut Draw, r: R, kind: Print, ink: Color) {
    if kind == Print::Plain {
        return;
    }
    let clip = d.clip;
    d.clip = clip.intersect(r);
    let scale = r.2.min(r.3) as f32 / 40.;
    let f = |v: i32| (v as f32 * scale).round() as i32;
    let (x, y) = (r.cx(), r.cy());
    let point = |p: i32, q: i32| (x + f(p), y + f(q));
    let line = |d: &mut Draw, a: i32, b: i32, c: i32, e: i32, w: i32| {
        let (x, y) = point(a, b);
        let (u, v) = point(c, e);
        d.line(x, y, u, v, f(w).max(1), ink)
    };
    let ring = |d: &mut Draw, radius: i32, cx: i32, cy: i32| {
        let (x, y) = point(cx, cy);
        let v = f(radius).max(1);
        d.outline(R::mid(x, y, v * 2, v * 2), v, f(3).max(1), ink);
    };
    match kind {
        Print::Stripe => {
            for i in -1..=1 {
                line(d, i * 11 - 6, 15, i * 11 + 6, -15, 5)
            }
        }
        Print::Check => {
            for i in 0..4 {
                for j in 0..4 {
                    if (i + j) % 2 == 0 {
                        let (x, y) = point(i * 10 - 20, j * 10 - 20);
                        let (u, v) = point(i * 10 - 10, j * 10 - 10);
                        d.fill(R(x, y, u - x, v - y), ink);
                    }
                }
            }
        }
        Print::Halo => {
            ring(d, 19, 0, 0);
            ring(d, 12, 0, 0);
            d.circle(x, y, f(5).max(1), ink)
        }
        Print::Dot => {
            for i in -2i32..=2 {
                for j in -2i32..=2 {
                    let (x, y) = point(i * 8, j * 8);
                    d.circle(x, y, f(4 - (i.abs() + j.abs()) / 2).max(1), ink);
                }
            }
        }
        Print::Tide => {
            for row in [-11, 0, 11] {
                for i in -10..10 {
                    let wave = |i: i32| ((i as f32 * 0.31).sin() * 4.).round() as i32 + row;
                    line(d, i * 2, wave(i), i * 2 + 2, wave(i + 1), 4)
                }
            }
        }
        Print::Bloom => {
            for i in 0..8 {
                let a = i as f32 * std::f32::consts::FRAC_PI_4;
                let (p, q) = a.sin_cos();
                d.stroke(
                    (x as f32 + 8. * scale * p, y as f32 + 8. * scale * q),
                    (x as f32 + 16. * scale * p, y as f32 + 16. * scale * q),
                    7. * scale,
                    ink,
                )
            }
        }
        Print::Ray => {
            d.circle(x, y + f(5), f(8).max(1), ink);
            for i in 0..9 {
                let (p, q) = (i as f32 * std::f32::consts::FRAC_PI_8).sin_cos();
                let dot = |t: f32| (x as f32 + t * scale * q, (y + f(5)) as f32 - t * scale * p);
                d.stroke(dot(12.), dot(19.), 3. * scale, ink)
            }
            line(d, -18, 16, 18, 16, 3)
        }
        Print::Plain => {}
    }
    d.clip = clip;
}
