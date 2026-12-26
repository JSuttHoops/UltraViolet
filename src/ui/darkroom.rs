use super::*;
use crate::{app::Tip, body::cartridge, effects::Look, film, studio::Panel};
fn reference(d: &mut Draw, a: &App, area: R) {
    if a.studio.as_ref().is_some_and(|s| s.editing()) || !a.album.iter().any(|s| !s.trash) {
        return;
    }
    let (x, y) = (642, area.bottom() - 50);
    d.circle(
        x,
        y,
        35,
        if a.pressed == Some(A::Reference) {
            RULE
        } else {
            0xbe27272d
        },
    );
    d.outline(R::mid(x, y, 70, 70), 35, 1, 0x3effffff);
    d.icon(
        I::Gallery,
        x,
        y,
        35,
        if a.reference.is_some() { LILAC } else { FG },
    );
    d.hit(R::mid(x, y, 94, 94), A::Reference);
}
pub fn films(d: &mut Draw, a: &App) {
    d.px.fill(BG);
    header(d, a, "Film shelf", I::Back);
    if !a.selecting_edit() {
        text_button(d, a, 610, 143, "+ Create", A::NewFilm, LILAC)
    } else {
        text_button(d, a, 601, 143, "No film", A::Pick(a.total()), LILAC)
    }
    let range = a.shelf_range();
    let making = a.intro.tip == Some(Tip::Make);
    if !making {
        shelf_tabs(d, a);
    }
    // Leave the whole frame visible while the guide occupies the tab strip.
    let top = if making { 451 } else { 309 };
    let portrait = R(39, top, 642, 808 - top);
    if let Some(s) = a.studio.as_ref() {
        let mut p = s.src.compose(s.recipe.crop, 720);
        if !a.compare {
            a.picked.sample(s.recipe.seed, &mut p)
        }
        d.photo(&p, portrait.fit(&p), 23);
    } else if let Some(mut p) = a.sample_photo(700) {
        if !a.compare {
            a.picked.sample(7311, &mut p)
        }
        d.photo(&p, portrait.fit(&p), 23);
    } else {
        d.round(portrait, 26, PANEL);
        d.center(
            360,
            portrait.cy(),
            if a.album.iter().any(|s| !s.trash) {
                "Choose a photo to preview"
            } else {
                "Camera preview unavailable"
            },
            Sans,
            26,
            MUTED,
        )
    }
    d.hit(portrait, A::Compare);
    reference(d, a, portrait);
    if a.compare {
        d.round(R::mid(360, 740, 170, 55), 28, 0xaa08080a);
        d.center(360, 740, "Before", Strong, 23, FG)
    }
    let title = d.fit_text(&a.picked.name, Strong, 35, 510);
    d.center(360, 866, &title, Strong, 35, FG);
    if !a.selecting_edit() && a.picker >= a.stocks.len() {
        d.icon(I::Trash, 628, 866, 34, MUTED);
        d.hit(R::mid(628, 866, 90, 88), A::Forget)
    }
    let ribbon = R(0, 925, 720, 264);
    d.clip = ribbon;
    for (pos, i) in range.enumerate() {
        let x = 137 + (pos as i32) * 202 - a.reel;
        if !(-98..=818).contains(&x) {
            continue;
        }
        let f = a.recipe(i).unwrap();
        let selected = i == a.picker;
        let r = R::mid(x, 1050, 183, 246);
        d.grad(
            r,
            29,
            if selected { 0xff343039 } else { 0xff252529 },
            if selected { 0xff211e25 } else { 0xff1a1a1d },
        );
        if selected {
            d.outline(r, 29, 3, LILAC)
        }
        d.shadow(R::mid(x + 3, 1040, 78, 130), 14, 19, 0x96000000);
        cartridge(d, x, 1032, if selected { 93 } else { 83 }, f);
        let text = d.fit_text(&f.name, Sans, 21, 161);
        d.center(x, 1140, &text, Sans, 21, if selected { LILAC } else { FG });
        d.hit(r, A::Pick(i))
    }
    d.clip = SCREEN;
    if a.intro.tip == Some(Tip::Preview) {
        return;
    }
    let strength = a.picked.knobs[0];
    d.label(40, 1233, "Strength", Strong, 27, FG);
    d.right(676, 1233, &format!("{strength}%"), Mono, 25, LILAC);
    slider(d, a, 1319, A::Strength);
    if a.selecting_edit() {
        button(d, a, R(38, 1414, 644, 101), "Apply film", A::Load, true)
    } else {
        button(
            d,
            a,
            R(38, 1414, 292, 101),
            if a.picker < a.stocks.len() {
                "Customize"
            } else {
                "Edit film"
            },
            A::Maker,
            false,
        );
        button(d, a, R(350, 1414, 332, 101), "Load film", A::Load, true)
    }
}
pub fn studio(d: &mut Draw, a: &App) {
    let s = a.studio.as_ref().unwrap();
    let editing = s.editing();
    d.px.fill(BG);
    let title = if editing {
        "Edit photo"
    } else if s.original.is_some() {
        "Edit film"
    } else {
        "Film studio"
    };
    header(d, a, title, I::Close);
    if editing {
        text_button(
            d,
            a,
            603,
            143,
            if a.busy() { "Saving…" } else { "Save copy" },
            A::SavePhoto,
            LILAC,
        )
    } else {
        text_button(d, a, 624, 143, "Next", A::DesignRoll, LILAC)
    }
    let mut area = crate::zoom::STUDIO;
    if a.intro.tip == Some(Tip::Remix) {
        area.3 = 439;
    }
    let crop = s.panel == Panel::Frame;
    let recipe = &s.recipe;
    let p = s.adjusted(a.compare, 880);
    let photo = area.fit(&p);
    d.photo(&p, photo, 20);
    d.hit(area, A::StudioPreview);
    reference(d, a, area);
    if crop {
        d.outline(photo, 20, 2, 0xccffffff);
        for i in 1..=2 {
            let x = photo.0 + photo.2 * i / 3;
            let y = photo.1 + photo.3 * i / 3;
            d.line(x, photo.1, x, photo.bottom(), 1, 0xa0ffffff);
            d.line(photo.0, y, photo.right(), y, 1, 0xa0ffffff);
        }
    } else if a.compare {
        let tag = R::mid(360, photo.bottom() - 51, 152, 55);
        d.round(tag, 28, 0xaa08080a);
        d.center(360, tag.cy(), "Before", Strong, 24, FG)
    }
    let y = 972;
    for (x, icon, action, enabled) in [
        (67, I::Undo, A::Undo, s.can_undo()),
        (162, I::Redo, A::Redo, s.can_redo()),
        (555, I::Compare, A::Compare, true),
        (652, I::Dice, A::Remix, true),
    ] {
        let roll = icon == I::Dice;
        let pulse = if roll && a.motion() {
            a.remix_at
                .map(|t| {
                    ((a.now.saturating_sub(t) as f32 / 260.).min(1.) * std::f32::consts::PI).sin()
                })
                .unwrap_or(0.)
        } else {
            0.
        };
        if roll || a.pressed == Some(action) {
            d.circle(
                x,
                y,
                38 + (pulse * 6.) as i32,
                if roll { 0xff352b48 } else { PANEL },
            )
        }
        d.icon(
            icon,
            x,
            y,
            38 - (pulse * 8.) as i32,
            if !enabled {
                0xff55545c
            } else if roll || a.pressed == Some(action) {
                LILAC
            } else {
                FG
            },
        );
        if enabled {
            d.hit(R::mid(x, y, 89, 95), action)
        }
    }
    if s.panel == Panel::Looks {
        let label = recipe.film.effect.kind.label();
        d.round(R::mid(360, y, 252, 71), 36, 0xff352e45);
        d.center(341, y, label, Strong, 26, LILAC);
        d.icon(I::Drop, 452, y, 25, LILAC);
        d.hit(R::mid(360, y, 260, 95), A::ShowLooks)
    } else if editing {
        let label = d.fit_text(&recipe.film.name, Strong, 24, 200);
        d.round(R::mid(360, y, 259, 71), 36, PANEL);
        d.center(341, y, &label, Strong, 24, FG);
        d.icon(I::Drop, 455, y, 26, LILAC);
        d.hit(R::mid(360, y, 270, 95), A::Films);
    } else {
        d.round(
            R::mid(360, y, 233, 71),
            36,
            if a.pressed == Some(A::DesignRoll) {
                RULE
            } else {
                PANEL
            },
        );
        d.icon(I::Roll, 294, y, 34, LILAC);
        d.center(387, y, "Canister", Strong, 25, FG);
        d.hit(R::mid(360, y, 250, 96), A::DesignRoll);
    }
    d.fill(R(35, 1038, 650, 1), RULE);
    studio_tabs(d, a);
    if crop {
        let c = recipe.crop;
        for (x, i, text, act) in [
            (140, I::Frame, c.aspect.label(), A::Ratio),
            (360, I::Rotate, "Rotate", A::Rotate),
            (580, I::Mirror, "Flip", A::Mirror),
        ] {
            d.icon(i, x - 50, 1203, 32, FG);
            d.center(x + 23, 1203, text, Sans, 24, FG);
            d.hit(R::mid(x, 1203, 208, 95), act)
        }
        d.label(42, 1302, "Zoom", Strong, 27, FG);
        d.center(
            360,
            1302,
            &format!("{:.2}x", c.zoom as f32 / 100.),
            Mono,
            26,
            LILAC,
        );
        text_button(d, a, 617, 1302, "Reset", A::Reset, MUTED);
        slider(d, a, 1393, A::Adjust);
        d.center(360, 1502, "Drag the photo to reframe", Sans, 24, MUTED);
    } else {
        let knobs = s.panel.knobs();
        let width = 660 / knobs.len() as i32;
        for (idx, &i) in knobs.iter().enumerate() {
            let x = 30 + idx as i32 * width + width / 2;
            let active = s.focus == i;
            d.center(
                x,
                1204,
                s.title(i),
                if active { Strong } else { Sans },
                24,
                if active { FG } else { MUTED },
            );
            if s.locks & (1 << i) != 0 {
                d.circle(x, 1167, 4, LILAC)
            }
            d.hit(R::mid(x, 1204, width, 93), A::Focus(i))
        }
        let is_mix = s.focus == 0;
        d.icon(
            if s.locked() { I::Lock } else { I::Unlock },
            62,
            1308,
            32,
            if s.locked() { LILAC } else { MUTED },
        );
        d.label(
            91,
            1308,
            if s.locked() { "Locked" } else { "Lock" },
            Sans,
            23,
            if s.locked() { LILAC } else { MUTED },
        );
        d.hit(R(22, 1261, 193, 91), A::Lock);
        d.center(360, 1308, &s.value(), Mono, 29, LILAC);
        text_button(d, a, 620, 1308, "Reset", A::Reset, MUTED);
        slider(d, a, 1401, A::Adjust);
        let strength = recipe.film.knobs[0];
        let label = format!("Strength  {strength}%");
        if editing {
            text_button(
                d,
                a,
                164,
                1512,
                &label,
                A::Focus(0),
                if is_mix { LILAC } else { MUTED },
            );
            text_button(d, a, 547, 1512, "Save as film", A::DesignRoll, LILAC);
        } else {
            text_button(
                d,
                a,
                155,
                1512,
                &label,
                A::Focus(0),
                if is_mix { LILAC } else { MUTED },
            );
            d.icon(I::Dice, 434, 1512, 32, LILAC);
            text_button(
                d,
                a,
                560,
                1512,
                if s.panel == Panel::Looks {
                    "Remix look"
                } else {
                    "Remix film"
                },
                A::Remix,
                LILAC,
            );
            d.hit(R::mid(434, 1512, 72, 90), A::Remix)
        }
    }
}

