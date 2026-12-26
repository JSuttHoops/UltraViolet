//! The same darkroom develops a new recipe and an edited copy. History is
//! metadata only, with a single checkpoint per gesture (never per pixel).
use crate::{
    effects::{Effect, Look, FIELDS},
    film::{self, range, Film, N, NEUTRAL},
    image::{Crop, Photo},
    store::Id,
};
use std::{collections::VecDeque, sync::Arc};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Panel {
    Light,
    Color,
    Texture,
    Looks,
    Frame,
}
impl Panel {
    pub const ALL: [Self; 5] = [
        Self::Light,
        Self::Color,
        Self::Texture,
        Self::Looks,
        Self::Frame,
    ];
    pub fn name(self) -> &'static str {
        match self {
            Self::Light => "Light",
            Self::Color => "Color",
            Self::Texture => "Texture",
            Self::Looks => "Looks",
            Self::Frame => "Crop",
        }
    }
    pub fn knobs(self) -> &'static [usize] {
        match self {
            Self::Light => &[1, 2, 6, 7],
            Self::Color => &[3, 4, 5],
            Self::Texture => &[8, 9, 10],
            Self::Looks => &FIELDS,
            Self::Frame => &[],
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Recipe {
    pub film: Film,
    pub seed: u32,
    pub crop: Crop,
}
pub struct Studio {
    pub src: Arc<Photo>,
    pub source: Option<Id>,
    pub recipe: Recipe,
    pub start: Recipe,
    pub panel: Panel,
    pub focus: usize,
    pub locks: u16,
    undo: VecDeque<Recipe>,
    redo: Vec<Recipe>,
    pub original: Option<usize>,
    pub audition: Look,
    pub design: Option<crate::wrap::Design>,
}
impl Studio {
    pub fn new(src: Arc<Photo>, source: Option<Id>, film: Film, seed: u32) -> Self {
        let recipe = Recipe {
            film,
            seed,
            crop: Crop::default(),
        };
        Self {
            src,
            source,
            start: recipe.clone(),
            recipe,
            panel: Panel::Light,
            focus: 1,
            locks: 0,
            undo: VecDeque::new(),
            redo: vec![],
            original: None,
            audition: Look::Off,
            design: None,
        }
    }
    pub fn editing(&self) -> bool {
        self.source.is_some()
    }
    pub fn changed(&self) -> bool {
        self.recipe != self.start || self.design.as_ref().is_some_and(|d| d.changed())
    }
    pub fn can_undo(&self) -> bool {
        self.undo.iter().any(|v| v != &self.recipe)
    }
    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }
    pub fn checkpoint(&mut self) {
        if self.undo.back() != Some(&self.recipe) {
            if self.undo.len() == 64 {
                self.undo.pop_front();
            }
            self.undo.push_back(self.recipe.clone())
        }
        self.redo.clear()
    }
    pub fn undo(&mut self) {
        while let Some(r) = self.undo.pop_back() {
            if r != self.recipe {
                self.redo.push(std::mem::replace(&mut self.recipe, r));
                break;
            }
        }
    }
    pub fn redo(&mut self) {
        if let Some(r) = self.redo.pop() {
            self.undo.push_back(std::mem::replace(&mut self.recipe, r));
        }
    }
    pub fn preview_effect(&self, look: Look) -> Effect {
        let current = self.recipe.film.effect;
        if current.kind == look {
            current
        } else {
            Effect::new(look)
        }
    }
    pub fn use_look(&mut self) {
        if self.recipe.film.effect.kind != self.audition {
            self.checkpoint();
            self.recipe.film.effect = Effect::new(self.audition);
            self.locks &= (1 << N) - 1;
        }
        self.select(if self.audition == Look::Off {
            Panel::Light
        } else {
            Panel::Looks
        })
    }
    pub fn remix(&mut self, seed: u32) {
        if self.panel == Panel::Looks {
            let mask = 15 << N;
            if self.locks & mask != mask {
                self.checkpoint();
                self.recipe.film.effect.vary(seed, self.locks)
            }
            return;
        }
        if self.locks & ((1 << N) - 1) == (1 << N) - 1 {
            return;
        }
        self.checkpoint();
        self.recipe.film.vary(seed, self.locks);
        if self.locks & (1 << 9) == 0 {
            self.recipe.seed = seed;
        }
    }
    pub fn select(&mut self, p: Panel) {
        self.panel = p;
        self.focus = p.knobs().first().copied().unwrap_or(0);
    }
    pub fn title(&self, i: usize) -> &'static str {
        if i < N {
            film::LABELS[i]
        } else {
            self.recipe.film.effect.kind.controls()[i - N].label
        }
    }
    pub fn value(&self) -> String {
        if self.focus < N {
            film::value(self.focus, self.recipe.film.knobs[self.focus])
        } else {
            self.recipe.film.effect.value(self.focus - N)
        }
    }
    pub fn level(&self) -> (i16, i16, i16) {
        if self.panel == Panel::Frame {
            return (100, 400, self.recipe.crop.zoom as i16);
        }
        if self.focus < N {
            let (lo, hi) = range(self.focus);
            (lo, hi, self.recipe.film.knobs[self.focus])
        } else {
            let fx = self.recipe.film.effect;
            let p = fx.kind.controls()[self.focus - N];
            (p.low, p.high, fx.params[self.focus - N])
        }
    }
    pub fn normalize_panel(&mut self) {
        if self.panel == Panel::Looks && self.recipe.film.effect.kind == Look::Off {
            self.select(Panel::Light)
        }
    }
    pub fn locked(&self) -> bool {
        self.locks & (1 << self.focus) != 0
    }
    pub fn set(&mut self, v: i16) {
        if self.panel == Panel::Frame {
            self.recipe.crop.zoom = v.clamp(100, 400) as u16
        } else if self.focus >= N {
            let (a, b, _) = self.level();
            self.recipe.film.effect.params[self.focus - N] = v.clamp(a, b)
        } else {
            let (a, b) = range(self.focus);
            self.recipe.film.knobs[self.focus] = v.clamp(a, b);
        }
    }
    pub fn adjust(&mut self, part: f32) {
        let (a, b, _) = self.level();
        self.set(a + ((b - a) as f32 * part.clamp(0., 1.)).round() as i16);
    }
    pub fn zero(&mut self) {
        self.checkpoint();
        if self.panel == Panel::Frame {
            self.recipe.crop = Crop::default()
        } else if self.focus >= N {
            self.set(self.recipe.film.effect.kind.controls()[self.focus - N].start)
        } else {
            self.set(NEUTRAL[self.focus]);
        }
    }
    pub fn adjusted(&self, original: bool, edge: usize) -> Photo {
        let mut p = self.src.compose(self.recipe.crop, edge);
        if !original {
            self.recipe.film.sample(self.recipe.seed, &mut p)
        }
        p
    }
}
