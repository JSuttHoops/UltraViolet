//! The host preview and the phone share this renderer, including the hit
//! targets. The compositor never has access to the capture buffers.
mod camera;
mod canister;
mod scale;
use scale::slider;
mod darkroom;
mod dialog;
mod intro;
mod library;
mod settings;
mod transition;
use crate::{
    app::{Action as A, App, Page},
    body::Shell,
    draw::*,
    icon::Icon as I,
};
use transition::{Selection, Transition};

pub struct Ui {
    pub d: Draw,
    shell: Option<Shell>,
    last: Option<(Page, usize)>,
    selection: Selection,
    transition: Option<Transition>,
    scratch: Vec<Color>,
    exposed: Option<R>,
}
impl Default for Ui {
    fn default() -> Self {
        Self::new()
    }
}
impl Ui {
    pub fn new() -> Self {
        Self {
            d: Draw::new(),
            shell: None,
            last: None,
            selection: Selection::None,
            transition: None,
            scratch: Vec::new(),
            exposed: None,
        }
    }
    pub fn trim(&mut self) {
        self.d.trim();
        self.shell = None;
        self.exposed = None;
        self.scratch = Vec::new();
        self.transition = None;
        self.selection = Selection::None;
        self.last = None;
    }
    pub fn moving(&self, a: &App) -> bool {
        let recent = |time: Option<u64>, ms| time.is_some_and(|t| a.now.saturating_sub(t) <= ms);
        a.due.is_some()
            || (a.motion()
                && (self.transition.is_some()
                    || self.d.rails.moving()
                    || intro::moving(a)
                    || (a.page() == Page::Camera && recent(a.flash, camera::SHUTTER_MS))
                    || recent(a.remix_at, 270)
                    || a.toast.as_ref().is_some_and(|(_, t)| {
                        t.saturating_sub(a.now) > 2050 || t.saturating_sub(a.now) < 175
                    })))
    }
    /// The surrounding camera is still. Preserve its hit targets and
    /// redraw just the live picture, including its antialiased border.
    pub fn refresh_finder(&mut self, a: &App) -> Option<R> {
        if self.last != Some((Page::Camera, 1))
            || a.page() != Page::Camera
            || a.toast.is_some()
            || a.dialog.is_some()
            || a.camera != crate::app::CameraState::Ready
            || self.moving(a)
        {
            return None;
        }
        let p = a.preview.as_ref()?;
        let shell = &self.shell.as_ref()?.pixels;
        let area = crate::zoom::finder(a.quick);
        for y in area.1..area.bottom() {
            let i = (y * W + area.0) as usize;
            let row = i..i + area.2 as usize;
            self.d.px[row.clone()].copy_from_slice(&shell[row]);
        }
        camera::preview(&mut self.d, a, p);
        Some(area)
    }
    pub fn render(&mut self, a: &App) {
        if self.exposed.take().is_some() {
            self.scratch.clear();
        }
        let key = (a.page(), a.stack.len());
        let selection = Selection::current(a);
        let same = self.last == Some(key);
        self.d.rails.begin(a.now, same && a.motion());
        if !a.motion() || a.flash == Some(a.now) && a.page() == Page::Camera {
            self.transition = None;
            if !a.motion() {
                self.scratch = Vec::new();
            } else {
                self.scratch.clear();
            }
        } else if let Some(prev) = self.last {
            if !same {
                self.scratch.clear();
                self.scratch.reserve_exact(2 * self.d.px.len());
                self.scratch.extend_from_slice(&self.d.px);
                self.transition = Some(Transition::Page {
                    start: a.now,
                    back: prev.1 > key.1,
                });
            } else if self.selection != selection {
                self.transition = Some(Transition::change(
                    self.selection,
                    selection,
                    &self.d.px,
                    &mut self.scratch,
                    a.now,
                ));
            }
        }
        self.selection = selection;
        self.last = Some(key);
        self.d.reset();
        match a.page() {
            Page::Welcome => intro::welcome(&mut self.d, a),
            Page::Camera => {
                if let Some(photo) = camera::draw(&mut self.d, a, &mut self.shell) {
                    self.expose(a, photo);
                }
            }
            Page::Films => darkroom::films(&mut self.d, a),
            Page::Studio => darkroom::studio(&mut self.d, a),
            Page::Looks => darkroom::looks(&mut self.d, a),
            Page::Canister => canister::draw(&mut self.d, a),
            Page::Library => library::grid(&mut self.d, a),
            Page::Viewer => library::viewer(&mut self.d, a),
            Page::Settings => settings::draw(&mut self.d, a),
            Page::Guide => settings::guide(&mut self.d, a),
        }
        if let Some(tip) = a.intro.tip {
            intro::hint(&mut self.d, a, tip)
        }
        if let Some(dialog) = a.dialog {
            self.d.hits.clear();
            dialog::draw(&mut self.d, a, dialog)
        }
        if let Some((msg, until)) = &a.toast {
            let left = until.saturating_sub(a.now);
            let k = if a.motion() {
                smooth(left.min(2200 - left.min(2200)) as f32 / 140.)
            } else {
                1.
            };
            let y = if a.keyboard() {
                846
            } else if a.page() == Page::Camera {
                928
            } else {
                1404
            };
            let y = y + ((1. - k) * 13.) as i32;
            let w = (self.d.width(msg, Strong, 25) + 64).min(692);
            let r = R::mid(360, y, w, 79);
            self.d.round(r, 40, alpha(0xff27232e, (245. * k) as u32));
            self.d.outline(r, 40, 1, alpha(WHITE, (57. * k) as u32));
            self.d
                .center(360, y, msg, Strong, 25, alpha(FG, (255. * k) as u32))
        }
        if a.loading() {
            self.d.hits.clear();
            if let Some(id) = a.loading_badge() {
                library::opening(&mut self.d, a, id);
            }
        }
        self.composite(a.now, true);
    }
}
fn tab_color(marker: R, x: i32, normal: Color, selected: Color) -> Color {
    let distance = (marker.cx() - x).abs() as f32;
    lerp(normal, selected, smooth(1. - distance / marker.2 as f32))
}
fn header(d: &mut Draw, a: &App, title: &str, back: I) {
    soft_icon(d, a, (68, 143), back, A::Back, true);
    d.center(360, 143, title, Strong, 36, FG);
}
fn soft_icon(d: &mut Draw, a: &App, pos: (i32, i32), i: I, action: A, enabled: bool) {
    let (x, y) = pos;
    let down = a.pressed == Some(action);
    d.circle(
        x,
        y,
        if down { 36 } else { 39 },
        if down { RULE } else { PANEL },
    );
    d.icon(i, x, y, 37, if enabled { FG } else { 0xff696973 });
    if enabled {
        d.hit(R::mid(x, y, 104, 102), action)
    }
}
fn button(d: &mut Draw, a: &App, r: R, title: &str, action: A, primary: bool) {
    let c = if primary { LILAC } else { PANEL };
    let down = a.pressed == Some(action);
    let b = if down { r.inside(3) } else { r };
    d.round(b, b.3 / 2, if down { lerp(c, BLACK, 0.1) } else { c });
    d.center(
        b.cx(),
        b.cy(),
        title,
        Strong,
        28,
        if primary { INK } else { FG },
    );
    d.hit(r, action)
}
fn text_button(d: &mut Draw, a: &App, x: i32, y: i32, title: &str, action: A, c: Color) {
    let w = d.width(title, Strong, 27) + 48;
    if a.pressed == Some(action) {
        d.round(R::mid(x, y, w, 66), 33, PANEL)
    }
    d.center(x, y, title, Strong, 27, c);
    d.hit(R::mid(x, y, w.max(100), 96), action)
}
