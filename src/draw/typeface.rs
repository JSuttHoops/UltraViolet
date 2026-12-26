//! Keep one outline per face and rasterize only the letters a screen uses.
//! The keyboard uses the OS fonts separately. These three files also let the
//! desktop preview reproduce the phone typography without installed fonts.
use super::Face;
use fontdue::{Font, FontSettings, Metrics};
use std::collections::HashMap;

const FACES: [&[u8]; 3] = [
    include_bytes!("../../build/sdk/apps/lib/violet/fonts/faceplate/Inter-Regular.ttf"),
    include_bytes!("../../build/sdk/apps/lib/violet/fonts/faceplate/Inter-Medium.ttf"),
    include_bytes!("../../build/sdk/apps/lib/violet/fonts/faceplate/GeistMono-Regular.ttf"),
];
const MASK_BUDGET: usize = 1536 * 1024;
const MAX_GLYPHS: usize = 3072;

pub(super) struct Glyph {
    pub m: Metrics,
    pub coverage: Vec<u8>,
}

#[derive(Default)]
pub(super) struct Fonts {
    faces: [Option<Font>; 3],
    glyphs: HashMap<(usize, i32, char), Glyph>,
    mask_bytes: usize,
}

// Keep the original type scale. During a swipe, adjacent canister widths
// share the same printed code instead of creating a new glyph at every pixel.
fn style(face: Face, size: i32) -> (usize, i32) {
    match face {
        Face::Sans => (0, size.clamp(20, 32)),
        Face::Strong if size <= 43 => (1, size.max(20)),
        Face::Strong => {
            let stops = [43, 54, 57, 60, 63, 68, 70, 74, 96];
            (
                1,
                stops.into_iter().min_by_key(|v| size.abs_diff(*v)).unwrap(),
            )
        }
        Face::Mono | Face::Stamp => (2, size.clamp(7, 30)),
    }
}

impl Fonts {
    pub fn get(&mut self, face: Face, size: i32, ch: char) -> &Glyph {
        let (family, px) = style(face, size);
        let font = self.faces[family].get_or_insert_with(|| {
            Font::from_bytes(
                FACES[family],
                FontSettings {
                    load_substitutions: false,
                    ..Default::default()
                },
            )
            .expect("invalid bundled font")
        });
        // Keep unsupported input out of the cache, even in long custom names.
        let ch = if !ch.is_control() && font.has_glyph(ch) {
            ch
        } else {
            '?'
        };
        if self.glyphs.len() >= MAX_GLYPHS || self.mask_bytes >= MASK_BUDGET {
            self.glyphs.clear();
            self.mask_bytes = 0;
        }
        self.glyphs.entry((family, px, ch)).or_insert_with(|| {
            let (m, coverage) = font.rasterize(ch, px as f32);
            self.mask_bytes += coverage.len();
            Glyph { m, coverage }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::draw::{Draw, Mono, Sans, Stamp, Strong, BG, WHITE};

    #[test]
    fn loads_on_first_use_and_reuses_letters_across_labels() {
        let mut f = Fonts::default();
        assert!(f.faces.iter().all(Option::is_none));
        f.get(Mono, 12, 'V');
        f.get(Stamp, 12, 'V');
        assert_eq!(f.faces.iter().flatten().count(), 1);
        assert_eq!(f.glyphs.len(), 1);
        f.get(Strong, 55, 'U');
        f.get(Strong, 54, 'U');
        assert_eq!(f.glyphs.len(), 2);
        let missing = f.get(Sans, 25, '?').coverage.clone();
        assert_eq!(f.get(Sans, 25, '📷').coverage, missing);
        assert_ne!(f.get(Sans, 25, 'é').coverage, missing);
        assert_eq!(f.glyphs.len(), 4);
    }

    #[test]
    fn long_sessions_evict_masks_and_trim_releases_the_parsed_faces() {
        let mut d = Draw::new();
        let paint = |d: &mut Draw| d.label(18, 45, "Crème · Été 400", Strong, 35, WHITE);
        paint(&mut d);
        let first = d.px[..720 * 90].to_vec();
        for size in 20..=43 {
            for ch in ' '..='ÿ' {
                d.fonts.get(Strong, size, ch);
                assert!(d.fonts.glyphs.len() <= MAX_GLYPHS);
                assert!(d.fonts.mask_bytes <= MASK_BUDGET + 96 * 96);
            }
        }
        d.trim();
        assert!(d.fonts.faces.iter().all(Option::is_none));
        assert!(d.fonts.glyphs.is_empty());
        assert_eq!(d.fonts.mask_bytes, 0);
        d.px.fill(BG);
        paint(&mut d);
        assert!(first == d.px[..720 * 90], "text changed after a trim");
    }
}
