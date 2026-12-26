use super::*;
use crate::app::Dialog;
pub fn draw(d: &mut Draw, a: &App, dialog: Dialog) {
    d.fill(SCREEN, 0xae000000);
    d.hit(SCREEN, A::Dismiss);
    let panel = |d: &mut Draw, y| {
        let r = R(0, y, 720, 1666 - y);
        d.round(r, 50, 0xff1b1b20);
        d.outline(r, 50, 1, 0x23ffffff);
        d.hit(r, A::Title);
        d.round(R::mid(360, y + 24, 93, 8), 4, 0xff66646e)
    };
    if a.keyboard() {
        panel(d, 127);
        d.label(47, 229, "Name your film", Strong, 39, FG);
        soft_icon(d, a, (643, 222), I::Close, A::Dismiss, true);
        let hint = a.name_hint();
        if let Some(wrap) = a.design() {
            let mut film = wrap.film.clone();
            film.name = if a.name.trim().is_empty() {
                hint.clone()
            } else {
                a.name.trim().to_owned()
            };
            if dialog == Dialog::CopyName {
                film.code = format!("U{:02}", a.settings.roll_number)
            }
            d.shadow(R::mid(360, 474, 175, 277), 20, 31, 0x89000000);
            crate::body::cartridge(d, 360, 462, 184, &film);
        }
        let r = R(45, 678, 630, 112);
        d.round(r, 26, 0xff111115);
        d.outline(r, 26, 2, LILAC);
        let content = if a.name.is_empty() { &hint } else { &a.name };
        let mut txt = content.as_str();
        while d.width(txt, Sans, 32) > 495 {
            txt = &txt[txt.chars().next().unwrap().len_utf8()..];
        }
        d.label(
            74,
            734,
            txt,
            Sans,
            32,
            if a.name.is_empty() { MUTED } else { WHITE },
        );
        let x = 74
            + if a.name.is_empty() {
                0
            } else {
                d.width(txt, Sans, 32) + 3
            };
        d.round(R(x, 711, 3, 44), 1, LILAC);
        if !a.name.is_empty() {
            d.icon(I::Close, 620, 734, 32, MUTED);
            d.hit(R::mid(620, 734, 90, 92), A::Clear)
        }
        d.right(
            649,
            839,
            &format!("{} / 24", a.name.chars().count()),
            Mono,
            21,
            MUTED,
        );
        button(
            d,
            a,
            R(45, 904, 630, 100),
            if dialog == Dialog::Name {
                "Done"
            } else {
                "Save film"
            },
            A::Confirm,
            true,
        );
        return;
    }
    if dialog == Dialog::Info {
        let Some(s) = a.current() else { return };
        panel(d, 760);
        d.label(46, 865, "Photo details", Strong, 37, FG);
        soft_icon(d, a, (641, 862), I::Close, A::Dismiss, true);
        let mut rows = vec![
            ("Captured", s.date()),
            ("Film", s.label().to_string()),
            ("Size", format!("{} × {} px", s.width, s.height)),
            (
                "JPEG",
                format!(
                    "Quality {}   ·   {:.1} KB",
                    s.quality,
                    s.bytes as f32 / 1000.
                ),
            ),
        ];
        if s.paired() {
            rows.push((
                crate::film::Mode::Clean.label(),
                format!("{:.1} KB", s.clean_bytes as f32 / 1000.),
            ))
        }
        for (i, (k, v)) in rows.iter().enumerate() {
            let y = 980 + i as i32 * 91;
            d.label(50, y, k, Sans, 25, MUTED);
            let v = d.fit_text(v, Sans, 25, 436);
            d.right(670, y, &v, Sans, 25, FG);
            d.fill(R(50, y + 47, 620, 1), RULE)
        }
        d.center(
            360,
            1477,
            &format!(
                "ultraviolet.{}",
                s.file(a.view.as_ref().is_some_and(|v| v.clean))
            ),
            Mono,
            21,
            MUTED,
        );
        return;
    }
    let (title, first, second, yes) = match dialog {
        Dialog::Replace => (
            "Update this film?",
            "New photos will use these settings.",
            "Existing photos won’t change.",
            "Update film",
        ),
        Dialog::Forget => (
            "Remove film?",
            "This removes the recipe from your shelf.",
            "Your photos will stay in the library.",
            "Remove film",
        ),
        Dialog::Discard => (
            "Discard changes?",
            "Your unsaved adjustments will be lost.",
            "Your original is safe.",
            "Discard",
        ),
        Dialog::Trash => (
            "Move to trash?",
            "You can restore this shot from Trash.",
            "Both versions of a pair move together.",
            "Move to trash",
        ),
        Dialog::Erase => (
            "Delete forever?",
            "All versions of this shot will be erased.",
            "This can’t be undone.",
            "Delete forever",
        ),
        _ => return,
    };
    let top = if dialog == Dialog::Replace { 895 } else { 987 };
    panel(d, top);
    d.center(360, top + 108, title, Strong, 40, FG);
    d.center(360, top + 199, first, Sans, 27, MUTED);
    d.center(360, top + 243, second, Sans, 27, MUTED);
    let r = R(46, top + 313, 628, 98);
    if dialog == Dialog::Replace {
        button(d, a, r, yes, A::Confirm, true);
        button(d, a, r.moved(0, 115), "Save as new film", A::SaveNew, false)
    } else {
        d.round(r, 49, 0xff42282d);
        d.center(360, r.cy(), yes, Strong, 29, 0xffffafb4);
        d.hit(r, A::Confirm);
    }
    text_button(d, a, 360, 1489, "Cancel", A::Dismiss, FG)
}
