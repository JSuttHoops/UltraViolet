//! Drive the real gestures and hit regions at phone resolution. No camera or
//! permission service should be needed before the person taps Open camera.
use std::{fs, sync::Arc};
use ultraviolet::{
    app::{Action as A, App, Intro, Page, Tip},
    film::{self, Mode},
    store::{Frame, Settings, Store, Tips},
    touch::Touch,
    ui::Ui,
};
mod common;
use common::{chart, temp};

fn frame(a: &mut App) {
    let p = Arc::new(chart());
    a.feed(Frame::Rgb(p.clone()), p)
}
fn tap(a: &mut App, ui: &mut Ui, x: i32, y: i32, expected: A) {
    ui.render(a);
    assert_eq!(ui.d.at(x, y), Some(expected));
    let mut finger = Touch::default();
    finger.event(a, &ui.d, 1, x, y, 1000);
    finger.event(a, &ui.d, 3, x, y, 85000);
}
fn replay(a: &mut App) {
    a.act(A::Settings);
    a.act(A::Guide);
    a.act(A::Replay);
    assert_eq!(a.page(), Page::Welcome)
}
fn start(store: &Store) -> App {
    let mut a = App::open(store.clone());
    a.reduced = true;
    if a.page() == Page::Welcome {
        a.act(A::Begin);
    }
    frame(&mut a);
    a
}
#[test]
fn first_run_is_a_draft_until_open_camera_and_commits_before_consent() {
    let dir = temp();
    let mut a = App::open(dir.0.clone());
    assert_eq!(a.page(), Page::Welcome);
    assert_eq!(a.intro.mode, Mode::Film);
    a.act(A::Back);
    frame(&mut a);
    a.act(A::Shutter);
    assert!(a.frame.is_none() && a.preview.is_none() && !a.busy());
    let mut ui = Ui::new();
    a.reduced = true;
    ui.render(&a);
    assert!(!ui.moving(&a));
    let mut t = Touch::default();
    for (kind, x) in [(1, 467), (2, 341), (3, 106)] {
        t.event(&mut a, &ui.d, kind, x, 533, 0);
    }
    assert_eq!(a.intro_film(0), 1);
    assert!(a.intro.settle.is_none());
    tap(&mut a, &mut ui, 144, 1113, A::SetMode(Mode::Both));
    assert_eq!(a.intro.mode, Mode::Both);
    assert_eq!(a.settings.mode, Mode::Film);
    // Even if the system icon was saved during the intro, it must resume here.
    a.settings.icon_set = true;
    a.remember();
    a.suspend();
    let reopened = App::open(dir.0.clone());
    assert_eq!(reopened.page(), Page::Welcome);
    assert_eq!(reopened.intro.mode, Mode::Film);
    assert_eq!(reopened.intro_film(0), 0);
    tap(&mut a, &mut ui, 360, 1384, A::Begin);
    assert_eq!(a.page(), Page::Camera);
    assert_eq!(a.settings.mode, Mode::Both);
    assert_eq!(a.working, a.stocks[1]);
    assert_eq!(dir.settings().unwrap(), a.settings);
    let reopened = App::open(dir.0.clone());
    assert_eq!(reopened.page(), Page::Camera);
    assert_eq!(reopened.working, a.working);
    assert_eq!(reopened.settings.tips, Tips::returning());
    assert_eq!(reopened.intro.tip, None);
}
#[test]
fn shared_mode_control_keeps_film_centered_and_preserves_old_catalog_keys() {
    let dir = temp();
    let mut a = App::open(dir.0.clone());
    a.reduced = true;
    assert_eq!(Mode::default(), Mode::Film);
    assert_eq!(
        Mode::ORDER.map(Mode::label),
        ["Both", "Film", "Unprocessed"]
    );
    assert_eq!(serde_json::to_string(&Mode::Clean).unwrap(), "\"Clean\"");
    let mut ui = Ui::new();
    for y in [1113, 1492] {
        for (x, m) in [(144, Mode::Both), (360, Mode::Film), (576, Mode::Clean)] {
            tap(&mut a, &mut ui, x, y, A::SetMode(m));
            if a.page() == Page::Welcome {
                assert_eq!(a.intro.mode, m);
            } else {
                assert_eq!(a.settings.mode, m);
            }
        }
        if a.page() == Page::Welcome {
            a.act(A::Begin);
            frame(&mut a);
        }
    }
    a.act(A::Shutter);
    a.finish();
    assert_eq!(a.album[0].label(), "Unprocessed");
    assert_eq!(dir.settings().unwrap().mode, Mode::Clean);
    assert_eq!(dir.album().unwrap()[0].label(), "Unprocessed");
}
#[test]
fn canister_tip_waits_for_a_frame_then_expires_without_swallowing_the_shutter() {
    let dir = temp();
    let mut a = App::open(dir.0.clone());
    a.act(A::Begin);
    a.tick(30500);
    assert_eq!(a.intro.tip, Some(Tip::Canister));
    frame(&mut a);
    a.tick(30500 + Intro::POINTER_MS - 1);
    frame(&mut a);
    assert_eq!(a.intro.tip, Some(Tip::Canister));
    let mut ui = Ui::new();
    ui.render(&a);
    assert_eq!(ui.d.at(392, 1118), Some(A::Films));
    assert_eq!(ui.d.at(360, 1285), Some(A::Shutter));
    a.tick(30500 + Intro::POINTER_MS);
    assert_eq!(a.intro.tip, None);
    ui.render(&a);
    assert_ne!(ui.d.at(392, 1118), Some(A::Films));
    replay(&mut a);
    a.act(A::Begin);
    frame(&mut a);
    tap(&mut a, &mut ui, 360, 1285, A::Shutter);
    assert!(a.busy());
    assert_eq!(a.intro.tip, None);
    a.finish();
}
#[test]
fn legacy_install_skips_welcome_and_can_cancel_or_replay_without_losing_custom_film() {
    let dir = temp();
    let mut film = film::stocks()[1].clone();
    film.code = "U01".into();
    film.name = "Evening".into();
    let settings = Settings {
        mode: Mode::Clean,
        active: film::stocks().len(),
        custom: vec![film.clone()],
        quality: 88,
        ..Settings::default()
    };
    dir.set(&settings).unwrap();
    let path = dir.path("settings.json");
    let mut old: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    let map = old.as_object_mut().unwrap();
    map.remove("tips");
    map.remove("sounds");
    fs::write(&path, serde_json::to_vec(&old).unwrap()).unwrap();
    let mut a = start(&dir);
    assert_eq!(a.settings.tips, Tips::returning());
    assert_eq!(a.working, film);
    assert!(a.settings.sounds);
    let saved = fs::read(&path).unwrap();
    let mut ui = Ui::new();
    tap(&mut a, &mut ui, 635, 128, A::Settings);
    tap(&mut a, &mut ui, 360, 1392, A::Guide);
    tap(&mut a, &mut ui, 360, 1460, A::Replay);
    assert_eq!(a.intro_film(0), a.settings.active);
    tap(&mut a, &mut ui, 630, 536, A::TurnRoll(1));
    assert_eq!(a.intro_film(0), 0);
    a.act(A::SetMode(Mode::Both));
    tap(&mut a, &mut ui, 68, 143, A::Back);
    assert_eq!(a.page(), Page::Guide);
    assert_eq!(a.working, film);
    assert_eq!(a.settings.mode, Mode::Clean);
    assert_eq!(fs::read(&path).unwrap(), saved);
    a.act(A::Replay);
    a.act(A::Begin);
    assert_eq!(a.page(), Page::Camera);
    assert_eq!(a.working, film);
    assert_eq!(a.settings.quality, 88);
    assert_eq!(a.settings.custom, [film]);
}
#[test]
fn preview_controls_and_studio_lock_work_while_learning_and_hints_stay_dismissed() {
    let dir = temp();
    let mut a = start(&dir);
    let mut ui = Ui::new();
    tap(&mut a, &mut ui, 606, 1290, A::Films);
    assert_eq!(a.intro.tip, Some(Tip::Preview));
    ui.render(&a);
    assert_eq!(ui.d.at(134, 1319), Some(A::TipBody));
    assert!(!ui
        .d
        .hits
        .iter()
        .any(|(_, action)| matches!(action, A::Load | A::Strength)));
    let mut touch = Touch::default();
    touch.event(&mut a, &ui.d, 1, 360, 546, 0);
    a.tick(350);
    touch.tick(&mut a);
    assert!(a.compare);
    touch.event(&mut a, &ui.d, 3, 360, 546, 0);
    assert!(!a.compare);
    tap(&mut a, &mut ui, 339, 1050, A::Pick(1));
    assert_eq!(a.intro.tip, Some(Tip::Make));
    assert_eq!(a.picker, 1);
    ui.render(&a);
    assert_eq!(ui.d.at(606, 143), Some(A::NewFilm));
    assert_eq!(ui.d.at(513, 1462), Some(A::Load));
    assert_eq!(ui.d.at(654, 1319), Some(A::Strength));
    for (kind, x) in [(1, 654), (2, 526), (3, 382)] {
        touch.event(&mut a, &ui.d, kind, x, 1319, 0);
    }
    assert_eq!(a.intro.tip, None);
    assert!((40..70).contains(&a.picked.knobs[0]));
    tap(&mut a, &mut ui, 606, 143, A::NewFilm);
    assert_eq!(a.intro.tip, Some(Tip::Remix));
    let first = a.studio.as_ref().unwrap().recipe.film.knobs[1];
    tap(&mut a, &mut ui, 110, 1305, A::Lock);
    assert_eq!(a.intro.tip, None);
    tap(&mut a, &mut ui, 652, 972, A::Remix);
    let studio = a.studio.as_ref().unwrap();
    assert!(studio.locked());
    assert_eq!(studio.recipe.film.knobs[1], first);
    a.suspend();
    let mut b = start(&dir);
    b.act(A::Films);
    assert_eq!(b.intro.tip, None);
    b.act(A::NewFilm);
    assert_eq!(b.intro.tip, None);
}
#[test]
fn skip_and_replay_reset_only_film_guidance() {
    let dir = temp();
    let mut a = start(&dir);
    let mut ui = Ui::new();
    a.step_film(1);
    assert!(a.settings.tips.swipe);
    assert!(a.toast.is_some());
    a.tick(2300);
    a.step_film(1);
    assert!(a.toast.is_none());
    a.act(A::Films);
    tap(&mut a, &mut ui, 361, 1455, A::TipSkip);
    assert_eq!(a.intro.tip, None);
    a.act(A::Back);
    a.act(A::Films);
    assert_eq!(a.intro.tip, None);
    a.act(A::Back);
    a.working.knobs[1] = 33;
    replay(&mut a);
    a.act(A::Begin);
    assert_eq!(a.working.knobs[1], 33);
    assert_eq!(a.settings.tips, Tips::returning());
    a.act(A::Films);
    tap(&mut a, &mut ui, 548, 1454, A::TipNext);
    assert_eq!(a.intro.tip, Some(Tip::Make));
    tap(&mut a, &mut ui, 600, 278, A::TipNext);
    assert_eq!(a.intro.tip, None);
    a.act(A::NewFilm);
    tap(&mut a, &mut ui, 600, 735, A::TipNext);
    assert_eq!(a.intro.tip, None);
}
#[test]
fn carousel_wraps_and_settles_then_stops_rendering() {
    let dir = temp();
    let mut a = App::open(dir.0.clone());
    let mut ui = Ui::new();
    assert!(ui.moving(&a));
    a.tick(700);
    assert!(!ui.moving(&a));
    a.act(A::TurnRoll(-1));
    assert_eq!(a.intro_film(0), film::CLASSICS - 1);
    for dt in [0, 30, 80, 110, 200, 325] {
        a.tick(700 + dt);
        ui.render(&a);
    }
    assert!(!ui.moving(&a));
    for i in 0..film::CLASSICS {
        a.act(A::TurnRoll(1));
        assert_eq!(a.intro_film(0), i);
        a.drag_intro(45, true);
        assert_eq!(a.intro_film(0), i);
        a.tick(a.now + 400);
        ui.render(&a);
    }
    a.reduced = true;
    a.act(A::TurnRoll(1));
    assert!(!ui.moving(&a));
    a.drag_intro(200, false);
    Touch::default().cancel(&mut a);
    assert_eq!(a.intro.drag, 0);
}

