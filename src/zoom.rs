//! Pinch geometry shared by the finder, viewer and crop editor. Work in
//! source coordinates so the point below the fingers stays stationary.
//! A new gesture re-anchors after hitting either stop, with no dead travel.
use crate::{
    app::{App, CameraState, Page},
    draw::R,
    image::Crop,
    studio::Panel,
};
pub fn finder(quick: bool) -> R {
    R(52, 212, 616, if quick { 686 } else { 790 })
}
pub const STUDIO: R = R(28, 212, 664, 687);
pub const VIEW: R = R(13, 212, 694, 1036);
pub const FULL: R = R(0, 72, 720, 1512);

#[derive(Clone, Copy)]
pub struct Zoom {
    page: Page,
    zone: R,
    crop: Crop,
    width: usize,
    height: usize,
    distance: f32,
    start: f32,
    anchor: [f32; 2],
    limit: u16,
}
impl Zoom {
    fn pos(&self, x: f32, y: f32) -> [f32; 2] {
        [
            (x - self.zone.0 as f32) / self.zone.2 as f32,
            (y - self.zone.1 as f32) / self.zone.3 as f32,
        ]
    }
    fn source(&self, x: f32, y: f32) -> [f32; 2] {
        let [fx, fy] = self.pos(x, y);
        let (ox, oy, cw, ch) = self.crop.rect(self.width, self.height);
        [ox as f32 + fx * cw as f32, oy as f32 + fy * ch as f32]
    }
    pub fn start(a: &mut App, x: f32, y: f32, span: f32) -> Option<Self> {
        if a.loading() || a.dialog.is_some() || a.due.is_some() || !span.is_finite() || span < 0. {
            return None;
        }
        let (width, height, crop, bounds, limit) = match a.page() {
            Page::Camera if a.camera == CameraState::Ready => {
                let pic = a.preview.as_ref()?;
                (pic.w, pic.h, a.camera_crop(), finder(a.quick), 400)
            }
            Page::Viewer => {
                let v = a.view.as_ref()?;
                (
                    v.shown.w,
                    v.shown.h,
                    v.crop,
                    if v.full { FULL } else { VIEW },
                    600,
                )
            }
            Page::Studio => {
                let s = a.studio.as_ref()?;
                if s.panel != Panel::Frame {
                    return None;
                }
                (s.src.w, s.src.h, s.recipe.crop, STUDIO, 400)
            }
            _ => return None,
        };
        let (_, _, cw, ch) = crop.rect(width, height);
        let scale = (bounds.2 as f32 / cw as f32).min(bounds.3 as f32 / ch as f32);
        let zone = R::mid(
            bounds.cx(),
            bounds.cy(),
            (cw as f32 * scale) as i32,
            (ch as f32 * scale) as i32,
        );
        if !zone.contains(x as i32, y as i32) {
            return None;
        }
        let mut drag = Self {
            page: a.page(),
            width,
            height,
            crop,
            zone,
            distance: span,
            start: crop.zoom as f32,
            anchor: [0.; 2],
            limit,
        };
        drag.anchor = drag.source(x, y);
        if drag.page == Page::Studio {
            a.studio.as_mut()?.checkpoint()
        }
        a.compare = false;
        a.pressed = None;
        Some(drag)
    }
    pub fn update(&mut self, a: &mut App, x: f32, y: f32, span: f32) {
        if a.page() != self.page
            || !x.is_finite()
            || !y.is_finite()
            || !span.is_finite()
            || span < 24.
        {
            return;
        }
        if self.distance < 24. {
            self.distance = span;
            self.anchor = self.source(x, y);
            return;
        }
        let desired = self.start * span / self.distance;
        let zoom = desired.round().clamp(100., self.limit as f32) as u16;
        self.crop.zoom = zoom;
        let [u, v] = self.pos(x, y);
        let (_, _, cw, ch) = self.crop.rect(self.width, self.height);
        let (w, h) = if self.crop.rotate.is_multiple_of(2) {
            (self.width, self.height)
        } else {
            (self.height, self.width)
        };
        let axis = |anchor: f32, frac: f32, n: usize, visible: usize| {
            let half = visible as f32 / 2.;
            let center = (anchor + (0.5 - frac) * visible as f32).clamp(half, n as f32 - half);
            (center * 1000. / n as f32).round() as i32
        };
        self.crop.center = [
            axis(self.anchor[0], u, w, cw),
            axis(self.anchor[1], v, h, ch),
        ];
        if desired < 100. || desired > self.limit as f32 {
            self.distance = span;
            self.start = zoom as f32;
            self.anchor = self.source(x, y);
        }
        match self.page {
            Page::Camera => {
                a.lens = self.crop;
                a.zoom_at = Some(a.now)
            }
            Page::Studio => {
                if let Some(s) = &mut a.studio {
                    s.recipe.crop = self.crop
                }
            }
            Page::Viewer => {
                if let Some(v) = &mut a.view {
                    v.crop = self.crop
                }
            }
            _ => return,
        }
        a.dirty = true;
    }
}
