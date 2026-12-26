//! Render transitions from the last displayed pixels. At most one transition
//! is live. A tab change retains only the areas whose content actually changes.
use super::*;
use crate::{
    app::Section,
    effects::Look,
    film::Mode,
    image::Aspect,
    studio::Panel,
    wrap::{Layer, Print},
};

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(super) enum Selection {
    #[default]
    None,
    Intro(Mode, usize),
    Finder(Option<usize>, Aspect, bool),
    Shelf(usize),
    Tools(Panel, usize),
    Look(Look),
    Artwork(Layer, Print),
    Grid(Section),
    Photo(u64, bool),
}

impl Selection {
    pub fn current(a: &App) -> Self {
        match a.page() {
            Page::Welcome => Self::Intro(a.intro.mode, a.intro.position),
            Page::Camera => Self::Finder(
                (a.settings.mode != Mode::Clean).then_some(a.settings.active),
                a.aspect(),
                a.quick,
            ),
            Page::Films => Self::Shelf(a.picker),
            Page::Studio => a
                .studio
                .as_ref()
                .map_or(Self::None, |s| Self::Tools(s.panel, s.focus)),
            Page::Looks => a
                .studio
                .as_ref()
                .map_or(Self::None, |s| Self::Look(s.audition)),
            Page::Canister => a
                .design()
                .map_or(Self::None, |d| Self::Artwork(d.layer, d.film.art.print)),
            Page::Library => Self::Grid(a.section),
            Page::Viewer => a
                .view
                .as_ref()
                .map_or(Self::None, |v| Self::Photo(v.id, v.clean)),
            Page::Guide | Page::Settings => Self::None,
        }
    }
    // Leave the travelling pill, the shutter and the live hit map alone.
    fn areas(self, next: Self) -> &'static [R] {
        use Selection::*;
        match (self, next) {
            (Intro(_, i), Intro(_, j)) if i == j => &[R(0, 1160, W, 105)],
            (Intro(..), Intro(..)) => &[R(0, 758, W, 190)],
            (Finder(i, ..), Finder(j, ..)) if i == j => &[crate::body::MAT],
            (Finder(..), Finder(..)) => &[crate::body::MAT, crate::body::GLASS],
            (Shelf(_), Shelf(_)) => &[R(0, 300, W, 1240)],
            (Tools(p, _), Tools(q, _)) if p == q => &[R(0, 1150, W, 85), R(0, 1250, W, 310)],
            (Tools(..), Tools(..)) => &[R(0, 201, W, 832), R(0, 1150, W, 85), R(0, 1250, W, 310)],
            (Look(_), Look(_)) => &[R(0, 200, W, 1340)],
            (Artwork(_, i), Artwork(_, j)) if i == j => &[R(375, 680, 345, 110), R(0, 795, W, 355)],
            (Artwork(..), Artwork(..)) => &[R(0, 198, W, 400), R(0, 1170, W, 220)],
            (Grid(_), Grid(_)) => &[R(575, 94, 122, 95), R(0, 304, W, H - 304)],
            (Photo(..), Photo(..)) => &[R(0, 80, W, 1195)],
            _ => &[],
        }
    }
}

pub(super) enum Transition {
    Page {
        back: bool,
        start: u64,
    },
    Change {
        areas: &'static [R],
        len: usize,
        start: u64,
    },
}

fn rows(areas: &[R]) -> impl Iterator<Item = std::ops::Range<usize>> + '_ {
    areas.iter().flat_map(|&r| {
        (r.1..r.bottom()).map(move |y| (y * W + r.0) as usize..(y * W + r.right()) as usize)
    })
}

impl Transition {
    pub fn change(
        prev: Selection,
        selection: Selection,
        px: &[Color],
        scratch: &mut Vec<Color>,
        start: u64,
    ) -> Self {
        let areas = prev.areas(selection);
        let len = areas.iter().map(|r| (r.2 * r.3) as usize).sum::<usize>();
        scratch.clear();
        scratch.reserve_exact(2 * len);
        for row in rows(areas) {
            scratch.extend_from_slice(&px[row]);
        }
        Self::Change { areas, len, start }
    }

