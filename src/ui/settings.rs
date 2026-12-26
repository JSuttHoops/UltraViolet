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
            d.round(
                R::mid(606, m, 93, 53),
                27,
                if v { LILAC } else { 0xff515056 },
            );
            d.circle(
                if v { 626 } else { 586 },
                m,
                22,
                if v { INK } else { WHITE },
            );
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
        Text(&format!("{}%", s.quality)),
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
    head(d, "FEEL", 777);
    block(d, 816, 4);
    row(
        d,
        a,
        816,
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
        919,
        A::Texture,
        "Leather texture",
        Switch(s.texture),
        false,
    );
    row(d, a, 1022, A::Haptics, "Haptics", Switch(s.haptics), false);
    row(d, a, 1125, A::Motion, "Animations", Switch(s.motion), true);
    block(d, 1296, 1);
    row(d, a, 1296, A::Guide, "Field guide", Text(""), true);
    d.center(
        360,
        1484,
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
            "Load a roll",
            "Tap the cartridge to browse film.",
            "Swipe the finder to change rolls.",
        ),
        (
            I::Pair,
            "One shot or two",
            "Film applies the roll. Both keeps a clean",
            "copy. Clean skips creative processing.",
        ),
        (
            I::Sliders,
            "Frame and expose",
            "Pinch to zoom. Tap 1× for steps.",
            "Tap the picture for film exposure.",
        ),
        (
            I::Dice,
            "Make your own film",
            "Create a roll or customize a Look.",
            "Lock a slider before you remix.",
        ),
        (
            I::Gallery,
            "Your private library",
            "Tap the window left of the shutter.",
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
        let y = 274 + i as i32 * 209;
        d.icon(*icon, 72, y, 47, LILAC);
        d.label(130, y, title, Strong, 31, FG);
        d.label(130, y + 57, first, Sans, 26, MUTED);
        d.label(130, y + 96, second, Sans, 26, MUTED);
        if i + 1 < tips.len() {
            d.fill(R(130, y + 153, 540, 1), RULE)
        }
    }
}
