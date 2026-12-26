use super::*;
use crate::{
    app::{Intro, Tip},
    body::cartridge,
    film::{Film, Mode},
    mark,
};

pub(super) fn moving(a: &App) -> bool {
    a.motion()
        && ((a.page() == Page::Welcome
            && (a.now.saturating_sub(a.changed) < 530
                || a.intro
                    .settle
                    .is_some_and(|(at, _)| a.now.saturating_sub(at) < 290)))
            || (a.intro.tip.is_some() && a.now.saturating_sub(a.intro.tip_at) < 260))
}

fn character(f: &Film) -> &'static str {
    match f.code.as_str() {
        "SOL" => "Warm light and soft grain",
        "VLT" => "Strong contrast and a violet tint",
        "TDE" => "Cool blues and crisp detail",
        "APR" => "Peach tones and soft highlights",
        "CBN" => "Black and white with coarse grain",
        "JUN" => "Muted color and a green tint",
        "NCT" => "Cool shadows and dark edges",
        "BLM" => "Rosy color and faded blacks",
        _ if f.effect.kind != crate::effects::Look::Off => f.effect.kind.caption(),
        _ => "Your own film recipe",
    }
}

pub(super) fn welcome(d: &mut Draw, a: &App) {
    let can_back = a.stack.len() > 2;
    let selected = a.recipe(a.intro_film(0)).unwrap();
    d.px.fill(BG);
    d.grad(R(0, 0, 720, 314), 0, 0xff18151f, 0xff231f2e);
    if can_back {
        soft_icon(d, a, (68, 143), I::Back, A::Back, true);
    }
    mark::dots(d, 215, 148, 4, 0xfff0e0ff, 0xffaa7efa);
    d.center(413, 148, "U L T R A V I O L E T", Mono, 23, FG);
    d.center(
        360,
        262,
        if can_back {
            "Choose a film"
        } else {
            "Pick your first film"
        },
        Strong,
        43,
        FG,
    );
    reel(d, a);
    let name = d.fit_text(&selected.name, Strong, 38, 446);
    d.center(360, 797, &name, Strong, 38, FG);
    d.center(360, 856, character(selected), Sans, 26, MUTED);
    for (x, step, i) in [(84, -1, I::Back), (636, 1, I::Next)] {
        soft_icon(d, a, (x, 807), i, A::TurnRoll(step), true);
    }
    let count = a.intro_count() as i32;
    let mut x = 360 - ((count - 1) * 27 + 40) / 2;
    for n in 0..count {
        let active = n == a.intro.position as i32;
        let width = if active { 40 } else { 10 };
        d.round(
            R(x, 915, width, 10),
            5,
            if active { LILAC } else { 0xff56515e },
        );
        x += width + 17;
    }
    d.center(360, 1016, "What should the camera save?", Strong, 30, FG);
    camera::modes(d, 1113, false, a.intro.mode);
    let explanation = match a.intro.mode {
        Mode::Film => "One JPEG with the film effect.",
        Mode::Both => "Two JPEGs, one with the effect and one without.",
        Mode::Clean => "One JPEG without film effects.",
    };
    d.center(360, 1211, explanation, Sans, 27, 0xffd6d0dd);
    let cta = R(55, 1330, 610, 108);
    button(d, a, cta, "Open camera", A::Begin, true);
    d.icon(I::Next, 603, cta.cy(), 30, INK);
    if can_back {
        d.center(
            360,
            1500,
            "You’ll see the film tips again.",
            Sans,
            23,
            MUTED,
        );
    } else {
        d.center(
            360,
            1488,
            "VioletOS will ask for camera access.",
            Sans,
            23,
            MUTED,
        );
        d.center(
            360,
            1523,
            "Your photos stay on this device.",
            Sans,
            23,
            MUTED,
        );
    }
}

fn reel(d: &mut Draw, a: &App) {
    let mut off = a.intro.drag;
    let mut settle = 0;
    if a.motion() {
        if let Some((start, offset)) = a.intro.settle {
            let t = (a.now.saturating_sub(start) as f32 / 280.).min(1.);
            off = (offset as f32 * (1. - t).powi(3)).round() as i32;
        }
        let k = (a.now.saturating_sub(a.changed) as f32 / 520.).min(1.);
        settle = (54. * (1. - k).powi(3)).round() as i32;
    }
    let step = Intro::STEP;
    let bed = R(0, 314, 720, 445);
    d.shade(bed, 0, |x, y| {
        let plain = blend(0xff231f2e, BG, (y * 256 / bed.3) as u32);
        let r = (x - 360).pow(2) / 3 + (y - 203).pow(2);
        let glow = (41000 - r).max(0) / 258;
        blend(plain, 0xff7661a4, (glow * glow / 170) as u32)
    });
    d.clip = bed;
    for i in -2..=2 {
        let rel = i * step + off;
        let x = 360 + rel;
        if !(-120..840).contains(&x) {
            continue;
        }
        let dist = rel.abs().min(step);
        let y = 536 + dist * 19 / step + settle;
        let width = 211 - 57 * dist / step;
        let f = a.recipe(a.intro_film(i)).unwrap();
        let r = R::mid(x, y + width / 2 + 49, width * 4 / 5, 11);
        d.shadow(r, 5, 22, 0x95000000);
        d.shadow(
            R::mid(x, y + 9, width * 9 / 10, width * 145 / 100),
            13,
            35,
            0x81000000,
        );
        cartridge(d, x, y, width, f);
    }
    d.clip = SCREEN;
    d.hit(R(0, 313, 210, 441), A::TurnRoll(-1));
    d.hit(R(210, 313, 300, 441), A::TurnRoll(0));
    d.hit(R(510, 313, 210, 441), A::TurnRoll(1));
}

