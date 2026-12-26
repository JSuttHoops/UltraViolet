use std::sync::Arc;
use ultraviolet::{
    app::{Action as A, App},
    film::Mode,
    sound::Cue,
    store::{Frame, Store},
};
mod common;
use common::{chart, temp};

fn camera(dir: &Store) -> App {
    let mut a = App::open(dir.clone());
    a.act(A::Begin);
    let p = Arc::new(chart());
    a.feed(Frame::Rgb(p.clone()), p);
    a.haptic = None;
    a
}

#[test]
fn short_mechanical_cues_are_stereo_quiet_and_taper_to_silence() {
    for (cue, ms, db) in [
        (Cue::Shutter, 112, -18.),
        (Cue::Canister, 56, -23.),
        (Cue::Detent, 24, -27.),
    ] {
        let pcm = cue.pcm();
        assert_eq!(pcm.len(), ms * 48 * 4);
        let mut peak = 0.;
        let mut sum = 0.;
        for frame in pcm.as_chunks::<4>().0 {
            assert_eq!(frame[..2], frame[2..]);
            let sample = i16::from_le_bytes([frame[0], frame[1]]) as f32;
            peak = f32::max(peak, sample.abs());
            sum += sample;
        }
        assert!((20. * (peak / 32767.).log10() - db).abs() < 0.1);
        assert!(sum.abs() / ((ms * 48) as f32) < 1.);
        assert_eq!(pcm[..4], [0; 4]);
        assert_eq!(pcm[pcm.len() - 4..], [0; 4]);
    }
}

#[test]
fn one_shutter_per_exposure_even_for_both_and_none_for_an_edit_or_rejected_shot() {
    let dir = temp();
    let mut a = App::open(dir.0.clone());
    a.act(A::Begin);
    a.haptic = None;
    a.act(A::Shutter);
    assert_eq!((a.sound, a.haptic, a.flash), (None, None, None));
    let mut a = camera(&dir);
    a.read_only = true;
    a.act(A::Shutter);
    assert_eq!((a.sound, a.haptic, a.flash), (None, None, None));
    a.read_only = false;
    for m in [Mode::Clean, Mode::Film, Mode::Both] {
        a.act(A::SetMode(m));
        a.act(A::Shutter);
        assert_eq!(a.sound.take(), Some(Cue::Shutter));
        assert_eq!(a.haptic.take(), Some("press"));
        a.act(A::Shutter);
        assert!(a.sound.is_none() && a.haptic.is_none());
        a.finish();
        assert!(a.sound.is_none());
        assert_eq!(a.album[0].mode, m);
    }
    a.act(A::Library);
    let id = a.album[0].id;
    a.act(A::Open(id));
    a.finish();
    a.act(A::Edit);
    a.finish();
    a.act(A::SavePhoto);
    a.finish();
    assert_eq!(a.album[0].source, Some(id));
    assert!(a.sound.is_none());
}

#[test]
fn timer_fires_feedback_on_exposure_and_cancel_and_suspend_stay_quiet() {
    let dir = temp();
    let mut a = camera(&dir);
    a.timer = 3;
    a.act(A::Shutter);
    a.tick(1500);
    assert_ne!(a.haptic.take(), Some("press"));
    assert_eq!(a.sound, None);
    a.act(A::Shutter);
    a.tick(3200);
    assert!(a.sound.is_none() && !a.busy());
    a.act(A::Shutter);
    a.tick(6199);
    assert_eq!(a.sound, None);
    a.tick(6200);
    assert_eq!(a.sound, Some(Cue::Shutter));
    assert_eq!(a.haptic, Some("press"));
    a.suspend();
    assert_eq!((a.sound, a.haptic), (None, None));
    a.finish();
    assert_eq!(a.album.len(), 1);
}

#[test]
fn sound_and_haptics_have_independent_saved_switches() {
    let dir = temp();
    let mut a = camera(&dir);
    a.act(A::Settings);
    a.act(A::Sounds);
    a.act(A::Back);
    a.act(A::Shutter);
    assert_eq!((a.sound, a.haptic), (None, Some("press")));
    a.finish();
    a.suspend();
    let mut a = camera(&dir);
    assert!(!a.settings.sounds && a.settings.haptics);
    a.act(A::Settings);
    a.act(A::Haptics);
    a.act(A::Sounds);
    assert_eq!(a.sound.take(), Some(Cue::Detent));
    a.act(A::Back);
    a.act(A::Shutter);
    assert_eq!((a.sound.take(), a.haptic), (Some(Cue::Shutter), None));
    a.finish();
    a.suspend();
    let s = dir.settings().unwrap();
    assert!(s.sounds && !s.haptics);
}

#[test]
fn consecutive_detents_coalesce_while_film_loading_and_capture_take_priority() {
    let dir = temp();
    let mut a = App::open(dir.0.clone());
    a.act(A::TurnRoll(1));
    assert_eq!(a.sound.take(), Some(Cue::Detent));
    a.tick(25);
    a.act(A::TurnRoll(1));
    assert_eq!(a.sound, None);
    a.tick(200);
    a.act(A::TurnRoll(-1));
    assert_eq!(a.sound.take(), Some(Cue::Detent));
    a.act(A::Begin);
    let p = Arc::new(chart());
    a.feed(Frame::Rgb(p.clone()), p);
    a.act(A::Films);
    a.act(A::Pick(2));
    a.act(A::Load);
    assert_eq!(a.sound, Some(Cue::Canister));
    a.act(A::Shutter);
    assert_eq!(a.sound, Some(Cue::Shutter));
    a.finish();
}
