//! A small print desk. All controls operate on the same label the shelf
//! and the camera render. Nothing on this screen changes captured pixels.
use super::*;
use crate::{
    body::{cartridge, decoration},
    wrap::{Layer, Print, SWATCHES},
};

pub fn draw(d: &mut Draw, a: &App) {
    let design = a.design().unwrap();
    let film = &design.film;
    d.px.fill(BG);
    header(d, a, "Canister", I::Back);
    soft_icon(d, a, (652, 143), I::Dice, A::ShuffleArt, true);
    let pulse = if a.motion() {
        a.remix_at
            .map(|t| {
                let t = (a.now.saturating_sub(t) as f32 / 260.).min(1.);
                (t * std::f32::consts::PI).sin()
            })
            .unwrap_or(0.)
    } else {
        0.
    };
    // Soft reflected light from the label, fading out before the controls.
    let tint = lerp(0xff25232b, film.paper, 0.19);
    let x2: Vec<_> = (-300i32..300).map(|x| x * x).collect();
    d.shade(R(60, 198, 600, 400), 0, |x, y| {
        let u = (90000 - x2[x as usize]).max(0) as u32;
        let v = (40000 - (y - 200).pow(2)).max(0) as u32;
        let light = (u * v) >> 24;
        blend(BG, tint, light * light / 192)
    });
    let y = 410 - (pulse * 11.) as i32;
    d.shadow(R::mid(360, y + 16, 195, 301), 22, 38, 0xba000000);
    cartridge(d, 360, y, 200, film);
    let title = d.fit_text(&film.name, Strong, 33, 531);
    let width = d.width(&title, Strong, 33);
    let name = R::mid(360, 630, (width + 102).max(257), 85);
    if a.pressed == Some(A::NameRoll) {
        d.round(name, 42, PANEL)
    }
    d.center(337, 630, &title, Strong, 33, FG);
    d.icon(I::Pen, 371 + width / 2, 630, 29, LILAC);
    d.hit(name, A::NameRoll);
    d.hit(R(240, 202, 240, 374), A::NameRoll);

    let hsv = design.hsv();
    let c = hsv.rgb();
    let y = 735;
    layers(d, design.layer);
    if design.layer == Layer::Ink {
        let auto = film.art.ink.is_none();
        let r = R::mid(451, y, 112, 58);
        d.outline(r, 29, 2, if auto { LILAC } else { RULE });
        d.center(451, y, "Auto", Strong, 23, if auto { LILAC } else { MUTED });
        d.hit(R::mid(451, y, 122, 92), A::AutoInk)
    }
    d.right(676, y, &format!("#{:06X}", c & 0xffffff), Mono, 28, FG);
    for (i, p) in SWATCHES.into_iter().enumerate() {
        let x = 73 + 82 * i as i32;
        let on = p == c;
        let press = a.pressed == Some(A::UseColor(p));
        d.circle(x, 837, if press || on { 25 } else { 29 }, p);
        d.outline(
            R::mid(x, 837, 58, 58),
            29,
            2,
            if on { BG } else { 0x23ffffff },
        );
        if on {
            let ring = d.rails.follow(R::mid(x, 837, 68, 68));
            d.outline(ring, 34, 3, WHITE)
        }
        d.hit(R::mid(x, 837, 82, 90), A::UseColor(p))
    }
    for i in 0..3 {
        slider(d, a, 921 + i as i32 * 82, A::Paint(i))
    }
    d.fill(R(38, 1152, 644, 1), RULE);
    d.label(40, 1216, "Decoration", Strong, 30, FG);
    d.right(680, 1216, film.art.print.title(), Sans, 26, LILAC);
    for (i, kind) in Print::ALL.into_iter().enumerate() {
        let x = 73 + 82 * i as i32;
        let y = 1312;
        let on = film.art.print == kind;
        let r = R::mid(x, y, 71, 85);
        d.round(
            r,
            21,
            if on {
                LILAC
            } else if a.pressed == Some(A::Motif(kind)) {
                RULE
            } else {
                PANEL
            },
        );
        let color = if on { INK } else { FG };
        if kind == Print::Plain {
            d.outline(R::mid(x, y, 35, 35), 18, 3, color);
            d.line(x - 13, y + 13, x + 13, y - 13, 3, color)
        } else {
            decoration(d, R::mid(x, y, 41, 41), kind, color)
        }
        d.hit(R::mid(x, y, 82, 109), A::Motif(kind))
    }
    let original = a.studio.as_ref().is_some_and(|s| s.original.is_some());
    button(
        d,
        a,
        R(38, 1414, 644, 101),
        if original {
            "Save changes"
        } else {
            "Save film"
        },
        A::SaveFilm,
        true,
    )
}
pub(super) fn layers(d: &mut Draw, active_layer: Layer) {
    let y = 735;
    d.round(R(35, y - 35, 334, 70), 35, PANEL);
    let x = if active_layer == Layer::Ink { 284 } else { 120 };
    let active = d.rails.follow(R::mid(x, y, 162, 60));
    d.round(active, 30, 0xff48444f);
    for (i, (layer, title)) in [(Layer::Paper, "Paper"), (Layer::Ink, "Ink")]
        .into_iter()
        .enumerate()
    {
        let x = 120 + i as i32 * 164;
        d.center(x, y, title, Strong, 25, tab_color(active, x, MUTED, FG));
        d.hit(R::mid(x, y, 164, 93), A::ColorLayer(layer))
    }
}
