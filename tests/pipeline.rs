use std::{fs, sync::Arc};
use ultraviolet::{
    film::{self, Film, Mode},
    image::{Aspect, Crop, Photo},
    sensor::Sensor,
    store::{self, Exposure, Frame},
};
mod common;
use common::{chart, temp};
fn exposure(mode: Mode) -> Exposure {
    Exposure {
        frame: Frame::Rgb(Arc::new(chart())),
        film: film::stocks()[0].clone(),
        mode,
        quality: 94,
        crop: Crop::default(),
        seed: 13,
        source: None,
        time: 12,
    }
}
#[test]
fn paired_and_clean_are_identical() {
    let s = temp();
    let pair = s.develop(exposure(Mode::Both), vec![]).unwrap().shot;
    let clean = s
        .develop(exposure(Mode::Clean), s.album().unwrap())
        .unwrap()
        .shot;
    let film = s
        .develop(exposure(Mode::Film), s.album().unwrap())
        .unwrap()
        .shot;
    let get = |shot: &store::Shot, alt| fs::read(s.path(&shot.file(alt))).unwrap();
    assert_eq!(get(&clean, false), chart().jpeg(94).unwrap());
    assert_eq!(get(&pair, true), get(&clean, false));
    assert_eq!(get(&pair, false), get(&film, false));
    assert_ne!(get(&pair, false), get(&pair, true));
    assert_eq!(s.album().unwrap(), [film, clean, pair]);
}
#[test]
fn interrupted_pair_is_never_half_visible() {
    let s = temp();
    let shot = s.develop(exposure(Mode::Both), vec![]).unwrap().shot;
    let crash = || {
        s.index(&[]).unwrap();
        fs::write(s.path("pending.json"), serde_json::to_vec(&shot).unwrap()).unwrap()
    };
    crash();
    assert_eq!(s.album().unwrap(), std::slice::from_ref(&shot));
    crash();
    fs::remove_file(s.path(&shot.file(false))).unwrap();
    assert!(s.album().unwrap().is_empty());
    assert!(!s.path(&shot.file(true)).exists());
    assert!(!s.path("pending.json").exists())
}
#[test]
fn failed_second_output_rolls_back_without_harming_an_earlier_shot() {
    let s = temp();
    let original = s.develop(exposure(Mode::Film), vec![]).unwrap().shot;
    let path = s.path(&store::file(original.id + 1, "jpg.new"));
    fs::create_dir(&path).unwrap();
    assert!(s.develop(exposure(Mode::Both), s.album().unwrap()).is_err());
    fs::remove_dir(path).unwrap();
    assert_eq!(s.album().unwrap(), [original]);
    assert!(!s.path(&store::file(13, "clean.jpg")).exists());
}
#[test]
fn no_overwrites_and_trash_requires_two_steps() {
    let s = temp();
    let a = s.develop(exposure(Mode::Both), vec![]).unwrap().shot;
    let b = s.develop(exposure(Mode::Clean), vec![]).unwrap().shot;
    assert!(b.id > a.id);
    let mut list = vec![b.clone(), a.clone()];
    assert!(s.purge(&mut list, a.id).is_err());
    list[1].trash = true;
    s.purge(&mut list, a.id).unwrap();
    assert_eq!(s.album().unwrap(), [b]);
    for clean in [true, false] {
        assert!(!s.path(&a.file(clean)).exists())
    }
}
#[test]
fn thumbnail_can_be_reconstructed() {
    let s = temp();
    let shot = s.develop(exposure(Mode::Clean), vec![]).unwrap().shot;
    let path = s.path(&store::file(shot.id, "th.jpg"));
    fs::write(&path, b"invalid thumbnail").unwrap();
    let t = s.thumb(&shot).unwrap();
    assert_eq!(t.w, t.h);
    assert!(Photo::decode(&fs::read(path).unwrap(), 0).is_ok());
}
#[test]
fn bogus_jpeg_and_broken_index_return_errors() {
    assert!(Photo::decode(b"\xff\xd8\x00", 0).is_err());
    let s = temp();
    fs::write(s.path("album.json"), b"[{").unwrap();
    assert!(s.album().is_err());
}
#[test]
fn geometry_is_exact_and_never_leaks_viewfinder() {
    let a = chart();
    let mut c = Crop::default();
    c.turn();
    let b = a.compose(c, usize::MAX);
    assert_eq!((b.w, b.h), (160, 120));
    assert_eq!(b.pixel(159, 0), a.pixel(0, 0));
    for _ in 0..3 {
        c.turn()
    }
    assert_eq!(a, a.compose(c, usize::MAX));
    c.mirror = true;
    assert_eq!(a.pixel(0, 0), a.compose(c, 200).pixel(119, 0));
    for ratio in Aspect::ALL {
        c.aspect = ratio;
        for zoom in [100, 101, 222, 400, 600] {
            c.zoom = zoom;
            for center in [[0, 0], [500, 500], [1000, 1000]] {
                c.center = center;
                for _ in 0..4 {
                    c.turn();
                    let pic = a.compose(c, 700);
                    assert!(!pic.rgb.is_empty());
                    assert!(pic.w.max(pic.h) <= 160);
                }
            }
        }
    }
}
#[test]
fn randomizer_is_bounded_stable_and_respects_locked_controls() {
    let base = film::stocks()[3].clone();
    for seed in 0..6000 {
        let mut a = base.clone();
        let mut b = base.clone();
        let mask = (seed % 2048) as u16;
        a.vary(seed, mask);
        b.vary(seed, mask);
        assert_eq!(a, b);
        assert!(a.validate());
        for i in 0..film::N {
            if mask & (1 << i) != 0 {
                assert_eq!(a.knobs[i], base.knobs[i])
            }
        }
    }
}
#[test]
fn neutral_and_zero_strength_bypass_grain_and_effects() {
    let raw = chart();
    let mut p = raw.clone();
    Film::clean().sample(42, &mut p);
    assert_eq!(raw, p);
    for mut film in film::stocks() {
        assert!(film.validate());
        film.knobs[0] = 0;
        film.sample(42, &mut p);
        assert_eq!(raw, p);
    }
}
#[test]
fn repeatable_grade_grain_and_mono() {
    let mut a = chart();
    let mut b = a.clone();
    let mut c = a.clone();
    let f = &film::stocks()[4];
    f.sample(1, &mut a);
    f.sample(1, &mut b);
    f.sample(2, &mut c);
    assert_eq!(a, b);
    assert_ne!(a, c);
    for p in a.rgb.as_chunks::<3>().0 {
        assert!(p[0] == p[1] && p[1] == p[2]);
    }
}
fn raw(fmt: u32, order: u32) -> Sensor {
    let (width, height) = (16, 12);
    let stride = if fmt == 2 { 24 } else { 20 };
    let mut data = vec![0u8; stride * height];
    for y in 0..height {
        for x in 0..width {
            let i = (((y & 1) * 2 + (x & 1)) as u32 ^ order) as usize;
            let byte = [160, 88, 88, 32][i];
            let offset = if fmt == 1 { x } else { x / 4 * 5 + x % 4 };
            data[y * stride + offset] = byte;
        }
    }
    Sensor {
        width,
        height,
        stride,
        data,
        id: 0x5153,
        format: fmt | (order << 8),
    }
}
#[test]
fn mosaic_orders_and_sample_formats_produce_identical_upright_rgb() {
    let reference = raw(1, 0).render(false).unwrap();
    assert_eq!((reference.w, reference.h), (12, 16));
    let px = &reference.rgb[..3];
    assert!(px[0] > px[1] && px[1] > px[2]);
    for order in 0..4 {
        for format in [1, 2] {
            let sensor = raw(format, order);
            assert_eq!(sensor.render(false).unwrap(), reference);
            assert!(sensor
                .render(true)
                .unwrap()
                .rgb
                .as_chunks::<3>()
                .0
                .iter()
                .all(|p| p == px));
        }
    }
}
#[test]
fn camera_validation_precedes_all_pixel_reads() {
    let mut s = raw(1, 0);
    s.data.truncate(1);
    assert!(s.render(true).is_err());
    s = raw(2, 0);
    s.stride = 16;
    assert!(s.render(false).is_err());
    s = raw(2, 0);
    s.format = 2 | (4 << 8);
    assert!(s.validate().is_err());
    s = raw(0, 1);
    assert!(s.validate().is_err());
    s = raw(1, 0);
    s.width = usize::MAX;
    assert!(s.validate().is_err())
}

