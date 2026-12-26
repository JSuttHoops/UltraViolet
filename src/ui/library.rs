use super::*;
use crate::app::{Section, Viewer};
pub fn grid(d: &mut Draw, a: &App) {
    d.px.fill(BG);
    let reference = a.choosing_reference();
    header(
        d,
        a,
        if reference {
            "Preview photo"
        } else {
            "Library"
        },
        I::Back,
    );
    let count = a.count();
    d.right(672, 143, &format!("{count:02}"), Mono, 26, MUTED);
    sections(d, a);
    if count == 0 {
        let (icon, heading, sub) = match a.section {
            Section::All if a.read_only => {
                (I::Info, "Library unavailable", "Your files are unchanged.")
            }
            Section::All => (
                I::Gallery,
                "Your first frame",
                "Photos taken here appear in this library.",
            ),
            Section::Stars => (
                I::Heart,
                "No favorites yet",
                "Tap the heart on a photo to keep it here.",
            ),
            Section::Pairs => (
                I::Pair,
                "Two looks, one moment",
                "Choose Both before taking a photo.",
            ),
            Section::Trash => (
                I::Trash,
                "Trash is empty",
                "Restore or permanently delete photos here.",
            ),
        };
        d.circle(360, 659, 102, PANEL);
        d.icon(icon, 360, 659, 90, LILAC);
        d.center(360, 837, heading, Strong, 38, FG);
        d.center(360, 905, sub, Sans, 25, MUTED);
        button(
            d,
            a,
            R::mid(360, 1064, 307, 95),
            if reference { "Back" } else { "Camera" },
            A::Back,
            true,
        );
        return;
    }
    d.clip = R(0, 321, 720, 1279);
    for (i, s) in a
        .visible()
        .enumerate()
        .skip((a.scroll / 236) as usize * 3)
        .take(21)
    {
        let r = R(
            9 + (i % 3) as i32 * 236,
            321 + (i / 3) as i32 * 236 - a.scroll,
            230,
            230,
        );
        if let Some(im) = a.thumb(s.id) {
            d.photo(im, r, 9)
        } else {
            d.round(r, 9, PANEL);
            d.icon(I::Gallery, r.cx(), r.cy(), 48, MUTED)
        }
        if s.favorite || s.paired() || s.source.is_some() {
            d.grad(R(r.0, r.bottom() - 66, r.2, 66), 8, 0x00000000, 0x85000000);
            if s.favorite {
                d.icon(I::Heart, r.0 + 31, r.bottom() - 31, 36, WHITE)
            }
            if s.paired() {
                d.icon(I::Pair, r.right() - 31, r.bottom() - 31, 35, WHITE)
            } else if s.source.is_some() {
                d.icon(I::Pen, r.right() - 31, r.bottom() - 31, 30, WHITE)
            }
        }
        if a.pressed == Some(A::Open(s.id)) {
            d.round(r, 9, 0x55211932)
        }
        d.hit(r, A::Open(s.id));
    }
    d.clip = SCREEN;
    if a.scroll_limit() > 0 {
        let h = (1210 * 1210 / (a.scroll_limit() + 1210)).max(64);
        let y = 332 + a.scroll * (1210 - h) / a.scroll_limit();
        d.round(R(707, y, 6, h), 3, 0xbbffffff)
    }
}
fn picture(d: &mut Draw, v: &Viewer, area: R) {
    let r = area.fit(&v.shown);
    if v.crop.zoom > 100 {
        let p = v.shown.compose(v.crop, 1600);
        d.photo(&p, r, 0);
    } else {
        d.photo(&v.shown, r, if v.full { 0 } else { 14 })
    }
    d.hit(area, A::Photo);
}
pub fn viewer(d: &mut Draw, a: &App) {
    d.px.fill(BLACK);
    let (Some(v), Some(s)) = (&a.view, a.current()) else {
        return;
    };
    if v.full {
        picture(d, v, crate::zoom::FULL);
        return;
    }
    let title = d.fit_text(
        if v.clean {
            crate::film::Mode::Clean.label()
        } else {
            s.label()
        },
        Strong,
        36,
        440,
    );
    header(d, a, &title, I::Back);
    soft_icon(d, a, (650, 143), I::Info, A::Info, true);
    let area = crate::zoom::VIEW;
    picture(d, v, area);
    let y = 1321;
    if s.paired() {
        versions(d, v);
    } else {
        let sub = if s.source.is_some() {
            "Edited copy"
        } else {
            "JPEG"
        };
        d.center(
            360,
            y,
            &format!("{} × {}    /    {}", s.width, s.height, sub),
            Mono,
            23,
            MUTED,
        )
    }
    if s.trash {
        button(d, a, R(40, 1424, 300, 99), "Restore", A::Restore, true);
        button(d, a, R(380, 1424, 300, 99), "Delete", A::Erase, false)
    } else {
        let y = 1475;
        d.circle(100, y, 49, if s.favorite { 0xff513944 } else { PANEL });
        d.icon(
            I::Heart,
            100,
            y,
            44,
            if s.favorite { 0xffffa2af } else { FG },
        );
        d.hit(R::mid(100, y, 125, 117), A::Favorite);
        d.circle(620, y, 49, PANEL);
        d.icon(I::Trash, 620, y, 40, FG);
        d.hit(R::mid(620, y, 125, 117), A::Trash);
        button(d, a, R::mid(360, y, 318, 99), "Edit photo", A::Edit, true)
    }
}

