use std::sync::Arc;
use ultraviolet::{
    app::{Action as A, App, Page},
    effects::{Effect, Look},
    film::{self, Mode, CLASSICS, N},
    image::Photo,
    store::{Exposure, Frame},
    studio::Panel,
    ui::Ui,
    wrap::Print,
};
mod common;
use common::{chart, temp};

#[test]
fn every_look_is_repeatable_and_mix_zero_is_an_exact_bypass() {
    let src = chart();
    let mut seen = vec![];
    for mut film in film::stocks().into_iter().skip(CLASSICS) {
        let mut first = src.clone();
        let mut second = src.clone();
        film.sample(9, &mut first);
        film.sample(9, &mut second);
        assert_eq!(first, second);
        assert_ne!(first, src, "{}", film.name);
        assert!(!seen.contains(&first));
        seen.push(first);
        film.knobs[0] = 0;
        let mut p = src.clone();
        film.sample(1, &mut p);
        assert_eq!(p, src);
        film.knobs[0] = 100;
        film.effect.params[0] = 0;
        film.sample(1, &mut p);
        assert_eq!(p, src);
    }
    assert_eq!(seen.len(), 7)
}
#[test]
fn locks_ranges_and_tiny_frames() {
    for look in Look::ALL.into_iter().skip(1) {
        let base = Effect::new(look);
        for k in 0..512 {
            let mut e = base;
            let mask = ((k & 15) << N) as u16;
            e.vary(k, mask);
            assert!(e.valid());
            for i in 0..4 {
                if mask & (1 << (N + i)) != 0 {
                    assert_eq!(base.params[i], e.params[i])
                }
                assert!(!e.value(i).is_empty());
            }
        }
        for t in 0..16 {
            let mut e = base;
            for (i, p) in look.controls().iter().enumerate() {
                e.params[i] = if (t >> i) & 1 == 1 { p.low } else { p.high }
            }
            assert!(e.valid());
            for (w, h) in [(1, 1), (1, 20), (16, 3), (19, 22), (250, 1)] {
                let mut im = Photo::new(w, h);
                for (n, v) in im.rgb.iter_mut().enumerate() {
                    *v = n as u8
                }
                e.apply(&mut im, 100);
                assert_eq!(im.rgb.len(), w * h * 3);
            }
        }
        let mut invalid = base;
        invalid.params[1] = 999;
        assert!(!invalid.valid());
        let mut p = chart();
        invalid.apply(&mut p, 100);
        assert_eq!(p, chart());
    }
}
#[test]
fn neutral_mono_and_heat_have_predictable_outputs() {
    let mut p = chart();
    Effect::new(Look::Mono).apply(&mut p, 100);
    assert!(p
        .rgb
        .as_chunks::<3>()
        .0
        .iter()
        .all(|rgb| rgb[0] == rgb[1] && rgb[1] == rgb[2]));
    let mut ramp = Photo::new(256, 1);
    for (i, p) in ramp.rgb.as_chunks_mut::<3>().0.iter_mut().enumerate() {
        p.fill(i as u8)
    }
    Effect::new(Look::Heat).apply(&mut ramp, 100);
    assert_eq!(ramp.pixel(0, 0), 0xff09032d);
    assert_eq!(ramp.pixel(255, 0), 0xffffffdc);
}
#[test]
fn previewing_a_look_is_reversible_and_custom_print_survives_a_mix() {
    let dir = temp();
    let mut a = App::open(dir.0.clone());
    a.act(A::Begin);
    let im = Arc::new(chart());
    a.feed(Frame::Rgb(im.clone()), im);
    a.act(A::Films);
    a.act(A::NewFilm);
    let old = a.studio.as_ref().unwrap().recipe.clone();
    a.act(A::Select(Panel::Looks));
    a.act(A::Audition(Look::Heat));
    assert_eq!(a.page(), Page::Looks);
    a.act(A::Back);
    assert_eq!(a.studio.as_ref().unwrap().recipe, old);
    a.act(A::ShowLooks);
    a.act(A::Audition(Look::Prism));
    a.act(A::ApplyLook);
    a.act(A::Undo);
    assert_eq!(a.studio.as_ref().unwrap().recipe, old);
    a.act(A::Redo);
    a.act(A::Select(Panel::Looks));
    a.act(A::Focus(N + 2));
    a.studio.as_mut().unwrap().set(131);
    a.act(A::Lock);
    a.act(A::DesignRoll);
    a.act(A::Motif(Print::Check));
    a.act(A::Back);
    a.act(A::Remix);
    a.act(A::DesignRoll);
    let draft = &a.design().unwrap().film;
    assert_eq!(draft.art.print, Print::Check);
    assert_eq!(draft.effect.params[2], 131);
    let final_effect = draft.effect;
    a.act(A::SaveFilm);
    let mut a = App::open(dir.0.clone());
    assert_eq!(a.settings.active, a.stocks.len());
    assert_eq!(a.working.effect, final_effect);
    a.act(A::Films);
    assert_eq!(a.shelf_range().len(), 1);
    a.act(A::Pick(CLASSICS));
    assert_eq!(a.shelf_range().len(), 7);
    a.act(A::Load);
    a.flush();
    assert_eq!(App::open(dir.0.clone()).working.effect.kind, Look::Heat);
}
#[test]
fn each_look_preserves_the_clean_twin_and_its_printed_recipe() {
    let dir = temp();
    let chart = Arc::new(chart());
    let jpg = chart.jpeg(94).unwrap();
    for film in film::stocks().into_iter().skip(CLASSICS) {
        let job = Exposure {
            frame: Frame::Rgb(chart.clone()),
            film: film.clone(),
            mode: Mode::Both,
            seed: 7,
            quality: 94,
            crop: Default::default(),
            source: None,
            time: 5,
        };
        let shot = dir.develop(job, dir.album().unwrap()).unwrap().shot;
        assert_eq!(std::fs::read(dir.path(&shot.file(true))).unwrap(), jpg);
        assert_ne!(std::fs::read(dir.path(&shot.file(false))).unwrap(), jpg);
        assert_eq!(dir.album().unwrap().first().unwrap().film, film)
    }
}
#[test]
fn all_effect_sliders_work_at_both_stops_in_the_actual_ui() {
    use ultraviolet::touch::Touch;
    let dir = temp();
    let mut a = App::open(dir.0.clone());
    a.act(A::Begin);
    a.reduced = true;
    let im = Arc::new(chart());
    a.feed(Frame::Rgb(im.clone()), im);
    a.act(A::Films);
    a.act(A::Pick(CLASSICS));
    a.act(A::Maker);
    let mut ui = Ui::new();
    let mut touch = Touch::default();
    for kind in Look::ALL.into_iter().skip(1) {
        a.act(A::ShowLooks);
        a.act(A::Audition(kind));
        ui.render(&a);
        assert_eq!(ui.d.at(360, 1474), Some(A::ApplyLook));
        a.act(A::ApplyLook);
        for (i, c) in kind.controls().into_iter().enumerate() {
            a.act(A::Focus(N + i));
            ui.render(&a);
            assert_eq!(ui.d.at(360, 1400), Some(A::Adjust));
            for (x, v) in [(38, c.low), (687, c.high)] {
                touch.event(&mut a, &ui.d, 1, x, 1400, 1);
                touch.event(&mut a, &ui.d, 3, x, 1400, 10001);
                assert_eq!(a.studio.as_ref().unwrap().level().2, v);
                ui.render(&a);
            }
            a.act(A::Reset);
            assert_eq!(a.studio.as_ref().unwrap().level().2, c.start);
        }
    }
}
