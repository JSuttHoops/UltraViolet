//! Local-only photo roll. The index is the commit point for a capture. A
//! short intent record lets a re-launch finish a pair after a power loss.
use crate::{
    film::{Film, Mode},
    image::{Aspect, Crop, Photo},
    sensor::Sensor,
};
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use std::{
    fs::{self, File},
    io::{self, Read, Write},
    path::{Path, PathBuf},
    sync::Arc,
    time::{SystemTime, UNIX_EPOCH},
};

pub fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Finish {
    #[default]
    Graphite,
    Pearl,
}
/// Completion is local. Older settings predate the welcome screen, so an
/// upgrade keeps the camera as the first screen and still offers new tips.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct Tips {
    pub welcomed: bool,
    pub shelf: bool,
    pub studio: bool,
    pub swipe: bool,
}
impl Tips {
    pub fn returning() -> Self {
        Self {
            welcomed: true,
            ..Self::default()
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Settings {
    #[serde(default = "Tips::returning")]
    pub tips: Tips,
    pub mode: Mode,
    pub active: usize,
    pub active_code: Option<String>,
    pub custom: Vec<Film>,
    pub finish: Finish,
    pub texture: bool,
    pub grid: bool,
    pub quality: u8,
    pub aspect: Aspect,
    pub haptics: bool,
    pub sounds: bool,
    pub motion: bool,
    pub icon_set: bool,
    pub roll_number: u32,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            tips: Tips::default(),
            mode: Mode::Film,
            active: 0,
            active_code: None,
            custom: vec![],
            finish: Finish::Graphite,
            texture: true,
            grid: false,
            quality: 94,
            aspect: Aspect::Sensor,
            haptics: true,
            sounds: true,
            motion: true,
            icon_set: false,
            roll_number: 1,
        }
    }
}

pub type Id = u64;
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Shot {
    pub id: Id,
    pub time: u64,
    pub mode: Mode,
    pub film: Film,
    pub seed: u32,
    pub quality: u8,
    pub width: usize,
    pub height: usize,
    pub bytes: usize,
    pub clean_bytes: usize,
    pub source: Option<Id>,
    pub favorite: bool,
    pub trash: bool,
}
impl Shot {
    pub fn paired(&self) -> bool {
        self.mode == Mode::Both
    }
    pub fn label(&self) -> &str {
        if self.mode == Mode::Clean {
            self.mode.label()
        } else if self.source.is_some() && self.film.code == "JPG" {
            "Edited copy"
        } else {
            &self.film.name
        }
    }
    pub fn file(&self, clean: bool) -> String {
        file(
            self.id,
            if clean && self.paired() {
                "clean.jpg"
            } else {
                "jpg"
            },
        )
    }
    pub fn date(&self) -> String {
        chrono::DateTime::from_timestamp_millis(self.time as i64)
            .filter(|_| self.time > 946_684_800_000)
            .map(|t| t.format("%b %-d, %Y  %H:%M UTC").to_string())
            .unwrap_or_else(|| format!("Frame {}", self.id))
    }
}

#[derive(Clone)]
pub enum Frame {
    Raw(Arc<Sensor>),
    Rgb(Arc<Photo>),
}
impl Frame {
    pub fn ready(&self) -> io::Result<Arc<Photo>> {
        match self {
            Self::Raw(s) => s.render(false).map(Arc::new),
            Self::Rgb(im) => Ok(im.clone()),
        }
    }
}

#[derive(Clone)]
pub struct Exposure {
    pub frame: Frame,
    pub mode: Mode,
    pub film: Film,
    pub seed: u32,
    pub crop: Crop,
    pub quality: u8,
    pub source: Option<Id>,
    pub time: u64,
}
pub struct Saved {
    pub shot: Shot,
    pub thumb: Photo,
}
pub fn file(id: Id, ext: &str) -> String {
    format!("{id:016x}.{ext}")
}
#[derive(Clone, Debug)]
pub struct Store(pub PathBuf);
const CATALOG: &str = "album.json";
const PENDING: &str = "pending.json";
const LIMIT: usize = 16 << 20;
fn read(path: &Path, cap: usize) -> io::Result<Vec<u8>> {
    let f = File::open(path)?;
    let mut bytes = Vec::new();
    f.take(cap as u64 + 1).read_to_end(&mut bytes)?;
    if bytes.len() > cap {
        return Err(io::Error::other("File too large"));
    }
    Ok(bytes)
}
fn atomic(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let mut name = path.as_os_str().to_owned();
    name.push(".new");
    let temp = PathBuf::from(name);
    let result = (|| {
        let mut f = File::create(&temp)?;
        f.write_all(bytes)?;
        f.sync_all()?;
        drop(f);
        fs::rename(&temp, path)
    })();
    if result.is_err() {
        let _ = fs::remove_file(temp);
    }
    result
}
fn remove(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        other => other,
    }
}
impl Store {
    pub fn path(&self, key: &str) -> PathBuf {
        self.0.join(format!("ultraviolet.{key}"))
    }
    fn load<T: DeserializeOwned>(&self, key: &str) -> io::Result<Option<T>> {
        match read(&self.path(key), LIMIT) {
            Ok(bytes) => Ok(Some(serde_json::from_slice(&bytes)?)),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(e),
        }
    }
    fn save<T: Serialize + ?Sized>(&self, key: &str, value: &T) -> io::Result<()> {
        let bytes = serde_json::to_vec(value)?;
        if bytes.len() > LIMIT {
            return Err(io::Error::other("Library index full"));
        }
        atomic(&self.path(key), &bytes)
    }
    pub fn settings(&self) -> io::Result<Settings> {
        let mut s = self.load::<Settings>("settings.json")?.unwrap_or_default();
        if s.custom.iter().any(|f| !f.validate()) {
            return Err(io::Error::other("Invalid recipe"));
        }
        s.quality = match s.quality {
            88 | 94 | 98 => s.quality,
            _ => 94,
        };
        // Older catalogs numbered custom rolls directly after eight classics.
        // Newer builds persist a stable code so new stocks can be added safely.
        let stocks = crate::film::stocks();
        s.active = if let Some(code) = s.active_code.take() {
            stocks
                .iter()
                .chain(&s.custom)
                .position(|f| f.code == code)
                .unwrap_or_default()
        } else if s.active >= crate::film::CLASSICS {
            let old = s.active - crate::film::CLASSICS;
            if old < s.custom.len() {
                stocks.len() + old
            } else {
                0
            }
        } else {
            s.active
        };
        Ok(s)
    }
    pub fn set(&self, s: &Settings) -> io::Result<()> {
        let mut saved = s.clone();
        saved.active_code = crate::film::stocks()
            .iter()
            .chain(&s.custom)
            .nth(s.active)
            .map(|f| f.code.clone());
        self.save("settings.json", &saved)
    }
    pub fn index(&self, shots: &[Shot]) -> io::Result<()> {
        self.save(CATALOG, shots)
    }
    fn complete(&self, s: &Shot) -> bool {
        let ok = |clean, len| {
            fs::metadata(self.path(&s.file(clean)))
                .is_ok_and(|m| m.len() as usize == len && len > 0)
        };
        ok(false, s.bytes) && (!s.paired() || ok(true, s.clean_bytes))
    }
    pub fn album(&self) -> io::Result<Vec<Shot>> {
        let mut album: Vec<Shot> = self.load(CATALOG)?.unwrap_or_default();
        if album.iter().any(|s| !s.film.validate()) || album.windows(2).any(|p| p[0].id <= p[1].id)
        {
            return Err(io::Error::other("Invalid catalog"));
        }
        if let Some(s) = self.load::<Shot>(PENDING)? {
            if !album.iter().any(|p| p.id == s.id) {
                if self.complete(&s) && s.film.validate() {
                    album.insert(0, s);
                    self.index(&album)?;
                } else {
                    self.discard_files(s.id)?;
                }
            }
            remove(&self.path(PENDING))?;
        }
        if let Some(id) = self.load::<Id>("purge.json")? {
            if !album.iter().any(|s| s.id == id) {
                self.discard_files(id)?;
            }
            remove(&self.path("purge.json"))?;
        }
        Ok(album)
    }
    pub fn photo(&self, s: &Shot, clean: bool) -> io::Result<Photo> {
        self.read_photo(s, clean, 0)
    }
    pub(crate) fn read_photo(&self, s: &Shot, clean: bool, edge: u16) -> io::Result<Photo> {
        Photo::decode(&read(&self.path(&s.file(clean)), LIMIT)?, edge)
    }
    pub fn thumb(&self, s: &Shot) -> io::Result<Photo> {
        let at = self.path(&file(s.id, "th.jpg"));
        if let Ok(p) = read(&at, 1 << 20).and_then(|bytes| Photo::decode(&bytes, 280)) {
            return Ok(p);
        }
        let img = Photo::decode(&read(&self.path(&s.file(false)), LIMIT)?, 512)?;
        let thumb = img.compose(
            Crop {
                aspect: Aspect::Square,
                ..Default::default()
            },
            252,
        );
        let _ = atomic(&at, &thumb.jpeg(85)?);
        Ok(thumb)
    }
    fn discard_files(&self, id: Id) -> io::Result<()> {
        for ext in ["th.jpg", "clean.jpg", "jpg"] {
            let path = self.path(&file(id, ext));
            remove(&path)?;
            remove(&self.path(&file(id, &format!("{ext}.new"))))?;
        }
        Ok(())
    }
    pub fn purge(&self, album: &mut Vec<Shot>, id: Id) -> io::Result<()> {
        if !album.iter().any(|s| s.id == id && s.trash) {
            return Err(io::Error::other("Move to trash first"));
        }
        let updated: Vec<_> = album.iter().filter(|s| s.id != id).cloned().collect();
        self.save("purge.json", &id)?;
        if let Err(e) = self.index(&updated) {
            let _ = remove(&self.path("purge.json"));
            return Err(e);
        }
        *album = updated;
        self.discard_files(id)?;
        remove(&self.path("purge.json"))
    }

