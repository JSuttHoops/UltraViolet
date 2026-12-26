//! Rasterize the pinned faces on the developer machine. Reading small,
//! independent pages on demand avoids parsing three TrueType fonts with
//! software floating point on the device. The phone build carries no TTFs.
use fontdue::{Font, FontSettings};
use std::{env, fs, path::PathBuf};
#[path = "tools/foley.rs"]
mod foley;

fn main() {
    println!("cargo:rerun-if-changed=tools/foley.rs");
    println!("cargo:rerun-if-changed=build.rs");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    foley::render(&out);
    let mut atlas = vec![];
    let mut index = String::from("pub const PAGES: &[(u8,i32,usize,usize)]=&[\n");
    for (face, name) in ["Inter-Regular", "Inter-Medium", "GeistMono-Regular"]
        .into_iter()
        .enumerate()
    {
        let ttf = format!("build/sdk/apps/lib/violet/fonts/faceplate/{name}.ttf");
        println!("cargo:rerun-if-changed={ttf}");
        let font = Font::from_bytes(
            fs::read(ttf).expect("Run python tools/prepare.py first"),
            FontSettings::default(),
        )
        .unwrap();
        let sizes: Vec<i32> = match face {
            0 => (20..=32).collect(),
            1 => (20..=43).chain([54, 57, 60, 63, 68, 70, 74, 96]).collect(),
            _ => (7..=30).collect(),
        };
        let mut chars: Vec<_> = font
            .chars()
            .keys()
            .copied()
            .filter(|ch| !ch.is_control())
            .collect();
        chars.sort_unstable();
        for size in sizes {
            let mut page = vec![];
            for &ch in &chars {
                // Large type is only used for the timer or the letterpress
                // code, and small mono is reserved for the film back.
                if size > 43 && !ch.is_ascii_alphanumeric() && !matches!(ch, '?' | '&') {
                    continue;
                }
                if size == 96 && !ch.is_ascii_digit() && ch != '?' {
                    continue;
                }
                let (m, coverage) = font.rasterize(ch, size as f32);
                assert!(m.width < 256 && m.height < 256);
                page.extend((ch as u32).to_le_bytes());
                page.extend([
                    m.width as u8,
                    m.height as u8,
                    m.xmin as i8 as u8,
                    m.ymin as i8 as u8,
                ]);
                page.extend(m.advance_width.to_le_bytes());
                page.extend(coverage)
            }
            let start = atlas.len();
            atlas.extend(miniz_oxide::deflate::compress_to_vec(&page, 5));
            index.push_str(&format!("({face},{size},{start},{}),\n", atlas.len()));
        }
    }
    index.push_str("];");
    fs::write(out.join("glyphs.bin"), atlas).unwrap();
    fs::write(out.join("pages.rs"), index).unwrap();
}
