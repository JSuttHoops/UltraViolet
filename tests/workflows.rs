use std::{fs, sync::Arc};
use ultraviolet::{
    app::{Action as A, App, CameraState, Dialog, Page, Section},
    body::Body,
    film::{self, Film, Mode},
    image::Photo,
    store::{Finish, Frame, Store},
    studio::Panel,
    touch::Touch,
    ui::Ui,
    wrap::{Art, Design, Hsv, Layer, Print, SWATCHES},
    zoom::Zoom,
};
mod common;
use common::{chart, temp};

fn ready(store: &Store) -> App {
    let mut a = App::open(store.clone());
    a.reduced = true;
    a.act(A::Begin);
    feed(&mut a);
    a
}
fn feed(a: &mut App) {
    let p = Arc::new(chart());
    a.feed(Frame::Rgb(p.clone()), p)
}
fn name(a: &mut App, s: &str) {
    a.act(A::NameRoll);
    assert!(a.keyboard());
    a.act(A::Clear);
    for ch in s.chars() {
        a.type_char(ch);
    }
    a.act(A::Confirm);
    assert!(!a.keyboard());
}
fn shoot(a: &mut App) {
    assert!(!a.busy());
    a.act(A::Shutter);
    assert!(a.busy());
    a.finish();
}
#[test]
fn color_picker_round_trips_and_remembers_hue_in_black() {
    for seed in 0..12000 {
        let c = film::hash(seed) | 0xff000000;
        assert_eq!(Hsv::from_rgb(c).rgb(), c);
    }
    let mut d = Design::new(Film::clean());
    d.paint(0xff7633c3);
    d.adjust(2, 0.);
    assert_eq!(d.film.paper, 0xff000000);
    assert_eq!(d.film.art.color(d.film.paper), 0xfffffbef);
    d.adjust(2, 195. / 255.);
    assert_eq!(d.film.paper, 0xff7633c3);
    d.layer = Layer::Ink;
    d.paint(SWATCHES[0]);
    d.layer = Layer::Paper;
    d.paint(SWATCHES[4]);
    assert_eq!(d.film.art.ink, Some(SWATCHES[0]));
    d.auto();
    assert_eq!(d.film.art.ink, None);
    assert_eq!(d.sliders[1].rgb(), Art::text(SWATCHES[4]));
}
#[test]
fn artwork_survives_remix_undo_and_restart_and_never_colors_the_photo() {
    let dir = temp();
    let mut a = ready(&dir);
    a.act(A::Films);
    a.act(A::NewFilm);
    a.act(A::DesignRoll);
    a.act(A::UseColor(SWATCHES[7]));
    a.act(A::Motif(Print::Check));
    a.act(A::ColorLayer(Layer::Ink));
    a.act(A::UseColor(SWATCHES[3]));
    name(&mut a, "After Hours");
    let before = a.design().unwrap().film.clone();
    a.act(A::Back);
    a.act(A::Remix);
    a.act(A::Undo);
    a.act(A::Redo);
    a.act(A::DesignRoll);
    let f = a.design().unwrap().film.clone();
    assert_eq!(f.art, before.art);
    assert_eq!(f.paper, before.paper);
    assert_eq!(f.name, before.name);
    let mut alt = f.clone();
    alt.art = Art::default();
    alt.paper = SWATCHES[5];
    let mut p = chart();
    let mut q = p.clone();
    f.sample(72, &mut p);
    alt.sample(72, &mut q);
    assert_eq!(p, q);
    a.act(A::SaveFilm);
    assert_eq!(a.page(), Page::Camera);
    assert_eq!(a.working, f);
    drop(a);
    let mut a = ready(&dir);
    assert_eq!(a.working, f);
    assert_eq!(a.settings.custom, std::slice::from_ref(&f));
    a.act(A::SetMode(Mode::Both));
    shoot(&mut a);
    a.act(A::Films);
    a.act(A::Maker);
    a.act(A::DesignRoll);
    a.act(A::ShuffleArt);
    let rewrite = a.design().unwrap().film.clone();
    assert_ne!((rewrite.paper, rewrite.art), (f.paper, f.art));
    assert_eq!(rewrite.knobs, f.knobs);
    a.act(A::SaveFilm);
    assert_eq!(a.dialog, Some(Dialog::Replace));
    a.act(A::Confirm);
    assert_eq!(
        dir.settings().unwrap().custom,
        std::slice::from_ref(&rewrite)
    );
    assert_eq!(dir.album().unwrap()[0].film, f);
    a.act(A::Films);
    a.act(A::Maker);
    a.act(A::DesignRoll);
    a.act(A::Motif(Print::Ray));
    a.act(A::SaveFilm);
    a.act(A::SaveNew);
    for c in "Midday".chars() {
        a.type_char(c)
    }
    a.act(A::Confirm);
    assert_eq!(a.working.code, "U02");
    assert_eq!(a.working.name, "Midday");
    assert_eq!(a.settings.custom[0], rewrite);
    a.act(A::Films);
    a.act(A::Forget);
    a.act(A::Confirm);
    assert_eq!(dir.settings().unwrap().custom, [rewrite]);
    assert_eq!(dir.album().unwrap()[0].film.name, "After Hours");
}
#[test]
fn older_rolls_and_photos_keep_their_original_color() {
    let dir = temp();
    let mut f = film::stocks().remove(1);
    f.name = "My roll".into();
    f.code = "U01".into();
    let mut old = serde_json::to_value(&f).unwrap();
    old.as_object_mut().unwrap().remove("art");
    fs::write(
        dir.path("settings.json"),
        serde_json::to_vec(&serde_json::json!({
            "custom":[old],"roll_number":2,"active":8
        }))
        .unwrap(),
    )
    .unwrap();
    let mut a = ready(&dir);
    assert!(!a.settings_blocked);
    assert_eq!(a.working.paper, f.paper);
    assert_eq!(a.working.art, Art::default());
    shoot(&mut a);
    let mut album = serde_json::to_value(&a.album).unwrap();
    album[0]["film"].as_object_mut().unwrap().remove("art");
    fs::write(dir.path("album.json"), serde_json::to_vec(&album).unwrap()).unwrap();
    assert_eq!(dir.album().unwrap(), a.album);
}
#[test]
fn duplicate_names_never_overwrite_the_shelf() {
    let dir = temp();
    let mut a = ready(&dir);
    a.act(A::Films);
    a.act(A::Maker);
    a.act(A::DesignRoll);
    for s in [" clean ", "Unprocessed", "SOLSTICE 200"] {
        name(&mut a, s);
        a.act(A::SaveFilm);
        assert_eq!(a.page(), Page::Canister);
        assert!(a.settings.custom.is_empty());
    }
    name(&mut a, "Ocean");
    a.act(A::SaveFilm);
    assert_eq!(a.settings.custom.len(), 1);
}
#[test]
fn every_print_has_a_distinct_camera_shell_and_distinct_pixels() {
    use ultraviolet::draw::Draw;
    let mut d = Draw::new();
    let mut bodies = vec![];
    let mut samples = vec![];
    let mut f = film::stocks().remove(0);
    for kind in Print::ALL {
        f.art.print = kind;
        let b = Body::new(Finish::Graphite, false, &f);
        assert!(!bodies.contains(&b));
        bodies.push(b);
        ultraviolet::body::cartridge(&mut d, 120, 200, 111, &f);
        let sample: Vec<_> = (126..161)
            .flat_map(|i| d.px[i * 720 + 92..i * 720 + 125].iter().copied())
            .collect();
        assert!(!samples.contains(&sample), "duplicated {kind:?}");
        samples.push(sample)
    }
}
#[test]
fn touch_targets_produce_the_design_shown() {
    let dir = temp();
    let mut app = ready(&dir);
    let mut ui = Ui::new();
    let mut t = Touch::default();
    let tap = |app: &mut App, ui: &mut Ui, t: &mut Touch, x, y, action| {
        ui.render(app);
        assert_eq!(ui.d.at(x, y), Some(action));
        t.event(app, &ui.d, 1, x, y, 1000);
        t.event(app, &ui.d, 3, x, y, 81000);
    };
    for (x, y, target) in [
        (606, 1300, A::Films),
        (610, 143, A::NewFilm),
        (624, 143, A::DesignRoll),
        (319, 837, A::UseColor(SWATCHES[3])),
        (484, 1312, A::Motif(Print::Bloom)),
        (284, 735, A::ColorLayer(Layer::Ink)),
    ] {
        tap(&mut app, &mut ui, &mut t, x, y, target);
    }
    ui.render(&app);
    for (k, x) in [(1, 440), (2, 318), (3, 209)] {
        t.event(&mut app, &ui.d, k, x, 921, 500)
    }
    let f = app.design().unwrap().film.clone();
    assert_eq!(f.art.print, Print::Bloom);
    assert_eq!(f.paper, SWATCHES[3]);
    assert!(f.art.ink.is_some());
    tap(&mut app, &mut ui, &mut t, 360, 1462, A::SaveFilm);
    assert_eq!(dir.settings().unwrap().custom, [f]);
}