pub(super) fn opening(d: &mut Draw, a: &App, id: crate::store::Id) {
    let card = R::mid(360, 1424, 600, 124);
    d.fill(SCREEN, 0x48000000);
    d.shadow(card, 38, 25, 0x7f000000);
    d.round(card, 38, 0xff202025);
    d.outline(card, 38, 1, 0x39ffffff);
    if let Some(p) = a.thumb(id) {
        d.photo(p, R::mid(125, 1424, 84, 84), 21);
    } else {
        d.icon(I::Gallery, 125, 1424, 48, LILAC);
    }
    d.label(195, 1424, "Opening photo…", Strong, 27, FG);
    text_button(d, a, 571, 1424, "Cancel", A::Dismiss, LILAC);
}
pub(super) fn sections(d: &mut Draw, a: &App) {
    let reference = a.choosing_reference();
    let tabs: &[(i32, i32, Section)] = if reference {
        &[
            (130, 192, Section::All),
            (360, 220, Section::Stars),
            (590, 192, Section::Pairs),
        ]
    } else {
        &[
            (91, 126, Section::All),
            (260, 212, Section::Stars),
            (446, 158, Section::Pairs),
            (608, 166, Section::Trash),
        ]
    };
    let y = 252;
    let &(x, w, _) = tabs
        .iter()
        .find(|(_, _, s)| *s == a.section)
        .unwrap_or(&tabs[0]);
    let active = d.rails.follow(R::mid(x, y, w - 8, 68));
    d.round(active, 34, 0xff352c46);
    for &(x, w, s) in tabs {
        d.center(
            x,
            y,
            s.name(),
            Strong,
            26,
            tab_color(active, x, MUTED, LILAC),
        );
        d.hit(R::mid(x, y, w, 92), A::Section(s));
    }
}
pub(super) fn versions(d: &mut Draw, v: &Viewer) {
    let y = 1321;
    let x = if v.clean { 478 } else { 242 };
    d.round(R::mid(360, y, 472, 80), 40, PANEL);
    let active = d.rails.follow(R::mid(x, y, 222, 66));
    d.round(active, 33, 0xff483b5b);
    for (x, t, clean) in [
        (242, "Film", false),
        (478, crate::film::Mode::Clean.label(), true),
    ] {
        d.center(x, y, t, Strong, 26, tab_color(active, x, FG, LILAC));
        d.hit(R::mid(x, y, 236, 95), A::Pair(clean))
    }
}