pub fn looks(d: &mut Draw, a: &App) {
    use crate::image::{Aspect, Crop};
    let s = a.studio.as_ref().unwrap();
    d.px.fill(BG);
    header(d, a, "Choose a look", I::Back);
    let area = R(34, 207, 652, 563);
    let mut film = s.recipe.film.clone();
    let mut picture = s.src.compose(s.recipe.crop, 704);
    let thumb = picture.compose(
        Crop {
            aspect: Aspect::Square,
            ..Default::default()
        },
        146,
    );
    film.effect = s.preview_effect(s.audition);
    if !a.compare {
        film.sample(s.recipe.seed, &mut picture)
    }
    d.photo(&picture, area.fit(&picture), 22);
    d.hit(area, A::Compare);
    let display = if a.compare {
        "Before"
    } else {
        s.audition.label()
    };
    d.center(360, 832, display, Strong, 35, FG);
    d.center(360, 887, s.audition.caption(), Sans, 24, MUTED);
    for (i, kind) in Look::ALL.into_iter().enumerate() {
        film.effect = s.preview_effect(kind);
        let mut small = thumb.clone();
        film.sample(s.recipe.seed, &mut small);
        let x = 111 + 166 * (i as i32 % 4);
        let y = 1023 + 224 * (i as i32 / 4);
        let card = R::mid(x, y, 143, 143);
        let on = kind == s.audition;
        d.photo(&small, card, 23);
        if on {
            d.outline(card.inside(-6), 29, 4, LILAC)
        }
        if a.pressed == Some(A::Audition(kind)) {
            d.round(card, 23, 0x60ffffff)
        }
        d.center(
            x,
            y + 109,
            kind.label(),
            Strong,
            24,
            if on { LILAC } else { FG },
        );
        d.hit(R::mid(x, y + 24, 166, 217), A::Audition(kind))
    }
    button(
        d,
        a,
        R(38, 1425, 644, 101),
        if s.audition == Look::Off {
            "Keep original"
        } else {
            "Use look"
        },
        A::ApplyLook,
        true,
    )
}
pub(super) fn shelf_tabs(d: &mut Draw, a: &App) {
    let range = a.shelf_range();
    let tabs = [
        (142, 0, "Classics"),
        (360, film::CLASSICS, "Looks"),
        (578, a.stocks.len(), "My films"),
    ];
    let active = tabs
        .iter()
        .find(|(_, i, _)| *i == range.start && a.picker != a.total())
        .map(|&(x, _, _)| {
            let r = d.rails.follow(R::mid(x, 246, 207, 66));
            d.round(r, 33, 0xff352e45);
            r
        });
    for (x, i, t) in tabs {
        let enabled = i < a.total();
        let color = if enabled {
            active.map_or(FG, |r| tab_color(r, x, FG, LILAC))
        } else {
            0xff817c8a
        };
        d.center(x, 246, t, Strong, 26, color);
        if enabled {
            d.hit(R::mid(x, 246, 215, 93), A::Pick(i))
        }
    }
}
pub(super) fn studio_tabs(d: &mut Draw, a: &App) {
    let s = a.studio.as_ref().unwrap();
    let editing = s.editing();
    let recipe = &s.recipe;
    let groups = &Panel::ALL[..if editing { 5 } else { 4 }];
    let each = 660 / groups.len() as i32;
    let center = |i: usize| 30 + each * i as i32 + each / 2;
    let focus = groups.iter().position(|g| *g == s.panel).unwrap_or(0);
    let marker = d.rails.follow(R::mid(center(focus), 1101, each - 10, 66));
    d.round(marker, 34, 0xff322b40);
    for (i, &group) in groups.iter().enumerate() {
        let x = center(i);
        let on = s.panel == group;
        d.center(
            x,
            1101,
            group.name(),
            Strong,
            if editing { 24 } else { 26 },
            tab_color(marker, x, MUTED, LILAC),
        );
        if group == Panel::Looks && !on && recipe.film.effect.kind != Look::Off {
            d.circle(x, 1135, 4, LILAC)
        }
        d.hit(R::mid(x, 1101, each, 98), A::Select(group));
    }

    let knobs = s.panel.knobs();
    if let Some(i) = knobs.iter().position(|&id| id == s.focus) {
        let width = 660 / knobs.len() as i32;
        let x = 30 + i as i32 * width + width / 2;
        let line = d.rails.follow(R::mid(x, 1242, 56, 5));
        d.round(line, 3, LILAC)
    }
}