#[test]
fn pinch_is_anchored_clamped_and_shared_by_capture_and_editor() {
    let dir = temp();
    let mut a = ready(&dir);
    let frame = Arc::new(Photo::new(480, 640));
    a.feed(Frame::Rgb(frame.clone()), frame);
    assert!(Zoom::start(&mut a, 360., 1280., 125.).is_none());
    let mut z = Zoom::start(&mut a, 214., 607., 180.).unwrap();
    z.update(&mut a, 214., 607., 360.);
    assert_eq!(a.lens.zoom, 200);
    let (x, y, w, h) = a.camera_crop().rect(480, 640);
    assert_eq!((w, h), (240, 320));
    assert!(x.abs_diff(60) <= 1);
    assert_eq!(y, 160);
    a.act(A::SetMode(Mode::Both));
    shoot(&mut a);
    let shot = a.album.first().unwrap();
    for alt in [false, true] {
        let image = dir.photo(shot, alt).unwrap();
        assert_eq!((image.w, image.h), (240, 320));
    }
    z.update(&mut a, 214., 607., 1080.);
    assert_eq!(a.lens.zoom, 400);
    z.update(&mut a, 214., 607., 810.);
    assert_eq!(a.lens.zoom, 300);
    z.update(&mut a, 214., 607., 48.);
    assert_eq!(a.lens.zoom, 100);
    a.act(A::Library);
    a.act(A::Open(a.album[0].id));
    a.finish();
    let mut view = Zoom::start(&mut a, 360., 700., 120.).unwrap();
    view.update(&mut a, 360., 700., 960.);
    assert_eq!(a.view.as_ref().unwrap().crop.zoom, 600);
    a.act(A::Edit);
    a.finish();
    assert!(Zoom::start(&mut a, 360., 500., 120.).is_none());
    a.act(A::Select(Panel::Frame));
    a.act(A::Rotate);
    let mut edit = Zoom::start(&mut a, 360., 500., 120.).unwrap();
    edit.update(&mut a, 360., 500., 240.);
    assert_eq!(a.studio.as_ref().unwrap().recipe.crop.zoom, 200);
    a.act(A::Undo);
    assert_eq!(a.studio.as_ref().unwrap().recipe.crop.zoom, 100);
    a.act(A::Redo);
    a.act(A::SavePhoto);
    a.finish();
    assert_eq!(a.page(), Page::Viewer);
    assert_eq!(a.album.len(), 2);
    let copy = &a.album[0];
    assert_eq!((copy.width, copy.height), (160, 120));
    assert_eq!(copy.source, Some(a.album[1].id));
    assert_eq!(a.view.as_ref().unwrap().id, copy.id);
    a.act(A::Back);
    assert_eq!(a.page(), Page::Library);
}
#[test]
fn pair_comparison_toggling_favorites_recovery_and_deletion() {
    let dir = temp();
    let mut a = ready(&dir);
    a.act(A::SetMode(Mode::Both));
    shoot(&mut a);
    let id = a.album[0].id;
    a.act(A::Library);
    a.act(A::Open(id));
    a.finish();
    let film = a.view.as_ref().unwrap().shown.clone();
    a.act(A::Pair(true));
    a.finish();
    let clean = a.view.as_ref().unwrap().shown.clone();
    assert_ne!(film, clean);
    a.act(A::Pair(false));
    assert_eq!(a.view.as_ref().unwrap().shown, film);
    a.act(A::Favorite);
    a.act(A::Back);
    a.act(A::Section(Section::Stars));
    assert_eq!(a.visible().next().unwrap().id, id);
    a.act(A::Open(id));
    a.finish();
    a.act(A::Trash);
    a.act(A::Dismiss);
    assert_eq!(a.page(), Page::Viewer);
    assert!(!a.album[0].trash);
    a.act(A::Trash);
    a.act(A::Confirm);
    assert_eq!(a.count(), 0);
    a.act(A::Section(Section::Trash));
    a.act(A::Open(id));
    a.finish();
    a.act(A::Restore);
    assert_eq!(a.page(), Page::Library);
    assert_eq!(a.count(), 0);
    a.act(A::Section(Section::Pairs));
    assert_eq!(a.count(), 1);
    a.act(A::Open(id));
    a.finish();
    a.act(A::Trash);
    a.act(A::Confirm);
    a.act(A::Section(Section::Trash));
    a.act(A::Open(id));
    a.finish();
    a.act(A::Erase);
    a.act(A::Confirm);
    assert!(dir.album().unwrap().is_empty());
    assert!(a.album.is_empty());
    assert!(a.thumb(id).is_none());
}
#[test]
fn timer_cancels_on_background_and_a_swipe_never_triggers_a_shutter() {
    let dir = temp();
    let mut a = ready(&dir);
    let mut ui = Ui::new();
    ui.render(&a);
    let mut t = Touch::default();
    for (kind, x, y) in [(1, 360, 1290), (2, 288, 1293), (3, 360, 1290)] {
        t.event(&mut a, &ui.d, kind, x, y, 900)
    }
    assert!(a.album.is_empty());
    assert!(!a.busy());
    a.act(A::Timer);
    a.act(A::Shutter);
    assert!(a.due.is_some());
    a.suspend();
    a.tick(4010);
    assert!(a.frame.is_none());
    assert!(a.preview.is_none());
    assert_eq!(a.camera, CameraState::Starting);
    assert!(!a.busy());
    feed(&mut a);
    a.act(A::Shutter);
    a.tick(7020);
    a.finish();
    assert_eq!(a.album.len(), 1);
}
#[test]
fn damaged_settings_and_album_are_preserved() {
    let dir = temp();
    for key in ["settings.json", "album.json"] {
        fs::write(dir.path(key), b"{").unwrap();
    }
    let mut a = ready(&dir);
    assert!(a.read_only && a.settings_blocked);
    a.act(A::SetMode(Mode::Both));
    a.act(A::Shutter);
    a.flush();
    assert!(!a.busy());
    a.act(A::Films);
    a.act(A::NewFilm);
    a.act(A::DesignRoll);
    a.act(A::SaveFilm);
    assert!(a.settings.custom.is_empty());
    for key in ["settings.json", "album.json"] {
        assert_eq!(fs::read(dir.path(key)).unwrap(), b"{");
    }
}

