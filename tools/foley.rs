//! Render short, non-musical camera sounds once on the build host.
//! Each impact excites two damped body resonances and a little filtered noise.
use std::{f32::consts::TAU, fs, path::Path};

const RATE: f32 = 48_000.;
const PER_MS: usize = 48;

fn impact(track: &mut [f32], ms: usize, level: f32, body: f32, decay_ms: f32, grit: f32) {
    let mut seed = 0x3bb9a70d_u32 ^ ms as u32 ^ (body as u32).rotate_left(11);
    let mut soft = 0.;
    let mut sheen = 0.;
    for (i, v) in track[ms * PER_MS..].iter_mut().enumerate() {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        let noise = seed as i32 as f32 / i32::MAX as f32;
        soft += 0.095 * (noise - soft);
        sheen += 0.58 * (noise - sheen);
        let t = i as f32 / RATE;
        let age = t * 1000. / decay_ms;
        let phase = TAU * body * t;
        let attack = (t * 3_600.).min(1.);
        let case = phase.sin() * 0.56 + (phase * 2.47).sin() * 0.23;
        let transient = (sheen - soft) * grit + (phase * 5.83).sin() * 0.18;
        *v += level * attack * (-age).exp() * (case + transient * (-age * 0.6).exp());
    }
}

fn write(out: &Path, name: &str, ms: usize, peak_db: f32, hits: &[(usize, f32, f32, f32, f32)]) {
    let mut samples = vec![0.; ms * PER_MS];
    for &(at, gain, body, damping, grit) in hits {
        impact(&mut samples, at, gain, body, damping, grit);
    }
    let n = samples.len();
    let mean = samples.iter().sum::<f32>() / n as f32;
    for (i, s) in samples.iter_mut().enumerate() {
        let ramp = i.min(n - 1 - i).min(PER_MS) as f32 / PER_MS as f32;
        *s = (*s - mean) * ramp;
    }
    let peak = samples.iter().map(|v| v.abs()).fold(0., f32::max);
    let gain = 32767. * 10f32.powf(peak_db / 20.) / peak;
    let mut pcm = Vec::with_capacity(n * 4);
    for v in samples {
        let pair = ((v * gain).round() as i16).to_le_bytes();
        pcm.extend_from_slice(&pair);
        pcm.extend_from_slice(&pair);
    }
    fs::write(out.join(format!("{name}.pcm")), pcm).unwrap();
}

pub fn render(out: &Path) {
    // Catch release, front curtain, rear curtain, soft spring return.
    write(
        out,
        "shutter",
        112,
        -18.,
        &[
            (1, 0.30, 1080., 2.1, 1.4),
            (5, 0.96, 660., 4.1, 1.6),
            (9, 0.38, 363., 7.5, 1.1),
            (15, 0.26, 1245., 2.1, 1.8),
            (46, 0.23, 1740., 2.7, 1.7),
            (50, 0.78, 517., 6.1, 1.45),
            (54, 0.32, 881., 4.5, 1.65),
            (64, 0.19, 331., 7.5, 0.9),
        ],
    );
    write(
        out,
        "canister",
        56,
        -23.,
        &[
            (1, 0.38, 1012., 2.7, 1.3),
            (12, 1.0, 417., 5.8, 1.1),
            (17, 0.26, 788., 2.8, 1.3),
        ],
    );
    write(
        out,
        "detent",
        24,
        -27.,
        &[(1, 0.83, 807., 2.5, 0.92), (4, 0.26, 504., 2.7, 0.74)],
    );
}
