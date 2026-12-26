mod intro;
mod photos;
use crate::{
    effects::Look,
    film::{self, Film, Mode},
    image::{Aspect, Crop, Photo},
    sound::Cue,
    store::{now_ms, Exposure, Finish, Frame, Id, Saved, Settings, Shot, Store},
    studio::{Panel, Studio},
    wrap::{Art, Design, Layer, Print},
};
pub use intro::{Intro, Tip};
use std::{
    collections::VecDeque,
    io,
    sync::Arc,
    thread::{self, JoinHandle},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Welcome,
    Camera,
    Settings,
    Guide,
    Films,
    Studio,
    Looks,
    Canister,
    Library,
    Viewer,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dialog {
    Name,
    CopyName,
    Replace,
    Forget,
    Discard,
    Trash,
    Erase,
    Info,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Section {
    All,
    Stars,
    Pairs,
    Trash,
}
impl Section {
    pub fn contains(self, s: &Shot) -> bool {
        if self == Self::Trash {
            s.trash
        } else {
            !s.trash
                && match self {
                    Self::Stars => s.favorite,
                    Self::Pairs => s.paired(),
                    _ => true,
                }
        }
    }
    pub const ALL: [Self; 4] = [Self::All, Self::Stars, Self::Pairs, Self::Trash];
    pub fn name(self) -> &'static str {
        match self {
            Self::All => "All",
            Self::Stars => "Favorites",
            Self::Pairs => "Pairs",
            Self::Trash => "Trash",
        }
    }
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CameraState {
    Starting,
    Prompt,
    Denied,
    Ready,
    Failed,
    Switching,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Action {
    Begin,
    Replay,
    TurnRoll(i32),
    TipNext,
    TipSkip,
    TipBody,
    Back,
    Dismiss,
    Confirm,
    Guide,
    SetMode(Mode),
    Shutter,
    CameraPreview,
    Quick,
    Zoom,
    Ratio,
    Timer,
    Flip,
    Retry,
    Settings,
    Library,
    Films,
    Grid,
    Haptics,
    Sounds,
    Motion,
    Finish,
    Texture,
    Quality,
    Pick(usize),
    Load,
    Maker,
    NewFilm,
    Forget,
    Reference,
    ShowLooks,
    Audition(Look),
    ApplyLook,
    Adjust,
    QuickAdjust,
    Strength,
    Remix,
    Lock,
    Undo,
    Redo,
    Reset,
    Select(Panel),
    Focus(usize),
    Rotate,
    Mirror,
    Compare,
    StudioPreview,
    DesignRoll,
    SaveFilm,
    SaveNew,
    SavePhoto,
    Title,
    Clear,
    NameRoll,
    ColorLayer(Layer),
    UseColor(u32),
    AutoInk,
    Paint(usize),
    Motif(Print),
    ShuffleArt,
    Section(Section),
    Open(Id),
    Photo,
    Favorite,
    Pair(bool),
    Edit,
    Info,
    Trash,
    Restore,
    Erase,
}
#[derive(Clone, Debug)]
pub struct Viewer {
    pub id: Id,
    pub shown: Arc<Photo>,
    pub other: Option<Arc<Photo>>,
    pub clean: bool,
    pub full: bool,
    pub crop: Crop,
}
pub struct App {
    pub store: Store,
    pub intro: Intro,
    pub settings: Settings,
    pub album: Vec<Shot>,
    pub stocks: Vec<Film>,
    pub stack: Vec<Page>,
    pub dialog: Option<Dialog>,
    pub name: String,
    pub camera: CameraState,
    pub frame: Option<Frame>,
    pub preview: Option<Arc<Photo>>,
    pub flip: bool,
    pub retry: bool,
    pub sensor_id: u32,
    pub timer: u8,
    pub due: Option<u64>,
    pub lens: Crop,
    pub zoom_at: Option<u64>,
    pub quick: bool,
    pub working: Film,
    pub picker: usize,
    pub picked: Film,
    pub studio: Option<Studio>,
    pub section: Section,
    pub reference: Option<Arc<Photo>>,
    pub view: Option<Viewer>,
    pub scroll: i32,
    pub reel: i32,
    thumbs: VecDeque<(Id, Option<Photo>)>,
    writer: Option<JoinHandle<io::Result<Saved>>>,
    photos: photos::Photos,
    pub dirty: bool,
    pub compare: bool,
    pub pressed: Option<Action>,
    pub pressed_at: u64,
    pub haptic: Option<&'static str>,
    pub sound: Option<Cue>,
    last_sound: Option<u64>,
    pub now: u64,
    pub changed: u64,
    pub flash: Option<u64>,
    pub toast: Option<(String, u64)>,
    pub tick_at: Option<u64>,
    pub remix_at: Option<u64>,
    pub reduced: bool,
    pub read_only: bool,
    pub settings_blocked: bool,
    seed: u32,
    save_at: Option<u64>,
    pub last_save: Option<Id>,
}
impl App {
    pub fn open(store: Store) -> Self {
        let settings = store.settings();
        let settings_blocked = settings.is_err();
        let mut settings = settings.unwrap_or_default();
        let album = store.album();
        let read_only = album.is_err();
        let album = album.unwrap_or_default();
        let stocks = film::stocks();
        let working = stocks
            .iter()
            .chain(&settings.custom)
            .nth(settings.active)
            .unwrap()
            .clone();
        let mut stack = vec![Page::Camera];
        settings.tips.welcomed |= !album.is_empty() || !settings.custom.is_empty();
        if !settings_blocked && !read_only && !settings.tips.welcomed {
            stack.push(Page::Welcome);
        }
        let mut a = Self {
            store,
            intro: Intro::new(&settings),
            settings,
            album,
            stocks,
            stack,
            dialog: None,
            name: String::new(),
            camera: CameraState::Starting,
            frame: None,
            preview: None,
            flip: false,
            retry: false,
            sensor_id: 0,
            timer: 0,
            due: None,
            lens: Crop::default(),
            zoom_at: None,
            quick: false,
            picker: 0,
            picked: working.clone(),
            working,
            studio: None,
            section: Section::All,
            reference: None,
            view: None,
            scroll: 0,
            reel: 0,
            thumbs: VecDeque::new(),
            writer: None,
            photos: photos::Photos::default(),
            dirty: true,
            compare: false,
            pressed: None,
            pressed_at: 0,
            haptic: None,
            sound: None,
            last_sound: None,
            now: 0,
            changed: 0,
            flash: None,
            toast: None,
            tick_at: None,
            remix_at: None,
            reduced: false,
            read_only,
            settings_blocked,
            seed: now_ms() as u32,
            save_at: None,
            last_save: None,
        };
        if read_only {
            a.notify("Library unavailable. Files preserved.")
        } else if settings_blocked {
            a.notify("Settings unreadable. Using defaults.")
        }
        a
    }
    pub fn page(&self) -> Page {
        *self.stack.last().unwrap()
    }
    pub fn motion(&self) -> bool {
        self.settings.motion && !self.reduced
    }
    pub fn keyboard(&self) -> bool {
        matches!(self.dialog, Some(Dialog::Name | Dialog::CopyName))
    }
    pub fn busy(&self) -> bool {
        self.writer.is_some()
    }
    pub fn next_seed(&mut self) -> u32 {
        self.seed = self.seed.wrapping_add(0x9e3779b9);
        film::hash(self.seed)
    }
    pub fn recipe(&self, index: usize) -> Option<&Film> {
        self.stocks.get(index).or_else(|| {
            self.settings
                .custom
                .get(index.checked_sub(self.stocks.len())?)
        })
    }
    pub fn total(&self) -> usize {
        self.stocks.len() + self.settings.custom.len()
    }
    pub fn choosing_reference(&self) -> bool {
        self.stack.ends_with(&[Page::Films, Page::Library])
            || self.stack.ends_with(&[Page::Studio, Page::Library])
    }
    pub fn sample_photo(&self, edge: usize) -> Option<Photo> {
        if let Some(pic) = &self.reference {
            Some(pic.compose(Crop::default(), edge))
        } else {
            self.preview
                .as_ref()
                .map(|image| image.compose(self.camera_crop(), edge))
        }
    }
    pub fn selecting_edit(&self) -> bool {
        self.page() == Page::Films && self.studio.is_some()
    }
    pub fn film_count(&self) -> usize {
        self.total() + usize::from(self.selecting_edit())
    }
    pub fn shot(&self, id: Id) -> Option<&Shot> {
        self.album.iter().find(|s| s.id == id)
    }
    pub fn current(&self) -> Option<&Shot> {
        self.shot(self.view.as_ref()?.id)
    }
    pub fn count(&self) -> usize {
        self.album
            .iter()
            .filter(|s| self.section.contains(s))
            .count()
    }
    pub fn visible(&self) -> impl Iterator<Item = &Shot> {
        self.album.iter().filter(|s| self.section.contains(s))
    }
    pub fn scroll_limit(&self) -> i32 {
        (self.count().div_ceil(3) as i32 * 236 - 1220).max(0)
    }
    pub fn shelf_range(&self) -> std::ops::Range<usize> {
        if self.picker < film::CLASSICS || self.picker == self.total() {
            0..film::CLASSICS
        } else if self.picker < self.stocks.len() {
            film::CLASSICS..self.stocks.len()
        } else {
            self.stocks.len()..self.total()
        }
    }
    pub fn reel_limit(&self) -> i32 {
        (self.shelf_range().len() as i32 * 202 - 648).max(0)
    }
    pub fn thumb(&self, id: Id) -> Option<&Photo> {
        self.thumbs.iter().find(|(i, _)| *i == id)?.1.as_ref()
    }
    pub fn cache_step(&mut self) -> bool {
        if self.loading() {
            return false;
        }
        if self.page() == Page::Camera {
            if let Some(s) = self.album.iter().find(|s| !s.trash).cloned() {
                if self.thumbs.iter().all(|(i, _)| *i != s.id) {
                    self.thumbs.push_front((s.id, self.store.thumb(&s).ok()));
                    self.thumbs.truncate(36);
                    self.dirty = true;
                    return true;
                }
            }
            return false;
        }
        if self.page() != Page::Library {
            return false;
        }
        let next = self
            .visible()
            .skip((self.scroll / 236) as usize * 3)
            .take(21)
            .find(|s| !self.thumbs.iter().any(|(i, _)| *i == s.id))
            .cloned();
        if let Some(s) = next {
            let img = self.store.thumb(&s).ok();
            self.thumbs.push_front((s.id, img));
            self.thumbs.truncate(36);
            self.dirty = true;
            true
        } else {
            false
        }
    }
    pub fn feed(&mut self, frame: Frame, image: Arc<Photo>) {
        if self.page() != Page::Camera {
            return;
        }
        if let Frame::Raw(s) = &frame {
            self.sensor_id = s.id
        }
        if self.preview.is_none() && self.intro.tip == Some(Tip::Canister) {
            self.intro.tip_at = self.now;
        }
        self.camera = CameraState::Ready;
        self.frame = Some(frame);
        self.preview = Some(image);
        self.dirty = true;
    }
    pub fn suspend(&mut self) {
        self.photos.cancel();
        if self.preview.is_some() {
            self.clear_pointer();
        }
        self.haptic = None;
        self.sound = None;
        self.last_sound = None;
        self.flash = None;
        self.compare = false;
        self.pressed = None;
        self.due = None;
        self.quick = false;
        self.flip = false;
        self.thumbs.clear();
        self.frame = None;
        self.preview = None;
        self.camera = CameraState::Starting;
        self.flush();
    }
    pub fn notify(&mut self, t: &str) {
        self.toast = Some((t.to_string(), self.now + 2200));
        self.dirty = true
    }
    pub fn pulse(&mut self, kind: &'static str) {
        if self.settings.haptics {
            self.haptic = Some(kind)
        }
    }
    // Coalesce rapid turns. Never hold a backlog of sounds or delay a shot.
    fn cue(&mut self, cue: Cue) {
        if !self.settings.sounds || self.sound == Some(Cue::Shutter) {
            return;
        }
        if cue == Cue::Detent
            && self
                .last_sound
                .is_some_and(|t| self.now.saturating_sub(t) < 85)
        {
            return;
        }
        self.last_sound = Some(self.now);
        self.sound = Some(cue);
    }
    pub fn remember(&mut self) {
        self.save_at = Some(self.now + 230)
    }
    pub fn flush(&mut self) {
        if self.save_at.take().is_some()
            && (self.settings_blocked || self.store.set(&self.settings).is_err())
        {
            self.notify("Couldn’t save settings")
        }
    }
    pub fn tick(&mut self, now: u64) {
        self.tick_frame(now, false)
    }
    /// Settings sync is deferred while a tab is moving. Timers, photo saves
    /// and lifecycle flushes never wait on an animation.
    pub fn tick_frame(&mut self, now: u64, switching: bool) {
        self.now = now;
        if self.preview.is_some() && now.saturating_sub(self.intro.tip_at) >= Intro::POINTER_MS {
            self.clear_pointer();
        }
        if self.toast.as_ref().is_some_and(|(_, t)| *t <= now) {
            self.toast = None;
            self.dirty = true
        }
        if !switching && self.save_at.is_some_and(|t| now >= t) {
            self.flush()
        }
        if self.writer.as_ref().is_some_and(|w| w.is_finished()) {
            self.finish_write()
        }
        self.poll_photo(false);
        if let Some(due) = self.due {
            if due <= now {
                self.due = None;
                if self.page() == Page::Camera && self.camera == CameraState::Ready {
                    self.capture()
                } else {
                    self.notify("No frame available")
                }
            } else {
                let n = (due - now).div_ceil(1000);
                if self.tick_at != Some(n) {
                    self.tick_at = Some(n);
                    self.pulse("tick");
                    self.dirty = true
                }
            }
        }
    }
    fn start(&mut self, job: Exposure) {
        if self.busy() {
            self.notify("Saving photo…");
            return;
        }
        if self.read_only {
            self.notify("Library unavailable");
            return;
        }
        let store = self.store.clone();
        let index = self.album.clone();
        let shutter = job.source.is_none();
        match thread::Builder::new()
            .name("uv-save".into())
            .spawn(move || store.develop(job, index))
        {
            Ok(w) => {
                self.writer = Some(w);
                if shutter {
                    self.flash = Some(self.now);
                    self.quick = false;
                    self.pulse("press");
                    self.cue(Cue::Shutter);
                } else {
                    self.pulse("commit");
                }
                self.dirty = true
            }
            Err(_) => self.notify("Can’t start save. Try again."),
        }
    }
    /// Drain outstanding work only at shutdown or when making a test capture.
    pub fn finish(&mut self) {
        self.finish_write();
        self.poll_photo(true);
    }
    fn finish_write(&mut self) {
        if let Some(w) = self.writer.take() {
            match w.join() {
                Ok(Ok(saved)) => {
                    let s = saved.shot;
                    let id = s.id;
                    let edit = s.source.is_some();
                    let pair = s.paired();
                    self.last_save = Some(id);
                    self.album.insert(0, s);
                    self.thumbs.push_front((id, Some(saved.thumb)));
                    self.thumbs.truncate(36);
                    if edit && self.page() == Page::Studio {
                        self.pop();
                        self.section = Section::All;
                        self.scroll = 0;
                        self.show(id);
                    }
                    if self.page() == Page::Camera || edit {
                        self.notify(if edit {
                            "Copy saved"
                        } else if pair {
                            "Saved both versions"
                        } else {
                            "Photo saved"
                        })
                    }
                }
                _ => {
                    self.notify("Couldn’t save. Check storage.");
                    self.pulse("error")
                }
            }
            self.dirty = true;
        }
    }
    fn capture(&mut self) {
        let Some(frame) = self
            .frame
            .clone()
            .filter(|_| self.camera == CameraState::Ready)
        else {
            self.notify("Camera isn’t ready");
            return;
        };
        let seed = self.next_seed();
        self.start(Exposure {
            frame,
            mode: self.settings.mode,
            film: self.working.clone(),
            seed,
            crop: self.camera_crop(),
            quality: self.settings.quality,
            source: None,
            time: now_ms(),
        });
    }
    fn save_copy(&mut self) {
        if let Some(s) = &self.studio {
            if s.editing() {
                self.start(Exposure {
                    frame: Frame::Rgb(s.src.clone()),
                    mode: Mode::Film,
                    film: s.recipe.film.clone(),
                    seed: s.recipe.seed,
                    crop: s.recipe.crop,
                    quality: self.settings.quality,
                    source: s.source,
                    time: now_ms(),
                })
            }
        }
    }
    fn push(&mut self, page: Page) {
        self.stack.push(page);
        self.page_changed();
    }
    fn page_changed(&mut self) {
        self.photos.cancel();
        self.first_visit();
        self.toast = None;
        self.changed = self.now;
        self.due = None;
        self.quick = false;
        self.dialog = None;
        self.compare = false;
        self.pressed = None;
        self.dirty = true;
    }
    fn pop(&mut self) {
        if self.stack.len() <= 1 {
            return;
        }
        match self.stack.pop().unwrap() {
            Page::Studio => self.studio = None,
            Page::Films => self.reference = None,
            Page::Viewer => self.view = None,
            Page::Library => self.thumbs.truncate(12),
            _ => {}
        }
        self.page_changed();
    }
    fn camera_home(&mut self) {
        while self.page() != Page::Camera {
            self.pop()
        }
    }
    fn set_mode(&mut self, m: Mode) {
        if self.settings.mode != m {
            self.settings.mode = m;
            self.cue(Cue::Detent);
            self.remember();
            self.quick = false;
        }
    }
    pub fn step_film(&mut self, d: i32) {
        let count = self.film_count() as i32;
        let i = if self.page() == Page::Films {
            self.picker
        } else {
            self.settings.active
        };
        let next = (i as i32 + d).rem_euclid(count) as usize;
        self.pick(next);
        if self.page() == Page::Camera {
            self.clear_pointer();
            self.load();
            if !self.settings.tips.shelf && !self.settings.tips.swipe {
                self.settings.tips.swipe = true;
                self.notify("Tap the canister to browse films");
            }
        } else if self.intro.tip == Some(Tip::Preview) {
            self.advance_tip();
        }
        self.dirty = true;
        self.pulse("tick");
    }
    fn pick(&mut self, i: usize) {
        if i >= self.film_count() {
            return;
        }
        self.picker = i;
        self.picked = self.recipe(i).cloned().unwrap_or_else(Film::clean);
        self.reel = if i == self.total() {
            0
        } else {
            ((i - self.shelf_range().start) as i32 * 202 - 228).clamp(0, self.reel_limit())
        };
    }
    fn films(&mut self) {
        self.push(Page::Films);
        if let Some(s) = &self.studio {
            let f = s.recipe.film.clone();
            let i = (0..self.total())
                .find(|&i| self.recipe(i).unwrap().code == f.code)
                .unwrap_or(self.total());
            self.pick(i);
            self.picked = f;
        } else {
            self.pick(self.settings.active);
            self.picked = self.working.clone()
        }
    }
    fn load(&mut self) {
        if let Some(s) = self.studio.as_mut() {
            s.checkpoint();
            s.recipe.film = self.picked.clone();
            s.normalize_panel();
            s.design = None;
            self.pop();
        } else {
            self.settings.active = self.picker;
            self.working = self.picked.clone();
            if self.settings.mode == Mode::Clean {
                self.set_mode(Mode::Film)
            }
            self.camera_home();
            self.cue(Cue::Canister);
            self.remember()
        }
    }
    fn maker(&mut self, new: bool) {
        self.close_tip();
        let Some(pic) = self.sample_photo(980) else {
            if self.album.iter().any(|s| !s.trash) {
                self.act(Action::Reference)
            } else {
                self.notify("Open the camera to preview a film")
            }
            return;
        };
        let src = Arc::new(pic);
        let mut s = Studio::new(
            src,
            None,
            if new {
                Film::clean()
            } else {
                self.picked.clone()
            },
            self.next_seed(),
        );
        if !new && s.recipe.film.effect.kind != Look::Off {
            s.select(Panel::Looks)
        }
        if !new && self.picker >= self.stocks.len() {
            s.original = Some(self.picker)
        }
        if new {
            let seed = self.next_seed();
            s.remix(seed);
            (s.recipe.film.paper, s.recipe.film.art) = Art::random(seed);
        }
        self.studio = Some(s);
        self.push(Page::Studio)
    }
    pub fn design(&self) -> Option<&Design> {
        self.studio.as_ref()?.design.as_ref()
    }
    pub fn design_mut(&mut self) -> Option<&mut Design> {
        self.studio.as_mut()?.design.as_mut()
    }
    fn design_roll(&mut self) {
        if self.page() != Page::Studio {
            return;
        }
        let hint = self.name_hint();
        let Some(s) = self.studio.as_mut() else {
            return;
        };
        let mut film = s.recipe.film.clone();
        if let Some(d) = &mut s.design {
            // Preserve the label while refreshing the mix.
            d.film.knobs = film.knobs;
            d.film.effect = film.effect;
        } else {
            if s.original.is_none() {
                film.name = hint;
                film.code = format!("U{:02}", self.settings.roll_number);
                if film.art.print == Print::Plain && s.recipe.film.code == "JPG" {
                    film.paper = 0xffbaa1ff;
                    film.art.print = Print::Bloom;
                }
            }
            s.design = Some(Design::new(film));
        }
        self.push(Page::Canister)
    }
    fn ask_name(&mut self, copy: bool) {
        let Some(d) = self.design() else { return };
        self.name = if copy || d.film.name == self.name_hint() {
            String::new()
        } else {
            d.film.name.clone()
        };
        self.dialog = Some(if copy { Dialog::CopyName } else { Dialog::Name })
    }
    fn apply_name(&mut self) {
        let name = if self.name.trim().is_empty() {
            self.name_hint()
        } else {
            self.name.trim().to_owned()
        };
        if let Some(d) = self.design_mut() {
            d.film.name = name
        }
        self.dialog = None
    }
    pub fn name_hint(&self) -> String {
        format!("Roll {:02}", self.settings.roll_number)
    }
    pub fn type_char(&mut self, c: char) {
        if self.keyboard() && self.name.chars().count() < 24 && !c.is_control() {
            self.name.push(c);
            self.dirty = true
        }
    }
    pub fn erase(&mut self) {
        self.name.pop();
        self.dirty = true
    }
    fn commit_settings(&mut self, s: Settings) -> bool {
        if self.settings_blocked || self.store.set(&s).is_err() {
            self.notify("Couldn’t save film");
            return false;
        }
        self.settings = s;
        self.save_at = None;
        true
    }
    fn save_film(&mut self, replace: bool) {
        let Some(s) = &self.studio else { return };
        let editing = s.editing();
        let mut settings = self.settings.clone();
        let Some(d) = &s.design else { return };
        let mut film = d.film.clone();
        if self.dialog == Some(Dialog::CopyName) {
            film.name = if self.name.trim().is_empty() {
                self.name_hint()
            } else {
                self.name.trim().to_owned()
            };
        }
        let target = s.original.filter(|_| replace);
        if self
            .stocks
            .iter()
            .chain(&settings.custom)
            .enumerate()
            .any(|(i, f)| Some(i) != target && f.name.to_lowercase() == film.name.to_lowercase())
            || film.name.eq_ignore_ascii_case("clean")
            || film.name.eq_ignore_ascii_case(Mode::Clean.label())
        {
            self.notify("Choose a different name");
            return;
        }
        let idx = if let Some(i) = target {
            let Some(old) = self.recipe(i) else { return };
            film.code = old.code.clone();
            if !film.validate() {
                self.notify("Check the film name");
                return;
            }
            settings.custom[i - self.stocks.len()] = film.clone();
            i
        } else {
            if settings.custom.len() >= 256 || settings.roll_number > 99999 {
                self.notify("Film shelf full");
                return;
            }
            film.code = format!("U{:02}", settings.roll_number);
            settings.roll_number += 1;
            if !film.validate() {
                self.notify("Check the film name");
                return;
            }
            settings.custom.push(film.clone());
            self.total()
        };
        if !editing {
            settings.active = idx;
            if settings.mode == Mode::Clean {
                settings.mode = Mode::Film
            }
        }
        if self.commit_settings(settings) {
            self.dialog = None;
            if !editing {
                self.working = film;
                self.camera_home()
            } else {
                self.pop();
                if let Some(s) = self.studio.as_mut() {
                    s.recipe.film = film;
                    s.design = None;
                }
            }
            if !editing {
                self.cue(Cue::Canister);
            }
            self.notify("Film saved");
            self.pulse("success");
        }
    }
    fn forget(&mut self) {
        if self.picker < self.stocks.len() || self.picker >= self.total() {
            return;
        }
        let mut settings = self.settings.clone();
        settings.custom.remove(self.picker - self.stocks.len());
        if settings.active == self.picker {
            settings.active = 0
        } else if settings.active > self.picker {
            settings.active -= 1
        }
        if self.commit_settings(settings) {
            self.working = self.recipe(self.settings.active).unwrap().clone();
            self.pick(self.settings.active);
            self.dialog = None;
            self.notify("Film removed");
        }
    }
    pub fn step_photo(&mut self, d: i32) {
        let Some(v) = self.view.as_ref() else { return };
        let pos = self.visible().position(|s| s.id == v.id);
        if let Some(pos) = pos {
            let id = self
                .visible()
                .nth((pos as i32 + d).max(0) as usize)
                .map(|s| s.id);
            if let Some(id) = id.filter(|&id| id != v.id) {
                self.show(id);
            }
        }
    }
    fn flag(&mut self, favorite: bool) {
        let Some(id) = self.view.as_ref().map(|v| v.id) else {
            return;
        };
        let mut list = self.album.clone();
        if let Some(row) = list.iter_mut().find(|s| s.id == id) {
            if favorite {
                row.favorite = !row.favorite
            } else {
                row.trash = !row.trash
            }
            let trash = row.trash;
            if self.store.index(&list).is_err() {
                self.notify("Change couldn’t be saved");
                return;
            }
            self.album = list;
            if !favorite {
                self.pop();
                self.scroll = self.scroll.min(self.scroll_limit());
                self.notify(if trash {
                    "Moved to trash"
                } else {
                    "Restored to library"
                })
            } else if self.section == Section::Stars {
                self.section = Section::All
            }
        }
    }
    fn purge(&mut self) {
        let Some(id) = self.view.as_ref().map(|v| v.id) else {
            return;
        };
        let result = self.store.purge(&mut self.album, id);
        if self.shot(id).is_none() {
            self.thumbs.retain(|(i, _)| *i != id);
            self.pop();
            self.scroll = self.scroll.min(self.scroll_limit());
        }
        self.notify(if result.is_ok() {
            "Photo deleted"
        } else {
            "Deletion incomplete"
        });
    }
}

impl App {
    pub fn act(&mut self, action: Action) {
        use Action::*;
        self.dirty = true;
        if self.page() == Page::Welcome {
            self.welcome_action(action);
            return;
        }
        if self.loading() {
            if matches!(action, Back | Dismiss) {
                self.photos.cancel();
                self.pulse("tick");
            }
            return;
        }
        if self.due.is_some() {
            self.due = None;
            self.notify("Timer canceled");
            return;
        }
        if self.busy()
            && (matches!(
                action,
                Shutter | Edit | Favorite | Erase | Restore | Trash | Confirm | SavePhoto
            ) || self.page() == Page::Studio)
        {
            self.notify("Saving photo…");
            return;
        }
        self.toast = None;
        if self.dialog.is_some()
            && !matches!(action, Confirm | Back | Dismiss | Clear | SaveNew | Title)
        {
            return;
        }
        if !matches!(action, Shutter | TipBody | Haptics) {
            self.pulse("tick");
        }
        if action != Retry {
            self.clear_pointer();
        }
        if self.intro.tip == Some(Tip::Remix)
            && !matches!(action, TipBody | Compare | StudioPreview)
        {
            self.close_tip()
        }
        match action {
            Begin | TurnRoll(_) | TipBody => {}
            TipSkip => self.close_tip(),
            TipNext => self.advance_tip(),
            Replay => self.replay_intro(),
            Back if self.dialog.is_some() => self.dialog = None,
            Back if self.quick => self.quick = false,
            Back if self.page() == Page::Studio
                && self.studio.as_ref().is_some_and(|s| s.changed()) =>
            {
                self.dialog = Some(Dialog::Discard)
            }
            Back if self.page() == Page::Viewer && self.view.as_ref().is_some_and(|v| v.full) => {
                let v = self.view.as_mut().unwrap();
                v.full = false;
                v.crop = Crop::default();
            }
            Back => self.pop(),
            Dismiss => self.dialog = None,
            Confirm => match self.dialog {
                Some(Dialog::Name) => self.apply_name(),
                Some(Dialog::CopyName) => self.save_film(false),
                Some(Dialog::Replace) => self.save_film(true),
                Some(Dialog::Forget) => self.forget(),
                Some(Dialog::Discard) => self.pop(),
                Some(Dialog::Trash) => self.flag(false),
                Some(Dialog::Erase) => self.purge(),
                _ => self.dialog = None,
            },
            Guide => self.push(Page::Guide),
            SetMode(m) => self.set_mode(m),
            Shutter => {
                if self.timer > 0 && self.camera == CameraState::Ready {
                    self.due = Some(self.now + self.timer as u64 * 1000);
                    self.tick_at = None;
                } else {
                    self.capture()
                }
            }
            CameraPreview | Quick => {
                if self.settings.mode == Mode::Clean {
                    self.notify("Choose Film or Both to adjust exposure")
                } else {
                    self.quick = !self.quick
                }
            }
            Zoom => {
                let next = match self.lens.zoom {
                    100 => 150,
                    150 => 200,
                    200 => 300,
                    _ => 100,
                };
                self.lens = Crop {
                    zoom: next,
                    ..Default::default()
                };
                self.zoom_at = Some(self.now);
            }
            Ratio if self.page() == Page::Studio => self.crop_next(),
            Ratio => {
                self.settings.aspect = self.settings.aspect.next();
                self.lens.center = [500; 2];
                self.remember()
            }
            Timer => {
                self.timer = match self.timer {
                    0 => 3,
                    3 => 10,
                    _ => 0,
                };
                self.notify(match self.timer {
                    3 => "3 second timer",
                    10 => "10 second timer",
                    _ => "Timer off",
                })
            }
            Flip if self.sensor_id == 0x5153 => self.notify("One camera in the emulator"),
            Flip if self.camera == CameraState::Ready => {
                self.flip = true;
                self.frame = None;
                self.preview = None;
                self.lens = Crop::default();
                self.camera = CameraState::Switching
            }
            Flip => self.notify("Camera unavailable"),
            Retry => self.retry = true,
            Settings => self.push(Page::Settings),
            Library | Reference => {
                self.section = crate::app::Section::All;
                self.scroll = 0;
                self.push(Page::Library)
            }
            Films => self.films(),
            Grid => {
                self.settings.grid = !self.settings.grid;
                self.remember()
            }
            Motion => {
                self.settings.motion = !self.settings.motion;
                self.remember()
            }
            Haptics => {
                self.settings.haptics = !self.settings.haptics;
                self.haptic = self.settings.haptics.then_some("tick");
                self.remember()
            }
            Sounds => {
                self.settings.sounds = !self.settings.sounds;
                self.sound = None;
                self.last_sound = None;
                self.cue(Cue::Detent);
                self.remember()
            }
            Finish => {
                use crate::store::Finish as F;
                self.settings.finish = if self.settings.finish == F::Pearl {
                    F::Graphite
                } else {
                    F::Pearl
                };
                self.remember()
            }
            Texture => {
                self.settings.texture = !self.settings.texture;
                self.remember()
            }
            Quality => {
                self.settings.quality = match self.settings.quality {
                    88 => 94,
                    94 => 98,
                    _ => 88,
                };
                self.remember()
            }
            Pick(i) => {
                if i != self.picker && i < self.film_count() {
                    self.cue(Cue::Detent);
                }
                self.pick(i);
                if self.intro.tip.is_some() {
                    self.advance_tip()
                }
            }
            Load => self.load(),
            Maker => self.maker(false),
            NewFilm => self.maker(true),
            ShowLooks => {
                if let Some(s) = &mut self.studio {
                    s.audition = s.recipe.film.effect.kind;
                    self.push(Page::Looks)
                }
            }
            Audition(look) => {
                if let Some(s) = &mut self.studio {
                    s.audition = look
                }
            }
            ApplyLook => {
                if let Some(s) = &mut self.studio {
                    s.use_look();
                    self.pop()
                }
            }
            Select(Panel::Looks)
                if self.studio.as_ref().is_some_and(|s| {
                    s.panel == Panel::Looks || s.recipe.film.effect.kind == Look::Off
                }) =>
            {
                self.act(ShowLooks)
            }
            Forget => self.dialog = Some(Dialog::Forget),
            SaveFilm if self.studio.as_ref().is_some_and(|s| s.original.is_some()) => {
                self.dialog = Some(Dialog::Replace)
            }
            SaveFilm => self.save_film(false),
            SaveNew => self.ask_name(true),
            DesignRoll => self.design_roll(),
            NameRoll => self.ask_name(false),
            ColorLayer(layer) => {
                if let Some(d) = self.design_mut() {
                    d.layer = layer
                }
            }
            UseColor(c) => {
                if let Some(d) = self.design_mut() {
                    d.paint(c)
                }
            }
            AutoInk => {
                if let Some(d) = self.design_mut() {
                    d.auto()
                }
            }
            Motif(kind) => {
                if let Some(d) = self.design_mut() {
                    d.film.art.print = kind
                }
            }
            ShuffleArt => {
                let seed = self.next_seed();
                if let Some(d) = self.design_mut() {
                    d.shuffle(seed);
                    self.remix_at = Some(self.now)
                }
            }
            Paint(_) => {}
            SavePhoto => self.save_copy(),
            Clear => self.name.clear(),
            Title => {}
            StudioPreview | Compare => {}
            Strength | Adjust | QuickAdjust => {}
            Remix => {
                let seed = self.next_seed();
                if let Some(s) = &mut self.studio {
                    s.remix(seed);
                    self.remix_at = Some(self.now);
                }
            }
            Lock | Undo | Redo | Reset | Select(_) | Focus(_) | Rotate | Mirror => {
                let Some(s) = self.studio.as_mut() else {
                    return;
                };
                match action {
                    Lock => s.locks ^= 1 << s.focus,
                    Undo => s.undo(),
                    Redo => s.redo(),
                    Reset => s.zero(),
                    Select(p) => s.select(p),
                    Focus(i) if i < film::N + 4 => {
                        s.focus = i;
                        if s.panel == Panel::Frame {
                            s.panel = Panel::Light
                        }
                    }
                    Rotate => {
                        s.checkpoint();
                        s.recipe.crop.turn()
                    }
                    Mirror => {
                        s.checkpoint();
                        s.recipe.crop.mirror = !s.recipe.crop.mirror;
                        s.recipe.crop.center[0] = 1000 - s.recipe.crop.center[0];
                    }
                    _ => {}
                }
                s.normalize_panel();
            }
            Section(s) => {
                self.section = s;
                self.scroll = 0
            }
            Open(id) if self.choosing_reference() => self.choose_reference(id),
            Open(id) => self.show(id),
            Photo => {
                if let Some(v) = &mut self.view {
                    v.full = !v.full;
                    if !v.full {
                        v.crop = Crop::default()
                    }
                }
            }
            Favorite => self.flag(true),
            Pair(c) => self.pair(c),
            Edit => self.edit(),
            Info => self.dialog = Some(Dialog::Info),
            Trash => self.dialog = Some(Dialog::Trash),
            Restore => self.flag(false),
            Erase => self.dialog = Some(Dialog::Erase),
        }
    }
    pub fn crop_next(&mut self) {
        if let Some(s) = &mut self.studio {
            s.checkpoint();
            s.recipe.crop.aspect = s.recipe.crop.aspect.next();
            self.dirty = true
        }
    }
    pub fn output_size(&self) -> Option<(usize, usize)> {
        let (width, height) = match self.frame.as_ref()? {
            Frame::Raw(s) => (s.height, s.width),
            Frame::Rgb(im) => (im.w, im.h),
        };
        let (_, _, w, h) = self.camera_crop().rect(width, height);
        Some((w, h))
    }
    pub fn camera_crop(&self) -> Crop {
        Crop {
            aspect: self.settings.aspect,
            ..self.lens
        }
    }
    pub fn aspect(&self) -> Aspect {
        self.settings.aspect
    }
    pub fn finished(&self) -> Finish {
        self.settings.finish
    }
}