#[test]
fn editing_a_photo_does_not_consume_the_first_film_tips() {
    let dir = temp();
    let mut a = start(&dir);
    a.act(A::Shutter);
    a.finish();
    a.act(A::Library);
    a.act(A::Open(a.album[0].id));
    a.finish();
    a.act(A::Edit);
    a.finish();
    assert_eq!(a.page(), Page::Studio);
    assert_eq!(a.intro.tip, None);
    a.act(A::Films);
    assert!(a.selecting_edit());
    assert_eq!(a.intro.tip, None);
    a.suspend();
    assert_eq!(dir.settings().unwrap().tips, Tips::returning());
    let mut b = start(&dir);
    b.act(A::Films);
    assert_eq!(b.intro.tip, Some(Tip::Preview));
    b.act(A::Pick(film::CLASSICS));
    b.act(A::Maker);
    assert_eq!(b.intro.tip, Some(Tip::Remix));
}

#[test]
fn intact_album_or_unreadable_preferences_must_never_be_treated_as_a_new_install() {
    let dir = temp();
    let mut a = start(&dir);
    a.act(A::Shutter);
    a.finish();
    drop(a);
    let path = dir.path("settings.json");
    fs::remove_file(&path).unwrap();
    let mut restored = App::open(dir.0.clone());
    assert_eq!(restored.page(), Page::Camera);
    assert!(restored.settings.tips.welcomed);
    restored.act(A::Settings);
    restored.act(A::Quality);
    restored.suspend();
    assert!(dir.settings().unwrap().tips.welcomed);
    fs::write(&path, b"invalid catalog").unwrap();
    let mut blocked = App::open(dir.0.clone());
    assert!(blocked.settings_blocked);
    assert_eq!(blocked.page(), Page::Camera);
    replay(&mut blocked);
    blocked.act(A::Begin);
    assert_eq!(fs::read(&path).unwrap(), b"invalid catalog");
    assert_eq!(blocked.album.len(), 1);
}

