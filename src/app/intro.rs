//! First run is a draft until Open camera. Existing users can rehearse
//! the introduction from the field guide without touching the live roll.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tip {
    Canister,
    Preview,
    Make,
    Remix,
}

#[derive(Default)]
pub struct Intro {
    pub tip: Option<Tip>,
    pub tip_at: u64,
    pub position: usize,
    pub mode: Mode,
    pub drag: i32,
    pub settle: Option<(u64, i32)>,
}

impl Intro {
    pub const POINTER_MS: u64 = 4_200;
    pub const STEP: i32 = 246;
    pub fn new(settings: &Settings) -> Self {
        Self {
            position: settings.active.min(film::CLASSICS),
            mode: settings.mode,
            ..Self::default()
        }
    }
    fn show(&mut self, tip: Tip, now: u64) {
        self.tip = Some(tip);
        self.tip_at = now;
    }
}
impl App {
    pub fn intro_count(&self) -> usize {
        film::CLASSICS + usize::from(self.settings.active >= film::CLASSICS)
    }
    pub fn intro_film(&self, offset: i32) -> usize {
        let pos =
            (self.intro.position as i32 + offset).rem_euclid(self.intro_count() as i32) as usize;
        if pos == film::CLASSICS {
            self.settings.active
        } else {
            pos
        }
    }
    pub fn drag_intro(&mut self, dx: i32, released: bool) {
        if self.page() != Page::Welcome {
            return;
        }
        let distance = dx.clamp(-Intro::STEP, Intro::STEP);
        self.intro.drag = distance;
        self.intro.settle = None;
        if released {
            self.turn_intro(if distance.abs() >= 65 {
                -distance.signum()
            } else {
                0
            });
        }
        self.dirty = true;
    }
    fn turn_intro(&mut self, by: i32) {
        let step = by.signum();
        self.intro.position =
            (self.intro.position as i32 + step).rem_euclid(self.intro_count() as i32) as usize;
        let offset = self.intro.drag + Intro::STEP * step;
        self.intro.drag = 0;
        self.intro.settle = (self.motion() && offset != 0).then_some((self.now, offset));
        if step != 0 {
            self.cue(Cue::Detent);
            self.pulse("tick")
        }
    }
    pub(super) fn replay_intro(&mut self) {
        if self.page() != Page::Guide {
            return;
        }
        self.intro = Intro::new(&self.settings);
        self.push(Page::Welcome);
    }
    pub(super) fn welcome_action(&mut self, action: Action) {
        match action {
            Action::TurnRoll(n) => self.turn_intro(n),
            Action::SetMode(m) if self.intro.mode != m => {
                self.intro.mode = m;
                self.cue(Cue::Detent);
                self.pulse("tick");
            }
            Action::Begin => {
                let index = self.intro_film(0);
                if index != self.settings.active {
                    self.working = self.recipe(index).unwrap().clone();
                    self.settings.active = index;
                }
                self.settings.mode = self.intro.mode;
                self.settings.tips = crate::store::Tips::returning();
                self.camera_home();
                self.intro.show(Tip::Canister, self.now);
                self.pulse("commit");
                // Commit before consent can cover or suspend the app.
                self.remember();
                self.flush();
            }
            Action::Back if self.stack.len() > 2 => {
                self.pop();
            }
            _ => {}
        }
    }
    pub(super) fn first_visit(&mut self) {
        self.intro.tip = None;
        let tip = match self.page() {
            Page::Films if self.studio.is_none() && !self.settings.tips.shelf => {
                self.settings.tips.shelf = true;
                Tip::Preview
            }
            Page::Studio
                if self.studio.as_ref().is_some_and(|s| !s.editing())
                    && !self.settings.tips.studio =>
            {
                self.settings.tips.studio = true;
                Tip::Remix
            }
            _ => return,
        };
        self.intro.show(tip, self.now);
        self.remember();
    }
    pub(super) fn clear_pointer(&mut self) {
        if self.intro.tip == Some(Tip::Canister) {
            self.intro.tip = None;
            self.dirty = true;
        }
    }
    pub fn close_tip(&mut self) {
        if self.intro.tip.take().is_some() {
            self.dirty = true;
            self.flush()
        }
    }
    pub(super) fn advance_tip(&mut self) {
        if self.intro.tip == Some(Tip::Preview) {
            self.intro.show(Tip::Make, self.now);
        } else {
            self.close_tip();
        }
    }
}