    fn compose(&self, px: &mut [Color], scratch: &mut Vec<Color>, now: u64, fresh: bool) -> bool {
        match *self {
            Self::Change { areas, len, start } => {
                let dt = now.saturating_sub(start);
                if fresh && dt >= GLIDE_MS {
                    return false;
                }
                if fresh {
                    scratch.truncate(len);
                    for row in rows(areas) {
                        scratch.extend_from_slice(&px[row]);
                    }
                }
                let (old, next) = scratch.split_at(len);
                let mix = (smooth(dt as f32 / GLIDE_MS as f32) * 256.) as u32;
                let mut index = 0;
                for row in rows(areas) {
                    let dst = &mut px[row];
                    let end = index + dst.len();
                    let from = &old[index..end];
                    let to = &next[index..end];
                    match mix {
                        0 => dst.copy_from_slice(from),
                        256 => dst.copy_from_slice(to),
                        _ => {
                            for ((v, &a), &b) in dst.iter_mut().zip(from).zip(to) {
                                *v = blend(a, b, mix);
                            }
                        }
                    }
                    index = end;
                }
                dt < GLIDE_MS
            }
            Self::Page { back, start } => {
                let t = now.saturating_sub(start) as f32 / 215.;
                if fresh {
                    if t >= 1. {
                        return false;
                    }
                    scratch.truncate(px.len());
                    scratch.extend_from_slice(px);
                }
                let (old, next) = scratch.split_at(px.len());
                if t >= 1. {
                    px.copy_from_slice(next);
                    return false;
                }
                if t == 0. {
                    px.copy_from_slice(old);
                    return true;
                }
                let k = 1. - (1. - t).powi(3);
                let shift = ((1. - k) * 114.) as usize * W as usize;
                let mix = (k * 256.) as u32;
                for (i, p) in px.iter_mut().enumerate() {
                    *p = if back {
                        blend(
                            old[i.saturating_sub(114 * W as usize - shift)],
                            next[i],
                            mix,
                        )
                    } else {
                        blend(old[i], next[i.saturating_sub(shift)], mix)
                    };
                }
                true
            }
        }
    }
}

impl Ui {
    /// One bounded scratch allocation serves pages, tabs and the shutter.
    /// Reserve space after the first screen appears. Resizing a large buffer
    /// mid-gesture can stall the UI on VioletOS. trim() releases it on blur.
    pub fn prepare_motion(&mut self) {
        let n = 2 * self.d.px.len();
        if self.scratch.capacity() < n && self.scratch.is_empty() {
            self.scratch.reserve_exact(n);
            self.scratch.resize(n, 0);
            self.scratch.clear();
        }
    }

    pub fn switching(&self) -> bool {
        self.d.rails.moving() || self.transition.is_some()
    }

    /// Hold the exposed view only while JPEG development is in progress.
    /// Once the viewfinder opens, just repaint the moving shutter cap.
    pub fn advance_shutter(&mut self, a: &App) -> Option<R> {
        let photo = self.exposed?;
        let dt = a.now.saturating_sub(a.flash?);
        if a.dirty
            || !a.busy()
            || !a.motion()
            || dt >= camera::SHUTTER_MS
            || a.page() != Page::Camera
            || self.switching()
        {
            return None;
        }
        let shell = self.shell.as_ref()?;
        let cap = crate::body::SHUTTER;
        let mut damage = cap;
        if !self.scratch.is_empty() {
            for (row, src) in rows(&[photo]).zip(self.scratch.chunks_exact(photo.2 as usize)) {
                self.d.px[row].copy_from_slice(src);
            }
            camera::flash(&mut self.d, photo, dt);
            if dt >= camera::FLASH_MS {
                self.scratch.clear()
            }
            damage = R(0, photo.1, W, cap.bottom() - photo.1);
        }
        for row in rows(&[cap]) {
            self.d.px[row.clone()].copy_from_slice(&shell.pixels[row]);
        }
        camera::shutter(&mut self.d, a);
        Some(damage)
    }