/// A small pointer below the viewfinder. It never covers the scene or the shutter.
fn pointer(d: &mut Draw, a: &App, offset: i32) {
    if a.preview.is_none() || a.compare || a.quick || a.toast.is_some() {
        return;
    }
    let r = R(179, 1077 - offset, 500, 70);
    d.shadow(r, 35, 9, 0x8b000000);
    d.round(r, 35, LILAC);
    for n in 0..18 {
        d.fill(R(606 - 18 + n, r.bottom() + n - 1, 36 - n * 2, 1), LILAC);
    }
    d.icon(I::Roll, r.0 + 44, r.cy(), 32, INK);
    d.center(
        r.cx() + 22,
        r.cy(),
        "Tap the canister to change film",
        Strong,
        25,
        INK,
    );
    d.hit(r, A::Films)
}

pub(super) fn hint(d: &mut Draw, a: &App, tip: Tip) {
    if a.dialog.is_some() {
        return;
    }
    let t = if a.motion() {
        1. - smooth(a.now.saturating_sub(a.intro.tip_at) as f32 / 245.)
    } else {
        0.
    };
    let offset = (t * 15.).round() as i32;
    let (heading, lines, y, anchor) = match tip {
        Tip::Canister => return pointer(d, a, offset),
        Tip::Preview => {
            let range = a.shelf_range();
            let index = a.picker.saturating_sub(range.start);
            let x = (137 + index as i32 * 202 - a.reel).clamp(100, 620);
            (
                "Preview a film",
                [
                    if range.len() > 3 {
                        "Swipe to browse. Tap a canister to try it."
                    } else {
                        "Tap Classics or Looks for more films."
                    },
                    if a.preview.is_some() || a.reference.is_some() {
                        "Hold the photo to see it without film."
                    } else if a.album.iter().any(|s| !s.trash) {
                        "Tap the photo icon to pick a preview."
                    } else {
                        "Open the camera to preview a film."
                    },
                ],
                1205 + offset,
                x,
            )
        }
        Tip::Make => (
            "Load or create a film",
            [
                "Adjust Strength, then tap Load film.",
                "Tap + Create to make your own film.",
            ],
            216 + offset,
            605,
        ),
        Tip::Remix => (
            if a.studio
                .as_ref()
                .is_some_and(|s| s.panel == crate::studio::Panel::Looks)
            {
                "Remix a look"
            } else {
                "Remix a film"
            },
            [
                "Tap Lock to keep this setting.",
                "Tap the dice to vary the others.",
            ],
            673 - offset,
            632,
        ),
    };
    let down = tip == Tip::Remix;
    let first = tip == Tip::Preview;
    let r = R(32, y, 656, if first { 318 } else { 213 });
    d.shadow(r, 43, 21, 0x95000000);
    d.grad(r, 43, 0xff312b3f, 0xff221e2c);
    d.outline(r, 43, 2, 0xff574b6a);
    let edge = if down { r.bottom() - 1 } else { y };
    for i in 0..22 {
        let w = 2 * (22 - i);
        let top = if down { edge + i } else { edge - i };
        let left = anchor - w / 2 + if down { i / 2 } else { 0 };
        d.fill(R(left, top, w, 1), 0xff574b6a);
        if w > 6 {
            d.fill(
                R(left + 3, top, w - 6, 1),
                if down { 0xff221e2c } else { 0xff312b3f },
            )
        }
    }
    d.hit(r, A::TipBody);
    d.label(74, y + 62, heading, Strong, 35, FG);
    d.label(74, y + 125, lines[0], Sans, 27, 0xffe1dce9);
    d.label(74, y + 168, lines[1], Sans, 27, 0xffe1dce9);
    if first {
        d.round(R(76, y + 247, 39, 8), 4, LILAC);
        d.round(R(126, y + 247, 39, 8), 4, 0xff61566e);
        text_button(d, a, 361, y + 250, "Skip", A::TipSkip, 0xffe1dce9);
        button(
            d,
            a,
            R::mid(548, y + 249, 198, 84),
            "Next tip",
            A::TipNext,
            true,
        );
    } else {
        text_button(d, a, 600, y + 62, "Done", A::TipNext, LILAC);
    }
}
