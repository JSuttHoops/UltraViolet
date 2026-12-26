//! Exercise the same 720 x 1600 compositor and gesture targets as the phone.
use std::sync::Arc;
use ultraviolet::{
    app::{Action as A, App, Page, Section},
    body::{GLASS, SHUTTER},
    draw::{Color, R, W},
    effects::Look,
    film::{self, Mode},
    sound::Cue,
    store::{Finish, Frame, Store},
    studio::Panel,
    touch::Touch,
    ui::Ui,
    wrap::Layer,
};
mod common;
use common::{chart, temp};

fn ready(dir: &Store) -> App {
    let mut a = App::open(dir.clone());
    a.act(A::Begin);
    a.close_tip();
    let pic = Arc::new(chart());
    a.feed(Frame::Rgb(pic.clone()), pic);
    a.haptic = None;
    a.tick(1000);
    a
}

fn pixels(ui: &Ui, r: R) -> Vec<Color> {
    (r.1..r.bottom())
        .flat_map(|y| {
            let i = (y * W + r.0) as usize;
            ui.d.px[i..i + r.2 as usize].iter().copied()
        })
        .collect()
}

fn advance(a: &mut App, ui: &mut Ui, dt: u64) {
    a.tick(a.now + dt);
    ui.render(a);
}

#[test]
fn cap_moves_with_the_sound_and_returns_after_a_fast_save() {
    for finish in [Finish::Graphite, Finish::Pearl] {
        let dir = temp();
        let mut a = ready(&dir);
        a.settings.finish = finish;
        let mut ui = Ui::new();
        ui.render(&a);
        let cap = |ui: &Ui| pixels(ui, SHUTTER);
        let resting = cap(&ui);
        let mut t = Touch::default();
        let (x, y) = (SHUTTER.cx(), SHUTTER.cy());
        t.event(&mut a, &ui.d, 1, x, y, 0);
        advance(&mut a, &mut ui, 80);
        let half = cap(&ui);
        assert!(half != resting);
        assert!(a.flash.is_none() && a.sound.is_none() && !a.busy());
        t.event(&mut a, &ui.d, 3, x, y, 0);
        assert_eq!(a.sound.take(), Some(Cue::Shutter));
        assert_eq!(a.haptic.take(), Some("press"));
        assert_eq!(a.flash, Some(a.now));
        ui.render(&a);
        assert!(cap(&ui) != half && cap(&ui) != resting);
        a.finish();
        assert!(!a.busy());
        advance(&mut a, &mut ui, 52);
        let bottom = cap(&ui);
        assert!(bottom != half && bottom != resting);
        advance(&mut a, &mut ui, 300);
        assert!(
            cap(&ui) == bottom,
            "a completed save must not pop the cap up"
        );
        advance(&mut a, &mut ui, 215);
        assert!(cap(&ui) != bottom && cap(&ui) != resting && ui.moving(&a));
        advance(&mut a, &mut ui, 400);
        assert!(cap(&ui) == resting && !ui.moving(&a));
        assert!(a.sound.is_none());
        assert_eq!(a.album.len(), 1);
    }
}

#[test]
fn dragging_off_the_button_and_canceling_a_timer_never_trips_the_shutter() {
    let dir = temp();
    let mut a = ready(&dir);
    let mut ui = Ui::new();
    ui.render(&a);
    let idle = pixels(&ui, SHUTTER);
    let mut t = Touch::default();
    t.event(&mut a, &ui.d, 1, 360, 1286, 0);
    advance(&mut a, &mut ui, 32);
    t.event(&mut a, &ui.d, 2, 550, 1286, 0);
    t.event(&mut a, &ui.d, 3, 550, 1286, 0);
    ui.render(&a);
    assert!(pixels(&ui, SHUTTER) == idle);
    a.timer = 3;
    a.act(A::Shutter);
    advance(&mut a, &mut ui, 1200);
    assert!(a.flash.is_none());
    a.act(A::Shutter);
    advance(&mut a, &mut ui, 3000);
    assert!(pixels(&ui, SHUTTER) == idle);
    assert!(a.album.is_empty() && a.sound.is_none() && a.flash.is_none());
}

const MODES: R = R(30, 1452, 660, 82);