    pub(super) fn expose(&mut self, a: &App, photo: R) {
        let Some(dt) = a
            .flash
            .map(|t| a.now.saturating_sub(t))
            .filter(|&dt| dt < camera::SHUTTER_MS && a.motion())
        else {
            return;
        };
        if a.busy()
            && !self.switching()
            && a.toast.is_none()
            && a.dialog.is_none()
            && a.intro.tip.is_none()
        {
            self.exposed = Some(photo);
            self.scratch.clear();
            if dt < camera::FLASH_MS {
                for row in rows(&[photo]) {
                    self.scratch.extend_from_slice(&self.d.px[row]);
                }
            }
        }
        camera::flash(&mut self.d, photo, dt);
    }

    /// Start the animation at presentation. Preparing a new film can take
    /// longer than the entire glide in a software emulator.
    pub fn presented(&mut self, drawn: u64, shown: u64) {
        if let Some(Transition::Change { start, .. } | Transition::Page { start, .. }) =
            &mut self.transition
        {
            if *start == drawn {
                *start = shown
            }
        }
        self.d.rails.presented(drawn, shown);
    }

    /// No app state changed since the last frame. Repaint the moving
    /// indicators and dissolve the two prepared images without regrading
    /// or resampling a photo for every animation frame.
    pub fn advance_switch(&mut self, a: &App) -> Option<R> {
        if a.dirty
            || !a.motion()
            || a.loading()
            || a.dialog.is_some()
            || a.intro.tip.is_some()
            || a.due.is_some()
            || self.last != Some((a.page(), a.stack.len()))
            || self.selection != Selection::current(a)
            || (self.transition.is_none() && !self.d.rails.moving())
        {
            return None;
        }
        if matches!(self.transition, Some(Transition::Page { .. })) {
            self.composite(a.now, false);
            return Some(SCREEN);
        }
        let d = &mut self.d;
        let count = d.hits.len();
        let mut damage = SCREEN;
        match self.selection {
            Selection::Finder(..)
                if a.flash
                    .is_none_or(|t| a.now.saturating_sub(t) > camera::SHUTTER_MS) =>
            {
                let shell = self.shell.as_ref()?;
                // The mode strip is inset into the textured camera body.
                let band = R(13, 1430, 694, 120);
                if self.transition.is_none() {
                    damage = band;
                }
                for row in rows(&[band]) {
                    d.px[row.clone()].copy_from_slice(&shell.pixels[row]);
                }
                d.rails.begin(a.now, true);
                camera::modes(
                    d,
                    1492,
                    a.settings.finish == crate::store::Finish::Pearl,
                    a.settings.mode,
                );
            }
            Selection::Tools(..) => {
                d.rails.begin(a.now, true);
                d.fill(R(0, 1050, W, 99), BG);
                d.fill(R(0, 1237, W, 11), BG);
                darkroom::studio_tabs(d, a);
            }
            Selection::Shelf(_) => {
                d.rails.begin(a.now, true);
                d.fill(R(0, 205, W, 85), BG);
                darkroom::shelf_tabs(d, a);
            }
            Selection::Grid(_) => {
                d.rails.begin(a.now, true);
                d.fill(R(0, 206, W, 92), BG);
                library::sections(d, a);
            }
            Selection::Photo(..) => {
                let v = a.view.as_ref()?;
                if !v.full && a.current().is_some_and(|s| s.paired()) {
                    d.rails.begin(a.now, true);
                    d.fill(R(110, 1277, 500, 88), BLACK);
                    library::versions(d, v);
                }
            }
            Selection::Look(_) => {}
            _ => return None,
        }
        d.hits.truncate(count);
        self.composite(a.now, false);
        Some(damage)
    }

    pub(super) fn composite(&mut self, now: u64, fresh: bool) {
        if self
            .transition
            .as_mut()
            .is_some_and(|t| !t.compose(&mut self.d.px, &mut self.scratch, now, fresh))
        {
            self.transition = None;
            self.scratch.clear();
        }
    }
}