    /// Called by one writer. The compositor and encoder never receive
    /// overlays from the UI. Both outputs originate in this one RGB frame.
    pub fn develop(&self, job: Exposure, mut album: Vec<Shot>) -> io::Result<Saved> {
        if !job.film.validate() || self.path(PENDING).try_exists()? {
            return Err(io::Error::other("Unable to begin capture"));
        }
        let mut id = job
            .time
            .max(album.first().map_or(1, |s| s.id.saturating_add(1)));
        while self.path(&file(id, "jpg")).try_exists()?
            || self.path(&file(id, "clean.jpg")).try_exists()?
        {
            id = id
                .checked_add(1)
                .ok_or_else(|| io::Error::other("Photo id exhausted"))?;
        }
        let base = job.frame.ready()?;
        let mut composed = base.compose(job.crop, usize::MAX);
        let clean = if job.mode == Mode::Both {
            composed.jpeg(job.quality)?
        } else {
            vec![]
        };
        let film = if job.mode == Mode::Clean {
            Film::clean()
        } else {
            job.film.sample(job.seed, &mut composed);
            job.film
        };
        let main = composed.jpeg(job.quality)?;
        if main.len() > LIMIT || clean.len() > LIMIT {
            return Err(io::Error::other("Photo too large"));
        }
        let thumb = composed.compose(
            Crop {
                aspect: Aspect::Square,
                ..Default::default()
            },
            252,
        );
        let shot = Shot {
            id,
            time: job.time,
            mode: job.mode,
            film,
            seed: job.seed,
            quality: job.quality,
            width: composed.w,
            height: composed.h,
            bytes: main.len(),
            clean_bytes: clean.len(),
            source: job.source,
            favorite: false,
            trash: false,
        };
        self.save(PENDING, &shot)?;
        let save = (|| {
            if shot.paired() {
                atomic(&self.path(&shot.file(true)), &clean)?;
            }
            atomic(&self.path(&shot.file(false)), &main)?;
            atomic(&self.path(&file(id, "th.jpg")), &thumb.jpeg(85)?)?;
            album.insert(0, shot.clone());
            self.index(&album)
        })();
        if let Err(e) = save {
            if self.discard_files(id).is_ok() {
                let _ = remove(&self.path(PENDING));
            }
            return Err(e);
        }
        let _ = remove(&self.path(PENDING));
        Ok(Saved { shot, thumb })
    }
}
