//! Touch gestures are bound to the target under the initial press. Motion
//! thresholds cancel taps, so a drag across the shutter can't take a photo.
use crate::{
    app::{Action as A, App, Page},
    control::Control,
    draw::Draw,
    film::Mode,
    image::Crop,
    studio::Panel,
};
struct Finger {
    action: Option<A>,
    control: Option<Control>,
    page: Page,
    point: (i32, i32),
    down: u64,
    when: u64,
    drag: bool,
    hold: bool,
    previous: i32,
    velocity: f32,
    scroll: i32,
    exposure: i16,
    center: [i32; 2],
    view_clean: bool,
    zoom: u16,
}
#[derive(Default)]
pub struct Touch {
    finger: Option<Finger>,
    last: u64,
    velocity: f32,
    last_tap: Option<(u64, i32, i32)>,
}
impl Touch {
    pub fn cancel(&mut self, a: &mut App) {
        self.finger = None;
        a.intro.drag = 0;
        self.velocity = 0.;
        self.last_tap = None;
        a.compare = false;
        a.pressed = None;
    }
    pub fn moving(&self) -> bool {
        self.velocity.abs() > 0.05 || self.finger.as_ref().is_some_and(|f| !f.hold && !f.drag)
    }
    pub fn tick(&mut self, a: &mut App) {
        if a.loading() {
            self.velocity = 0.;
            return;
        }
        if let Some(f) = &mut self.finger {
            if !f.hold && !f.drag && a.now.saturating_sub(f.down) > 235 && a.page() == f.page {
                match f.action {
                    Some(A::Photo) if a.current().is_some_and(|s| s.paired()) => {
                        a.pair(!f.view_clean);
                        f.hold = true
                    }
                    Some(A::CameraPreview | A::Compare | A::StudioPreview) if !a.quick => {
                        a.compare = true;
                        f.hold = true
                    }
                    _ => {}
                }
                if f.hold {
                    a.dirty = true;
                    a.pulse("tick")
                }
            }
        } else if self.velocity.abs() > 0.05 {
            if a.page() != Page::Library || !a.motion() {
                self.velocity = 0.;
                return;
            }
            let dt = a.now.saturating_sub(self.last).min(64) as f32;
            self.last = a.now;
            let end = a.scroll_limit();
            a.scroll = (a.scroll + (self.velocity * dt).round() as i32).clamp(0, end);
            self.velocity *= (-dt / 235.).exp();
            if a.scroll == 0 || a.scroll == end {
                self.velocity = 0.
            }
            a.dirty = true;
        }
    }
    pub fn event(&mut self, a: &mut App, d: &Draw, kind: u16, x: i32, y: i32, micros: u64) {
        let time = if micros == 0 { a.now } else { micros / 1000 };
        a.dirty = true;
        if kind == 1 {
            self.velocity = 0.;
            let action = d.at(x, y);
            a.pressed = action;
            a.pressed_at = a.now;
            if matches!(action, Some(A::Adjust | A::Strength)) {
                a.close_tip();
            }
            if action == Some(A::Adjust) {
                if let Some(s) = &mut a.studio {
                    s.checkpoint()
                }
            }
            if action == Some(A::Compare) {
                a.compare = true;
            }
            let mut center = [500; 2];
            if let Some(s) = &a.studio {
                center = s.recipe.crop.center;
            } else if let Some(v) = &a.view {
                center = v.crop.center;
            }
            let scroll = if a.page() == Page::Films {
                a.reel
            } else {
                a.scroll
            };
            self.finger = Some(Finger {
                action,
                control: action.and_then(|act| Control::read(a, act)),
                page: a.page(),
                point: (x, y),
                down: a.now,
                when: time,
                drag: false,
                hold: false,
                previous: y,
                velocity: 0.,
                scroll,
                exposure: a.working.knobs[1],
                center,
                zoom: a.lens.zoom,
                view_clean: a.view.as_ref().is_some_and(|v| v.clean),
            });
        }
        let Some(f) = &mut self.finger else { return };
        if a.loading() && !f.hold {
            if kind == 3 {
                if f.action == Some(A::Dismiss) && d.at(x, y) == f.action {
                    a.act(A::Dismiss);
                }
                self.cancel(a);
            }
            return;
        }
        if a.page() != f.page {
            self.cancel(a);
            return;
        }
        let dx = x - f.point.0;
        let dy = y - f.point.1;
        let horizontal = dx.abs() > dy.abs();
        let end = kind == 3;
        let first = !f.drag && (dx.abs() > 15 || dy.abs() > 15);
        if first {
            f.drag = true;
            if f.control.is_none() {
                a.pressed = None
            }
        }
        if f.hold {
            if end {
                if f.action == Some(A::Photo) {
                    a.pair(f.view_clean)
                }
                a.compare = false;
            }
        } else if let (Some(control), Some(action)) = (f.control, f.action) {
            control.drag(a, action, f.point.0, x)
        } else if f.drag {
            if matches!(f.action, Some(A::TurnRoll(_))) {
                a.drag_intro(if horizontal { dx } else { 0 }, end);
            } else if matches!(f.action, Some(A::TipBody | A::TipSkip | A::TipNext)) {
                if end && dy.abs() > 84 {
                    a.close_tip()
                }
            } else if a.dialog.is_some() {
                if end && dy > 88 {
                    a.act(A::Dismiss)
                }
            } else if f.page == Page::Films && (914..1195).contains(&f.point.1) {
                a.reel = (f.scroll - dx).clamp(0, a.reel_limit());
            } else if f.page == Page::Library && f.point.1 > 312 && !(horizontal && f.point.0 < 40)
            {
                a.scroll = (f.scroll - dy).clamp(0, a.scroll_limit());
                let dt = time.saturating_sub(f.when);
                if dt > 0 && y != f.previous {
                    f.velocity = (0.28 * f.velocity + 0.72 * (f.previous - y) as f32 / dt as f32)
                        .clamp(-4.7, 4.7);
                    f.previous = y;
                    f.when = time;
                }
                if end && dt < 118 && a.motion() {
                    self.last = a.now;
                    self.velocity = f.velocity
                }
            } else if f.action == Some(A::StudioPreview)
                && a.studio.as_ref().is_some_and(|s| s.panel == Panel::Frame)
            {
                let s = a.studio.as_mut().unwrap();
                if first {
                    s.checkpoint()
                }
                let c = &mut s.recipe.crop;
                c.center = pan(*c, f.center, dx, dy, (664, 687), &s.src);
            } else if f.action == Some(A::Photo)
                && a.view.as_ref().is_some_and(|v| v.crop.zoom > 100)
            {
                let v = a.view.as_mut().unwrap();
                v.crop.center = pan(v.crop, f.center, dx, dy, (720, 1512), &v.shown)
            } else if f.action == Some(A::Zoom) {
                a.lens.zoom = (f.zoom as i32 - dy + dx / 2).clamp(100, 400) as u16;
                a.zoom_at = Some(a.now);
            } else if f.action == Some(A::CameraPreview)
                && !horizontal
                && a.settings.mode != Mode::Clean
            {
                a.quick = true;
                a.working.knobs[1] = (f.exposure - dy as i16 / 3).clamp(-100, 100);
            } else if end {
                if horizontal && f.point.0 < 40 && dx > 108 {
                    a.act(A::Back)
                } else if horizontal && dx.abs() > 80 {
                    let direction = -dx.signum();
                    match f.action {
                        Some(A::CameraPreview | A::Films) => a.step_film(direction),
                        Some(A::Photo) => a.step_photo(direction),
                        Some(A::Compare) if a.page() == Page::Films => a.step_film(direction),
                        _ => {}
                    }
                } else if dy > 116 && matches!(f.page, Page::Viewer | Page::Films) {
                    a.act(A::Back)
                }
            }
        } else if end {
            if let Some(action) = f.action {
                if action == A::Photo
                    && self.last_tap.is_some_and(|(t, px, py)| {
                        time.saturating_sub(t) < 345 && (px - x).abs() < 56 && (py - y).abs() < 56
                    })
                {
                    if let Some(v) = &mut a.view {
                        let expanding = v.crop.zoom == 100;
                        v.full = true;
                        v.crop = if expanding {
                            Crop {
                                zoom: 230,
                                center: [x * 1000 / 720, (y - 72) * 1000 / 1512],
                                ..Default::default()
                            }
                        } else {
                            Crop::default()
                        };
                    }
                    self.last_tap = None;
                } else {
                    if action == A::Photo {
                        self.last_tap = Some((time, x, y))
                    }
                    if action == A::Compare || d.at(x, y) == Some(action) {
                        a.act(action)
                    }
                }
            }
        }
        if end {
            self.finger = None;
            a.compare = false;
            a.pressed = None;
        }
    }
}
fn pan(
    c: Crop,
    start: [i32; 2],
    dx: i32,
    dy: i32,
    (w, h): (i32, i32),
    source: &crate::image::Photo,
) -> [i32; 2] {
    let (sw, sh) = (source.w, source.h);
    let (_, _, cw, ch) = c.rect(sw, sh);
    let (sw, sh) = if c.rotate.is_multiple_of(2) {
        (sw, sh)
    } else {
        (sh, sw)
    };
    let scale = (w as f32 / cw as f32).min(h as f32 / ch as f32);
    let axis = |at: i32, moved: i32, n: usize, span: usize| {
        let border = (span * 500 / n) as i32;
        (at.clamp(border, 1000 - border)
            - (moved as f32 * 1000. / (n as f32 * scale)).round() as i32)
            .clamp(border, 1000 - border)
    };
    [axis(start[0], dx, sw, cw), axis(start[1], dy, sh, ch)]
}
