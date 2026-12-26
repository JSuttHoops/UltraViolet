use super::*;
use crate::store::Finish;
fn head(d: &mut Draw, txt: &str, y: i32) {
    d.label(49, y, txt, Mono, 21, MUTED)
}
fn block(d: &mut Draw, top: i32, n: i32) {
    d.round(R(31, top, 658, n * 103), 33, PANEL)
}
enum Detail<'a> {
    Text(&'a str),
    Switch(bool),
}
use Detail::{Switch, Text};

fn row(d: &mut Draw, a: &App, y: i32, action: A, label: &str, detail: Detail<'_>, last: bool) {
    let r = R(31, y, 658, 103);
    let m = y + 51;
    if a.pressed == Some(action) {
        d.round(r, 25, 0x0dffffff)
    }
    d.label(60, m, label, Sans, 28, FG);
    match detail {
        Switch(v) => {
            let thumb = d.rails.follow(R::mid(if v { 626 } else { 586 }, m, 44, 44));
            let on = (thumb.cx() - 586) as f32 / 40.;
            d.round(R::mid(606, m, 93, 53), 27, lerp(0xff515056, LILAC, on));
            d.circle(thumb.cx(), m, 22, lerp(WHITE, INK, on));
        }
        Text(value) => {
            d.right(607, m, value, Strong, 26, LILAC);
            d.icon(I::Next, 642, m, 27, MUTED);
        }
    }
    if !last {
        d.fill(R(60, y + 102, 598, 1), RULE)
    }
    d.hit(r, action);
}
pub fn draw(d: &mut Draw, a: &App) {
    d.px.fill(BG);
    header(d, a, "Settings", I::Back);
    let s = &a.settings;
    head(d, "CAMERA", 251);
    block(d, 292, 4);
    row(d, a, 292, A::Ratio, "Frame", Text(s.aspect.label()), false);
    row(
        d,
        a,
        395,
        A::Quality,
        "JPEG quality",
        Text(match s.quality {
            88 => "Compact · 88",
            98 => "Very high · 98",
            _ => "High · 94",
        }),
        false,
    );
    row(d, a, 498, A::Grid, "Grid", Switch(s.grid), false);
    row(
        d,
        a,
        601,
        A::Timer,
        "Self-timer",
        Text(&if a.timer == 0 {
            "Off".into()
        } else {
            format!("{} s", a.timer)
        }),
        true,
    );
    head(d, "FEEL", 754);
    block(d, 790, 5);
    row(
        d,
        a,
        790,
        A::Finish,
        "Body",
        Text(if s.finish == Finish::Pearl {
            "Pearl"
        } else {
            "Graphite"
        }),
        false,
    );
    row(
        d,
        a,
        893,
        A::Texture,
        "Leather texture",
        Switch(s.texture),
        false,
    );
    row(d, a, 996, A::Haptics, "Haptics", Switch(s.haptics), false);
    row(
        d,
        a,
        1099,
        A::Sounds,
        "Camera sounds",
        Switch(s.sounds),
        false,
    );
    row(d, a, 1202, A::Motion, "Animations", Switch(s.motion), true);
    block(d, 1341, 1);
    row(d, a, 1341, A::Guide, "Field guide", Text(""), true);
    d.center(
        360,
        1513,
        &format!("ULTRAVIOLET   /   {}", env!("CARGO_PKG_VERSION")),
        Mono,
        21,
        MUTED,
    );
}
pub fn guide(d: &mut Draw, a: &App) {
    d.px.fill(BG);
    header(d, a, "Field guide", I::Back);
    let tips = [
        (
            I::Roll,
            "Change film",
            "Tap the canister to browse films.",
            "Swipe the viewfinder to switch films.",
        ),
        (
            I::Pair,
            "Save one version or both",
            "Unprocessed leaves film effects off.",
            "Choose Both to save a film copy too.",
        ),
        (
            I::Sliders,
            "Frame and expose",
            "Pinch to zoom or tap 1× to zoom in.",
            "Tap the viewfinder to adjust exposure.",
        ),
        (
            I::Dice,
            "Make your own film",
            "Tap + Create or customize a film.",
            "Tap Next to design the canister.",
        ),
        (
            I::Gallery,
            "Your private library",
            "Tap the photo left of the shutter.",
            "Swipe between photos. Tap to expand.",
        ),
        (
            I::Pen,
            "Keep your original",
            "Edits save as copies. Deleted photos",
            "stay in Trash until you erase them.",
        ),
    ];
    for (i, (icon, title, first, second)) in tips.iter().enumerate() {
        let y = 257 + i as i32 * 189;
        d.icon(*icon, 72, y, 47, LILAC);
        d.label(130, y, title, Strong, 31, FG);
        d.label(130, y + 57, first, Sans, 26, MUTED);
        d.label(130, y + 96, second, Sans, 26, MUTED);
        if i + 1 < tips.len() {
            d.fill(R(130, y + 146, 540, 1), RULE)
        }
    }
    button(
        d,
        a,
        R::mid(360, 1460, 600, 104),
        "Replay introduction",
        A::Replay,
        false,
    );
}
