//! Shared control geometry and value mapping for the renderer and gestures.
use crate::{
    app::{Action as A, App},
    effects::Effect,
    film,
    studio::Panel,
    wrap::Hsv,
};

#[derive(Clone, Copy, Debug)]
pub enum Scale {
    Strength(u32),
    Exposure,
    Contrast,
    Warmth,
    Tint,
    Color,
    Shadows,
    Highlights,
    Fade,
    Grain,
    Vignette,
    Zoom,
    Special(Effect, usize),
    Hue,
    Saturation(Hsv),
    Brightness(Hsv),
}
#[derive(Clone, Copy, Debug)]
pub struct Control {
    pub scale: Scale,
    pub x: i32,
    pub width: i32,
    pub value: f32,
    pub center: bool,
}
impl Control {
    pub fn read(a: &App, action: A) -> Option<Self> {
        let (scale, value, center) = match action {
            A::QuickAdjust => (
                Scale::Exposure,
                (a.working.knobs[1] + 100) as f32 / 200.,
                true,
            ),
            A::Strength => (
                Scale::Strength(a.picked.paper),
                a.picked.knobs[0] as f32 / 100.,
                false,
            ),
            A::Adjust => {
                let s = a.studio.as_ref()?;
                if s.panel == Panel::Frame {
                    (Scale::Zoom, (s.recipe.crop.zoom - 100) as f32 / 300., false)
                } else {
                    let f = &s.recipe.film;
                    let (lo, hi, v) = s.level();
                    let scale = if s.focus >= film::N {
                        Scale::Special(f.effect, s.focus - film::N)
                    } else {
                        [
                            Scale::Strength(f.paper),
                            Scale::Exposure,
                            Scale::Contrast,
                            Scale::Warmth,
                            Scale::Tint,
                            Scale::Color,
                            Scale::Shadows,
                            Scale::Highlights,
                            Scale::Fade,
                            Scale::Grain,
                            Scale::Vignette,
                        ][s.focus]
                    };
                    (scale, (v - lo) as f32 / (hi - lo) as f32, lo < 0)
                }
            }
            A::Paint(i) if i < 3 => {
                let color = a.design()?.hsv();
                (
                    [
                        Scale::Hue,
                        Scale::Saturation(color),
                        Scale::Brightness(color),
                    ][i],
                    color.0[i],
                    false,
                )
            }
            _ => return None,
        };
        let x = if action == A::QuickAdjust { 93 } else { 58 };
        Some(Self {
            scale,
            x,
            width: 720 - x * 2,
            value: value.clamp(0., 1.),
            center,
        })
    }
    pub fn knob(self) -> i32 {
        self.x + (self.value * self.width as f32).round() as i32
    }
    pub fn drag(self, a: &mut App, action: A, start: i32, x: i32) {
        // Keep the contact point fixed when picking up the metal thumb by
        // its edge. A tap anywhere else positions the control directly.
        let distance = start - self.knob();
        let offset = if distance.abs() <= 32 { distance } else { 0 };
        let mut v = if x <= self.x {
            0.
        } else if x >= self.x + self.width {
            1.
        } else {
            ((x - offset - self.x) as f32 / self.width as f32).clamp(0., 1.)
        };
        if self.center && (v - 0.5).abs() < 0.009 {
            v = 0.5
        }
        let prev = Self::read(a, action).map(|c| c.value);
        match action {
            A::Adjust => {
                if let Some(s) = &mut a.studio {
                    s.adjust(v)
                }
            }
            A::Strength => a.picked.knobs[0] = (v * 100.).round() as i16,
            A::QuickAdjust => a.working.knobs[1] = (v * 200.).round() as i16 - 100,
            A::Paint(i) => {
                if let Some(d) = a.design_mut() {
                    d.adjust(i, v)
                }
            }
            _ => return,
        }
        if !matches!(action, A::Paint(_))
            && prev.is_some_and(|last| last != v)
            && (v == 0. || v == 1. || (self.center && v == 0.5))
        {
            a.pulse("tick")
        }
    }
}