#[test]
fn vcf1_transport_drops_torn_and_inactive_packets() {
    let sensor = raw(2, 1);
    let mut packet = Vec::from(*b"VCF1");
    for value in [
        1,
        sensor.width as u32,
        sensor.height as u32,
        sensor.stride as u32,
        sensor.format,
        sensor.id,
        2,
    ] {
        packet.extend(value.to_le_bytes())
    }
    assert!(Sensor::packet(&packet).is_err());
    packet.extend_from_slice(&sensor.data);
    assert_eq!(
        Sensor::packet(&packet)
            .unwrap()
            .unwrap()
            .render(false)
            .unwrap(),
        sensor.render(false).unwrap()
    );
    packet[31] = 128;
    assert!(Sensor::packet(&packet).unwrap().is_none());
    packet[31] = 0;
    packet[28] = 1;
    assert!(Sensor::packet(&packet).unwrap().is_none());
    packet[28] = 3;
    assert!(Sensor::packet(&packet).is_err());
    packet[0] = 0;
    assert!(Sensor::packet(&packet).is_err());
}
#[test]
fn qemu_gray_stays_neutral_for_clean() {
    let mut frame = raw(1, 3);
    frame.data.fill(130);
    for pixel in frame.render(false).unwrap().rgb.as_chunks::<3>().0 {
        assert_eq!(pixel[0], pixel[1]);
        assert_eq!(pixel[1], pixel[2]);
    }
}