#[test]
fn tactile_controls_share_geometry_and_preserve_the_grab_offset() {
    use ultraviolet::control::Control;
    let dir = temp();
    let mut a = ready(&dir);
    a.act(A::Films);
    a.act(A::Maker);
    for i in 0..film::N {
        a.act(A::Focus(i));
        let (lo, hi) = film::range(i);
        let get = |app: &App| app.studio.as_ref().unwrap().recipe.film.knobs[i];
        let c = Control::read(&a, A::Adjust).unwrap();
        let old = get(&a);
        let start = if c.value > 0.5 {
            c.knob() - 22
        } else {
            c.knob() + 22
        };
        c.drag(&mut a, A::Adjust, start, start);
        assert_eq!(get(&a), old);
        c.drag(&mut a, A::Adjust, start, -10);
        assert_eq!(get(&a), lo);
        c.drag(&mut a, A::Adjust, start, 722);
        assert_eq!(get(&a), hi);
    }
    a.act(A::Focus(2));
    let mut ui = Ui::new();
    ui.render(&a);
    let mut t = Touch::default();
    for (kind, x) in [(1, 645), (2, 581), (2, 502), (2, 399), (3, 343)] {
        t.event(&mut a, &ui.d, kind, x, 1400, 0)
    }
    assert_eq!(a.studio.as_ref().unwrap().recipe.film.knobs[2], 0);
    a.act(A::Undo);
    assert_eq!(a.studio.as_ref().unwrap().recipe.film.knobs[2], 100);
}
#[test]
fn fast_finder_repaint_is_pixel_identical_to_a_full_draw() {
    let dir = temp();
    let mut a = ready(&dir);
    let mut fast = Ui::new();
    let mut full = Ui::new();
    for aspect in ultraviolet::image::Aspect::ALL {
        a.settings.aspect = aspect;
        for mode in [Mode::Film, Mode::Clean] {
            a.settings.mode = mode;
            a.settings.grid = true;
            a.quick = mode == Mode::Film;
            fast.render(&a);
            let first = fast.d.hits.clone();
            let mut p = chart();
            p.rgb.reverse();
            let p = Arc::new(p);
            a.feed(Frame::Rgb(p.clone()), p);
            assert!(fast.refresh_finder(&a).is_some());
            assert_eq!(fast.d.hits, first);
            full.render(&a);
            let different = fast.d.px.iter().zip(&full.d.px).position(|(l, r)| l != r);
            assert_eq!(
                different, None,
                "first different pixel {different:?} {aspect:?} {mode:?}"
            );
            feed(&mut a)
        }
    }
}