#[test]
fn reversals_start_at_the_visible_frame_and_capture_always_uses_the_chosen_mode() {
    let dir = temp();
    let mut a = ready(&dir);
    let mut ui = Ui::new();
    ui.render(&a);
    let before = pixels(&ui, MODES);
    let roll = pixels(&ui, GLASS);
    let photo = R(100, 300, 460, 520);
    let film = pixels(&ui, photo);
    a.act(A::SetMode(Mode::Clean));
    ui.render(&a);
    assert!(ui.moving(&a) && ui.refresh_finder(&a).is_none());
    assert!(pixels(&ui, MODES) == before && pixels(&ui, photo) == film);
    advance(&mut a, &mut ui, 103);
    let halfway = ui.d.px.clone();
    assert!(
        pixels(&ui, MODES) != before && pixels(&ui, photo) != film && pixels(&ui, GLASS) != roll
    );
    assert_eq!(ui.d.at(144, 1492), Some(A::SetMode(Mode::Both)));
    a.act(A::SetMode(Mode::Both));
    ui.render(&a);
    assert!(ui.d.px == halfway, "no jump to the previous target");
    advance(&mut a, &mut ui, 75);
    assert!(ui.d.px != halfway);
    a.act(A::Shutter);
    ui.render(&a);
    a.finish();
    assert!(a.album[0].paired());
    advance(&mut a, &mut ui, 2500);
    assert!(!ui.moving(&a));
    assert!(ui.refresh_finder(&a).is_some());
    assert!(pixels(&ui, GLASS) == roll);
}

#[test]
fn switching_off_motion_midflight_always_paints_the_final_state() {
    let dir = temp();
    let mut a = ready(&dir);
    let mut ui = Ui::new();
    for reduced in [false, true] {
        a.reduced = false;
        a.settings.motion = true;
        a.act(A::SetMode(Mode::Film));
        ui.render(&a);
        advance(&mut a, &mut ui, 310);
        a.act(A::SetMode(Mode::Clean));
        ui.render(&a);
        advance(&mut a, &mut ui, 45);
        assert!(ui.moving(&a));
        a.reduced = reduced;
        a.settings.motion = reduced;
        ui.render(&a);
        assert!(!ui.moving(&a));
        let clean = ui.d.px.clone();
        ui.trim();
        ui.render(&a);
        assert!(ui.d.px == clean);
        a.act(A::Shutter);
        ui.render(&a);
        assert!(ui.d.px == clean);
        a.finish();
        advance(&mut a, &mut ui, 3000);
    }
}

fn glide(a: &mut App, ui: &mut Ui, action: A, area: R) {
    advance(a, ui, 600);
    advance(a, ui, 600);
    let first = pixels(ui, area);
    let mut full = Ui::new();
    full.render(a);
    a.act(action);
    a.finish();
    ui.render(a);
    assert!(ui.moving(a), "{action:?} should animate");
    let hits = ui.d.hits.clone();
    full.render(a);
    // A new filter may take longer to prepare than the animation lasts.
    for renderer in [&mut *ui, &mut full] {
        renderer.presented(a.now, a.now + 410);
    }
    let mut mid = Vec::new();
    for dt in [410 + 44, 81, 170] {
        a.dirty = false;
        a.tick(a.now + dt);
        let fast = ui.advance_switch(a);
        if matches!(
            a.page(),
            Page::Camera | Page::Viewer | Page::Films | Page::Studio | Page::Library | Page::Looks
        ) {
            assert!(fast.is_some(), "{action:?} missed the cached redraw");
        }
        if fast.is_none() {
            ui.render(a);
        }
        full.render(a);
        let diff = ui.d.px.iter().zip(&full.d.px).position(|(p, q)| p != q);
        assert!(
            diff.is_none(),
            "{action:?} diverged at {:?}",
            diff.map(|i| (i % 720, i / 720))
        );
        if dt == 81 {
            mid = pixels(ui, area);
        }
    }
    let last = pixels(ui, area);
    assert!(
        mid != first && mid != last && first != last,
        "{action:?} needs intermediate pixels"
    );
    assert_eq!(ui.d.hits, hits, "{action:?} moved the touch targets");
    assert!(!ui.moving(a), "{action:?} never settled");
}

#[test]
fn slow_first_frames_leave_the_whole_glide_and_match_full_resolution_redraws() {
    let dir = temp();
    let mut a = ready(&dir);
    let mut ui = Ui::new();
    for mode in [Mode::Clean, Mode::Both, Mode::Film, Mode::Both] {
        glide(&mut a, &mut ui, A::SetMode(mode), MODES);
    }
}

#[test]
fn shelf_studio_and_canister_switches_move_independently_of_their_hit_targets() {
    let dir = temp();
    let mut a = ready(&dir);
    let mut ui = Ui::new();
    a.act(A::Films);
    a.close_tip();
    glide(&mut a, &mut ui, A::Pick(film::CLASSICS), R(0, 202, W, 80));
    a.act(A::NewFilm);
    a.close_tip();
    assert_eq!(a.page(), Page::Studio);
    glide(&mut a, &mut ui, A::Select(Panel::Color), R(0, 1060, W, 80));
    glide(&mut a, &mut ui, A::Focus(4), R(0, 1238, W, 10));
    a.act(A::ShowLooks);
    glide(
        &mut a,
        &mut ui,
        A::Audition(Look::Prism),
        R(35, 220, 650, 540),
    );
    a.act(A::Back);
    a.act(A::DesignRoll);
    glide(
        &mut a,
        &mut ui,
        A::ColorLayer(Layer::Ink),
        R(30, 698, 340, 75),
    );
}

