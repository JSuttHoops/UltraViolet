use super::*;
use crate::{
    app::CameraState as Cam,
    body::*,
    film::{Film, Mode},
    store::Finish,
};
pub fn draw(d: &mut Draw, a: &App, cache: &mut Option<Shell>) {
    let pearl = a.settings.finish == Finish::Pearl;
    let clean = Film::clean();
    let film = if a.settings.mode == Mode::Clean {
        &clean
    } else {
        &a.working
    };
    let body = Body::new(a.settings.finish, a.settings.texture, film);
    Shell::paint(cache, body, d);
    let accent = if pearl { 0xff7844a9 } else { LILAC };
    let ink = if pearl { 0xff434146 } else { 0xffdfdfe3 };
    crate::mark::dots(
        d,
        216,
        127,
        3,
        if pearl { 0xffa073d0 } else { 0xffeadbff },
        if pearl { 0xff623791 } else { 0xffaa7ef5 },
    );
    d.center(396, 127, "U L T R A V I O L E T", Mono, 23, ink);
    for (r, i, act) in [
        (TIMER, I::Timer, A::Timer),
        (SETTINGS, I::Settings, A::Settings),
    ] {
        if a.pressed == Some(act) {
            d.round(r, 39, if pearl { 0x19000000 } else { 0x19ffffff })
        }
        d.icon(
            i,
            r.cx(),
            r.cy(),
            40,
            if act == A::Timer && a.timer != 0 {
                accent
            } else {
                ink
            },
        );
        d.hit(r.inside(-13), act)
    }
    if a.timer != 0 {
        d.center(
            TIMER.right() + 7,
            128,
            &a.timer.to_string(),
            Mono,
            21,
            accent,
        )
    }
    switch(d, a, pearl, ink, accent);
    if let Some(p) = &a.preview {
        preview(d, a, p);
        let plain = a.compare || a.settings.mode == Mode::Clean;
        let f = if plain { &clean } else { film };
        d.hit(MAT, A::CameraPreview);
        let y = 1051;
        if a.quick {
            d.icon(I::Sun, 94, 953, 32, FG);
            d.label(128, 953, "Exposure", Sans, 25, FG);
            let knob = a.working.knobs[1];
            d.center(360, 953, &crate::film::value(1, knob), Mono, 23, LILAC);
            text_button(d, a, 592, 953, "Done", A::Quick, LILAC);
            slider(d, a, 1033, A::QuickAdjust)
        } else {
            d.round(R(77, y - 13, 9, 26), 4, f.paper);
            let title = if plain { "Clean JPEG" } else { &f.name };
            let label = d.fit_text(title, Mono, 25, 211);
            d.label(106, y, &label, Mono, 25, 0xffe8e6e5);
            d.hit(R(50, 1007, 279, 91), A::Films);
            let z = a.lens.zoom;
            let zz = if z.is_multiple_of(100) {
                format!("{}×", z / 100)
            } else {
                format!("{:.1}×", z as f32 / 100.)
            };
            if z != 100 {
                d.round(R::mid(388, y, 101, 56), 28, 0xff352e45)
            }
            d.center(388, y, &zz, Mono, 24, if z == 100 { FG } else { LILAC });
            d.hit(R::mid(388, y, 112, 92), A::Zoom);
            d.center(507, y, a.aspect().label(), Mono, 24, 0xffcccad2);
            d.hit(R::mid(507, y, 119, 91), A::Ratio);
            d.fill(R(569, 1032, 1, 38), 0xff36363a);
            d.icon(I::Sliders, 622, y, 40, if plain { 0xff76747c } else { FG });
            d.hit(R::mid(622, y, 102, 91), A::Quick);
        }
    } else {
        let (title, hint) = match a.camera {
            Cam::Denied => ("Camera access is off", "Allow it in VioletOS settings."),
            Cam::Failed => ("Camera unavailable", "Check access, then try again."),
            Cam::Prompt => ("Camera access", "Allow the camera to use the finder."),
            _ => ("UltraViolet", "Opening the camera"),
        };
        crate::mark::dots(d, 360, 510, 7, 0xffdfcaff, 0xff9a63ed);
        d.center(360, 639, title, Strong, 36, FG);
        d.center(360, 702, hint, Sans, 26, MUTED);
        if matches!(a.camera, Cam::Denied | Cam::Failed) {
            button(
                d,
                a,
                R::mid(360, 820, 260, 90),
                "Try again",
                A::Retry,
                false,
            )
        }
    }
    d.hit(GLASS.inside(-16), A::Films);
    if a.pressed == Some(A::Films) {
        d.round(GLASS, 48, 0x36000000);
        d.outline(GLASS, 48, 3, accent)
    }
    if let Some(shot) = a.album.iter().find(|p| !p.trash) {
        if let Some(pic) = a.thumb(shot.id) {
            d.photo(pic, PLAY.inside(9), 25);
            d.grad(
                R(PLAY.0 + 9, PLAY.bottom() - 61, 124, 52),
                21,
                0x00000000,
                0xbd000000,
            );
            d.center(
                PLAY.cx(),
                PLAY.bottom() - 31,
                &format!("{:03}", a.album.iter().filter(|s| !s.trash).count()),
                Mono,
                21,
                FG,
            );
            d.outline(PLAY.inside(10), 24, 2, 0x41ffffff);
        }
    }
    if a.pressed == Some(A::Library) {
        d.round(PLAY, 33, 0x45ffffff)
    }
    d.hit(PLAY.inside(-12), A::Library);
    for (r, i, act) in [(SHUTTER, None, A::Shutter), (FLIP, Some(I::Flip), A::Flip)] {
        d.hit(r.inside(-16), act);
        if a.pressed == Some(act)
            || act == A::Shutter
                && a.motion()
                && a.flash.is_some_and(|t| a.now.saturating_sub(t) < 116)
        {
            key(d, r, pearl, i, true)
        }
    }
    if a.busy() {
        d.outline(SHUTTER.inside(5), 101, 4, accent);
        let phase = if a.motion() {
            (a.now % 1000) as f32 * std::f32::consts::TAU / 1000.
        } else {
            0.
        };
        d.circle(
            SHUTTER.cx() + (phase.sin() * 100.) as i32,
            SHUTTER.cy() - (phase.cos() * 100.) as i32,
            8,
            accent,
        )
    }
    if a.due.is_some() {
        d.round(R::mid(SHUTTER.cx(), SHUTTER.cy(), 40, 40), 8, accent);
    }
}
fn switch(d: &mut Draw, a: &App, pearl: bool, ink: Color, accent: Color) {
    let y = 1492;
    let base = R::mid(360, y, 473, 83);
    d.grad(
        base.inside(-2),
        44,
        if pearl { 0xffb3b1b5 } else { 0xff0a0a0b },
        if pearl { 0xffffffff } else { 0xff414143 },
    );
    d.grad(
        base,
        42,
        if pearl { 0xffd2d0d3 } else { 0xff070709 },
        if pearl { 0xffdfdde0 } else { 0xff101011 },
    );
    let t = if a.motion() {
        a.mode_at
            .map(|t| smooth(a.now.saturating_sub(t) as f32 / 176.))
            .unwrap_or(1.)
    } else {
        1.
    };
    let slide = a.from_mode as i32 as f32 * (1. - t) + a.settings.mode as i32 as f32 * t;
    let active = R::mid(207 + (slide * 153.).round() as i32, y, 151, 69);
    d.shadow(active.moved(0, 3), 34, 6, 0x43000000);
    d.grad(
        active,
        34,
        if pearl { WHITE } else { 0xff47424e },
        if pearl { 0xfff0eef3 } else { 0xff2b2732 },
    );
    d.outline(active, 34, 1, if pearl { 0x35ffffff } else { 0x5b998ba9 });
    for (n, m) in [Mode::Film, Mode::Both, Mode::Clean]
        .into_iter()
        .enumerate()
    {
        let x = 207 + n as i32 * 153;
        let on = m == a.settings.mode;
        d.center(
            x,
            y,
            m.label(),
            if on { Strong } else { Sans },
            27,
            if on { accent } else { ink },
        );
        d.hit(R::mid(x, y, 153, 110), A::SetMode(m));
    }
}
fn corners(d: &mut Draw, r: R) {
    let q = r.inside(25);
    for (x, sx) in [(q.0, 1), (q.right(), -1)] {
        for (y, sy) in [(q.1, 1), (q.bottom(), -1)] {
            let cut = R(
                if sx == 1 { x - 6 } else { x - 41 },
                if sy == 1 { y - 6 } else { y - 41 },
                47,
                47,
            );
            d.clip = SCREEN.intersect(cut);
            d.outline(q, 11, 4, 0x8afdf9f3);
        }
    }
    d.clip = SCREEN;
}
pub(super) fn preview(d: &mut Draw, a: &App, p: &crate::image::Photo) {
    let mut image = p.compose(a.camera_crop(), 920);
    let plain = a.compare || a.settings.mode == Mode::Clean;
    if !plain {
        a.working.sample(7311, &mut image)
    }
    let area = crate::zoom::finder(a.quick);
    let photo = area.fit(&image);
    d.photo(&image, photo, 27);
    if a.settings.grid {
        for i in 1..=2 {
            let v = photo.0 + i * photo.2 / 3;
            let u = photo.1 + i * photo.3 / 3;
            d.line(v, photo.1, v, photo.bottom() - 1, 1, 0x6dffffff);
            d.line(photo.0, u, photo.right() - 1, u, 1, 0x6dffffff);
        }
    }
    corners(d, photo);

    if a.zoom_at.is_some_and(|at| a.now.saturating_sub(at) < 820) && a.due.is_none() {
        let y = photo.1 + 75;
        let detail = a
            .output_size()
            .map(|(w, h)| format!("{w} × {h}"))
            .unwrap_or_default();
        d.round(R::mid(360, y + 8, 188, 92), 32, 0xc00a090d);
        d.center(
            360,
            y - 9,
            &format!("{:.2}×", a.lens.zoom as f32 / 100.),
            Mono,
            27,
            WHITE,
        );
        d.center(360, y + 26, &detail, Mono, 20, 0xffe5def4)
    }
    if let Some(due) = a.due {
        let num = due.saturating_sub(a.now).div_ceil(1000);
        d.circle(photo.cx(), photo.cy(), 82, 0x80000000);
        d.center(photo.cx(), photo.cy(), &num.to_string(), Strong, 96, WHITE)
    }
    if let Some(t) = a
        .flash
        .filter(|t| a.motion() && a.now.saturating_sub(*t) < 280)
    {
        let k = smooth(a.now.saturating_sub(t) as f32 / 280.);
        d.round(photo, 27, alpha(BLACK, (247. * (1. - k)) as u32));
        d.outline(
            photo.inside(3),
            24,
            3,
            alpha(WHITE, (210. * (1. - k)) as u32),
        );
    }
}