#[test]
fn replacing_a_reference_never_overwrites_the_photo_or_changes_the_camera_crop() {
    let dir = temp();
    let mut a = ready(&dir);
    a.act(A::SetMode(Mode::Both));
    shoot(&mut a);
    let shot = a.album[0].clone();
    let original = dir.photo(&shot, true).unwrap();
    a.lens.zoom = 200;
    a.act(A::Films);
    a.act(A::Reference);
    assert!(a.choosing_reference());
    a.act(A::Open(shot.id));
    a.finish();
    assert_eq!(a.page(), Page::Films);
    a.act(A::NewFilm);
    assert_eq!(*a.studio.as_ref().unwrap().src, original);
    a.act(A::Reference);
    a.act(A::Open(shot.id));
    a.finish();
    assert_eq!(a.page(), Page::Studio);
    a.act(A::DesignRoll);
    a.act(A::SaveFilm);
    assert!(a.reference.is_none());
    assert_eq!(a.lens.zoom, 200);
    assert_eq!(dir.album().unwrap(), std::slice::from_ref(&shot));
    assert_eq!(dir.photo(&shot, true).unwrap(), original);
}
#[test]
fn swapping_the_roll_only_refreshes_the_recessed_window() {
    use ultraviolet::{body::Shell, draw::Draw};
    let mut cache = None;
    let mut d = Draw::new();
    let mut expected = Draw::new();
    for finish in [Finish::Graphite, Finish::Pearl] {
        for i in [0, 5, 9, 12, 0] {
            let body = Body::new(finish, true, &film::stocks()[i]);
            body.bake(&mut expected);
            d.px.fill(0xffd8046f);
            Shell::paint(&mut cache, body, &mut d);
            let mismatch = d.px.iter().zip(&expected.px).position(|(x, y)| x != y);
            assert_eq!(mismatch, None);
        }
    }
}