#[test]
fn library_filter_pair_and_settings_transitions_finish_and_release_their_frames() {
    let dir = temp();
    let mut a = ready(&dir);
    let mut ui = Ui::new();
    a.act(A::Settings);
    glide(&mut a, &mut ui, A::Sounds, R(550, 1110, 150, 90));
    a.act(A::Back);
    a.act(A::SetMode(Mode::Both));
    a.act(A::Shutter);
    a.finish();
    a.act(A::Library);
    glide(
        &mut a,
        &mut ui,
        A::Section(Section::Pairs),
        R(0, 203, W, 90),
    );
    a.act(A::Open(a.album[0].id));
    a.finish();
    glide(&mut a, &mut ui, A::Pair(true), R(112, 1279, 496, 90));
    glide(&mut a, &mut ui, A::Pair(false), R(170, 340, 370, 615));
    ui.trim();
    ui.render(&a);
    assert!(!ui.moving(&a));
}

#[test]
fn shutter_repaints_match_full_frames_while_a_pair_is_being_written() {
    let dir = temp();
    let mut a = ready(&dir);
    a.act(A::SetMode(Mode::Both));
    let mut fast = Ui::new();
    let mut full = Ui::new();
    fast.prepare_motion();
    for ui in [&mut fast, &mut full] {
        ui.render(&a);
    }
    a.act(A::Shutter);
    for ui in [&mut fast, &mut full] {
        ui.render(&a);
    }
    a.dirty = false;
    let at = a.now;
    // Drive only the presentation clock. Do not reap the writer until the
    // final animation frame, even if the test JPEG has already finished.
    for dt in [20, 55, 165, 280, 350, 409, 505, 665, 763, 899, 933] {
        a.now = at + dt;
        let damage = fast.advance_shutter(&a).expect("partial shutter frame");
        if dt > 280 {
            assert_eq!(damage, SHUTTER);
        }
        full.render(&a);
        assert!(
            fast.d.px == full.d.px,
            "incorrect cached shutter at {dt} ms"
        );
        assert_eq!(fast.d.hits, full.d.hits);
    }
    a.now = at + 955;
    assert!(fast.advance_shutter(&a).is_none());
    a.finish();
    assert!(a.album[0].paired());
    assert!(fast.advance_shutter(&a).is_none());
}

#[test]
fn mode_preference_sync_waits_out_the_glide_but_never_a_suspend() {
    let dir = temp();
    let mut a = ready(&dir);
    let mut ui = Ui::new();
    ui.render(&a);
    a.act(A::SetMode(Mode::Clean));
    ui.render(&a);
    ui.presented(a.now, a.now + 360);
    a.tick_frame(a.now + 420, ui.switching());
    assert_eq!(dir.settings().unwrap().mode, Mode::Film);
    a.tick_frame(a.now + 300, ui.switching());
    ui.render(&a);
    assert!(!ui.switching());
    a.tick_frame(a.now + 1, ui.switching());
    assert_eq!(dir.settings().unwrap().mode, Mode::Clean);
    a.act(A::SetMode(Mode::Both));
    ui.render(&a);
    assert!(ui.switching());
    a.suspend();
    ui.trim();
    assert!(!ui.switching());
    assert_eq!(dir.settings().unwrap().mode, Mode::Both);
}

#[test]
fn sliding_pages_match_their_final_frames_in_both_directions() {
    let dir = temp();
    let mut a = ready(&dir);
    let mut fast = Ui::new();
    let mut full = Ui::new();
    fast.render(&a);
    full.render(&a);
    for action in [A::Settings, A::Guide, A::Back, A::Back] {
        let initial = fast.d.px.clone();
        a.act(action);
        let now = a.now;
        for ui in [&mut fast, &mut full] {
            ui.render(&a);
            ui.presented(now, now + 460);
            assert!(ui.d.px == initial);
        }
        a.dirty = false;
        for dt in [20, 75, 157, 230] {
            a.now = now + 460 + dt;
            assert!(fast.advance_switch(&a).is_some());
            full.render(&a);
            assert!(fast.d.px == full.d.px, "cached page differs at {dt}");
            assert_eq!(fast.d.hits, full.d.hits);
            assert!(fast.d.px != initial);
        }
        assert!(!fast.switching());
    }
}