#[test]
fn replaying_with_an_existing_specialty_preserves_the_effect_and_selects_a_valid_neighbor() {
    let dir = temp();
    let mut a = start(&dir);
    a.act(A::Films);
    a.act(A::Pick(film::CLASSICS + 1));
    a.act(A::Load);
    let film = a.working.clone();
    replay(&mut a);
    assert_eq!(a.intro_count(), film::CLASSICS + 1);
    assert_eq!(a.recipe(a.intro_film(0)), Some(&film));
    assert_eq!(a.intro_film(1), 0);
    let mut ui = Ui::new();
    ui.render(&a);
    a.act(A::Begin);
    assert_eq!(a.working, film);
    assert_eq!(dir.settings().unwrap().active, film::CLASSICS + 1);
}

#[test]
fn camera_access_is_optional_for_picking_a_film_and_retrying() {
    let dir = temp();
    let mut a = App::open(dir.0.clone());
    a.reduced = true;
    a.act(A::Begin);
    a.camera = ultraviolet::app::CameraState::Denied;
    let mut ui = Ui::new();
    ui.render(&a);
    assert_eq!(ui.d.at(360, 820), Some(A::Retry));
    assert_ne!(ui.d.at(423, 1115), Some(A::Films));
    tap(&mut a, &mut ui, 602, 1290, A::Films);
    tap(&mut a, &mut ui, 339, 1050, A::Pick(1));
    tap(&mut a, &mut ui, 514, 1464, A::Load);
    assert_eq!(a.page(), Page::Camera);
    assert_eq!(a.settings.active, 1);
    a.act(A::Retry);
    assert!(a.retry);
    frame(&mut a);
    assert_eq!(a.working, a.stocks[1]);
    assert_eq!(a.intro.tip, None);
}
