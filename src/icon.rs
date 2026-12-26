//! Lightly rounded, optically centered glyphs drawn on a 24-unit grid.
use crate::draw::{Color, Draw, Strong, R};
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    Back,
    Next,
    Close,
    Check,
    Plus,
    Timer,
    Flip,
    Settings,
    Gallery,
    Camera,
    Grid,
    Sliders,
    Sun,
    Dice,
    Lock,
    Unlock,
    Undo,
    Redo,
    Compare,
    Heart,
    Info,
    Trash,
    Restore,
    Rotate,
    Mirror,
    Frame,
    Pair,
    Pen,
    Roll,
    Book,
    Zoom,
    Drop,
}
impl Draw {
    pub fn icon(&mut self, icon: Icon, x: i32, y: i32, size: i32, c: Color) {
        use Icon::*;
        let k = size as f32 / 24.;
        let f = |v: f32| (v * k).round() as i32;
        let p = |a: i32, b: i32| {
            (
                x as f32 + (a - 12) as f32 * k,
                y as f32 + (b - 12) as f32 * k,
            )
        };
        let s = (1.75 * k).max(1.65);
        let w = s.round() as i32;
        let rect = |a, b, h, v| {
            let (ax, ay) = p(a, b);
            R(
                ax.round() as i32,
                ay.round() as i32,
                f(h as f32),
                f(v as f32),
            )
        };
        let path = |d: &mut Draw, points: &[(i32, i32)]| {
            for pair in points.windows(2) {
                let (a, b) = pair[0];
                let (u, v) = pair[1];
                d.stroke(p(a, b), p(u, v), s, c);
            }
        };
        let circle = |d: &mut Draw, a, b, r| {
            let (x, y) = p(a, b);
            d.circle(x.round() as i32, y.round() as i32, f(r).max(1), c);
        };
        let ring = |d: &mut Draw, a, b, r: i32| {
            d.outline(rect(a - r, b - r, 2 * r, 2 * r), f(r as f32), w, c)
        };
        match icon {
            Back => path(self, &[(15, 4), (7, 12), (15, 20)]),
            Next => path(self, &[(9, 4), (17, 12), (9, 20)]),
            Close => {
                path(self, &[(5, 5), (19, 19)]);
                path(self, &[(19, 5), (5, 19)])
            }
            Check => path(self, &[(4, 12), (9, 17), (20, 6)]),
            Plus => {
                path(self, &[(4, 12), (20, 12)]);
                path(self, &[(12, 4), (12, 20)])
            }
            Timer => {
                ring(self, 12, 14, 9);
                path(self, &[(10, 2), (14, 2)]);
                path(self, &[(18, 7), (20, 5)]);
                path(self, &[(12, 9), (12, 14), (15, 16)])
            }
            Flip => {
                path(
                    self,
                    &[
                        (3, 11),
                        (4, 8),
                        (7, 5),
                        (10, 4),
                        (14, 4),
                        (17, 5),
                        (20, 8),
                        (21, 11),
                    ],
                );
                path(self, &[(17, 9), (21, 11), (23, 7)]);
                path(
                    self,
                    &[
                        (21, 13),
                        (20, 16),
                        (17, 19),
                        (14, 20),
                        (10, 20),
                        (7, 19),
                        (4, 16),
                        (3, 13),
                    ],
                );
                path(self, &[(1, 17), (3, 13), (7, 15)])
            }
            Settings => {
                self.outline(R::mid(x, y, f(18.), f(18.)), f(9.), f(5.55), c);
                for i in 0..8 {
                    let a = i as f32 * std::f32::consts::FRAC_PI_4;
                    let point = |r: f32| (x as f32 + a.sin() * r * k, y as f32 + a.cos() * r * k);
                    self.stroke(point(7.6), point(9.2), 4.1 * k, c)
                }
            }
            Gallery => {
                self.outline(rect(3, 8, 18, 14), f(2.5), w, c);
                path(self, &[(5, 5), (19, 5)]);
                path(self, &[(8, 2), (16, 2)]);
                path(self, &[(5, 20), (9, 16), (11, 18), (16, 13), (20, 17)]);
                circle(self, 8, 13, 1.4)
            }
            Camera => {
                self.outline(rect(2, 6, 20, 15), f(3.), w, c);
                ring(self, 12, 13, 5);
                path(self, &[(7, 6), (9, 3), (15, 3), (17, 6)])
            }
            Grid => {
                for i in [8, 16] {
                    path(self, &[(i, 3), (i, 21)]);
                    path(self, &[(3, i), (21, i)])
                }
            }
            Sliders => {
                for (i, j) in [(6, 9), (12, 16), (18, 7)] {
                    path(self, &[(3, i), (j - 2, i)]);
                    path(self, &[(j + 2, i), (21, i)]);
                    circle(self, j, i, 2.2)
                }
            }
            Sun => {
                ring(self, 12, 12, 6);
                for i in 0..8 {
                    let a = i as f32 * std::f32::consts::FRAC_PI_4;
                    let at = |r: f32| (x as f32 + a.cos() * r * k, y as f32 + a.sin() * r * k);
                    self.stroke(at(8.5), at(10.), s, c);
                }
            }
            Dice => {
                self.outline(rect(2, 2, 20, 20), f(5.), w, c);
                for (a, b) in [(7, 7), (7, 17), (12, 12), (17, 7), (17, 17)] {
                    circle(self, a, b, 1.4)
                }
            }
            Lock | Unlock => {
                let mut pts = vec![(7, 10), (7, 7), (8, 4), (10, 3), (12, 2), (15, 3), (17, 6)];
                if icon == Lock {
                    pts.push((17, 10))
                }
                path(self, &pts);
                self.outline(rect(4, 9, 16, 13), f(3.), w, c);
                path(self, &[(12, 14), (12, 17)])
            }
            Undo | Redo | Restore | Rotate => {
                let t = |a| if icon == Redo { 24 - a } else { a };
                path(self, &[(t(3), 4), (t(3), 10), (t(9), 10)]);
                path(
                    self,
                    &[
                        (t(3), 10),
                        (t(6), 6),
                        (t(10), 4),
                        (t(14), 4),
                        (t(18), 6),
                        (t(20), 9),
                        (t(20), 15),
                        (t(18), 18),
                        (t(14), 20),
                        (t(8), 20),
                    ],
                );
                if icon == Rotate {
                    self.outline(rect(7, 12, 8, 8), f(1.), w, c)
                }
            }
            Compare => {
                self.outline(rect(2, 4, 20, 16), f(3.), w, c);
                path(self, &[(12, 2), (12, 22)]);
                self.round(rect(14, 7, 5, 10), f(1.), c)
            }
            Heart => path(
                self,
                &[
                    (12, 21),
                    (4, 13),
                    (2, 10),
                    (2, 7),
                    (4, 4),
                    (8, 3),
                    (12, 6),
                    (16, 3),
                    (20, 4),
                    (22, 7),
                    (22, 10),
                    (20, 13),
                    (12, 21),
                ],
            ),
            Info => {
                ring(self, 12, 12, 11);
                circle(self, 12, 7, 1.15);
                path(self, &[(11, 11), (12, 11), (12, 17)])
            }
            Trash => {
                path(self, &[(3, 6), (21, 6)]);
                path(self, &[(9, 6), (10, 3), (14, 3), (15, 6)]);
                path(
                    self,
                    &[(5, 6), (6, 20), (7, 21), (17, 21), (18, 20), (19, 6)],
                );
                for i in [10, 14] {
                    path(self, &[(i, 10), (i, 17)])
                }
            }
            Mirror => {
                path(self, &[(12, 2), (12, 22)]);
                path(self, &[(8, 5), (8, 19), (2, 19), (8, 5)]);
                path(self, &[(16, 5), (16, 19), (22, 19), (16, 5)])
            }
            Frame => {
                path(self, &[(6, 2), (6, 17), (7, 18), (22, 18)]);
                path(self, &[(2, 6), (17, 6), (18, 7), (18, 22)])
            }
            Pair => {
                self.outline(rect(7, 3, 14, 15), f(3.), w, c);
                path(self, &[(3, 7), (3, 19), (5, 21), (16, 21)])
            }
            Pen => {
                path(
                    self,
                    &[
                        (4, 15),
                        (16, 3),
                        (18, 3),
                        (21, 6),
                        (21, 8),
                        (9, 20),
                        (3, 21),
                        (4, 15),
                    ],
                );
                path(self, &[(13, 6), (18, 11)])
            }
            Roll => {
                self.outline(rect(4, 4, 16, 18), f(3.), w, c);
                path(self, &[(9, 2), (15, 2)]);
                path(self, &[(5, 8), (19, 8)]);
                path(self, &[(5, 18), (19, 18)]);
                circle(self, 9, 13, 1.4)
            }
            Book => {
                self.outline(rect(4, 2, 16, 20), f(3.), w, c);
                path(self, &[(4, 17), (19, 17)]);
                path(self, &[(9, 8), (15, 8)])
            }
            Zoom => {
                ring(self, 10, 10, 8);
                path(self, &[(16, 16), (21, 21)]);
                self.center(x - f(2.), y - f(2.), "+", Strong, f(12.), c)
            }
            Drop => path(self, &[(5, 9), (12, 16), (19, 9)]),
        }
    }
}
