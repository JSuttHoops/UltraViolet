//! A six-bladed iris on the same dot matrix used by VioletOS Home.
//! Bit zero is the left edge of a row.
use crate::draw::{lerp, Color, Draw};
pub const IRIS: [u16; 16] = [
    0b0000001111000000,
    0b0000111110110000,
    0b0001111100111000,
    0b0011111000111100,
    0b0110010001111110,
    0b0111000111111110,
    0b1111100000110001,
    0b1111100000000111,
    0b1110000000011111,
    0b1000110000011111,
    0b0111111110001110,
    0b0111111000100110,
    0b0011110001111100,
    0b0001110011111000,
    0b0000110111110000,
    0b0000001111000000,
];

pub fn dots(d: &mut Draw, x: i32, y: i32, pitch: i32, from: Color, to: Color) {
    for (j, &row) in IRIS.iter().enumerate() {
        for i in 0..16 {
            if row & (1 << i) != 0 {
                let (h, v) = (
                    x + (i - 8) * pitch + pitch / 2,
                    y + (j as i32 - 8) * pitch + pitch / 2,
                );
                let c = lerp(from, to, (i + j as i32) as f32 / 30.);
                if pitch < 4 {
                    d.round(crate::draw::R::mid(h, v, pitch, pitch), 1, c)
                } else {
                    d.circle(h, v, pitch / 2, c)
                }
            }
        }
    }
}