#[test]
fn photo_reader_ignores_stale_results_and_hold_releases() {
    let dir = temp();
    let mut a = ready(&dir);
    a.act(A::SetMode(Mode::Both));
    shoot(&mut a);
    shoot(&mut a);
    let (first, second) = (a.album[0].id, a.album[1].id);
    a.act(A::Library);
    a.act(A::Open(first));
    assert!(a.loading());
    assert_eq!(a.page(), Page::Library);
    a.act(A::Back);
    assert!(!a.loading());
    a.act(A::Open(second));
    a.finish();
    assert_eq!(a.current().unwrap().id, second);
    a.pair(true);
    assert!(a.loading());
    a.pair(false);
    a.finish();
    assert!(!a.view.as_ref().unwrap().clean);
    a.act(A::Edit);
    a.finish();
    assert_eq!(a.page(), Page::Studio);
    assert_eq!(
        *a.studio.as_ref().unwrap().src,
        dir.photo(&a.album[1], true).unwrap()
    );
}

#[test]
fn loading_cancels_on_suspend_and_reports_unreadable_photos() {
    let dir = temp();
    let mut a = ready(&dir);
    shoot(&mut a);
    let s = a.album[0].clone();
    a.act(A::Films);
    a.act(A::Reference);
    a.act(A::Open(s.id));
    a.suspend();
    a.finish();
    assert!(a.choosing_reference());
    assert!(!a.loading());
    assert!(a.reference.is_none());
    fs::write(dir.path(&s.file(false)), b"short JPEG").unwrap();
    a.act(A::Open(s.id));
    a.finish();
    assert!(!a.loading());
    assert!(a.choosing_reference());
    assert!(a.toast.as_ref().unwrap().0.contains("unavailable"));
    assert_eq!(dir.album().unwrap(), [s]);
}

#[test]
fn smallest_exposure_step_has_a_consistent_sign() {
    assert_eq!(film::value(1, -1), "-0.02 EV");
    assert_eq!(film::value(1, 0), "0.00 EV");
    assert_eq!(film::value(1, 1), "+0.02 EV");
}
