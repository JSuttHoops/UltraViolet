//! One decode at a time. Canceling or leaving the page invalidates the
//! result immediately, even if the system is still reading a large JPEG.
use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Purpose {
    View,
    Reference,
    Compare(bool),
    Edit,
}

#[derive(Default)]
pub(super) struct Photos {
    wanted: Option<(Id, Purpose)>,
    worker: Option<JoinHandle<io::Result<Photo>>>,
    active: Option<(Id, Purpose)>,
    since: u64,
    visible: bool,
}
impl Photos {
    pub(super) fn cancel(&mut self) {
        self.wanted = None;
        self.visible = false;
    }
}
impl App {
    pub fn loading(&self) -> bool {
        self.photos.wanted.is_some()
    }

    pub fn loading_badge(&self) -> Option<Id> {
        self.photos
            .wanted
            .filter(|_| self.photos.visible)
            .map(|(id, _)| id)
    }

    fn request_photo(&mut self, id: Id, kind: Purpose) {
        self.photos.wanted = Some((id, kind));
        self.photos.since = self.now;
        self.photos.visible = false;
        self.dirty = true;
        self.poll_photo(false);
    }

    pub(super) fn poll_photo(&mut self, wait: bool) {
        if self.loading()
            && !self.photos.visible
            && self.now.saturating_sub(self.photos.since) >= 160
        {
            self.photos.visible = true;
            self.dirty = true;
        }
        loop {
            if let Some(job) = self.photos.worker.as_ref() {
                if !wait && !job.is_finished() {
                    return;
                }
                let finished = self.photos.active.take();
                let result = self.photos.worker.take().unwrap().join();
                if finished == self.photos.wanted {
                    let Some((id, kind)) = finished else { return };
                    self.photos.cancel();
                    self.dirty = true;
                    match result {
                        Ok(Ok(photo)) => self.receive_photo(id, kind, Arc::new(photo)),
                        _ => self.notify(match kind {
                            Purpose::Edit => "Unprocessed photo unavailable",
                            Purpose::Compare(_) => "Other version unavailable",
                            _ => "Photo unavailable",
                        }),
                    }
                    return;
                }
            }

            let Some((id, kind)) = self.photos.wanted else {
                return;
            };
            let Some(shot) = self.shot(id).cloned() else {
                self.photos.cancel();
                self.notify("Photo unavailable");
                return;
            };
            let clean = match kind {
                Purpose::View => false,
                Purpose::Compare(c) => c,
                Purpose::Reference | Purpose::Edit => shot.paired(),
            };
            // Only the viewer and the editor need full-resolution pixels.
            let edge = if kind == Purpose::Reference { 980 } else { 0 };
            let store = self.store.clone();
            match thread::Builder::new()
                .name("uv-read".into())
                .spawn(move || store.read_photo(&shot, clean, edge))
            {
                Ok(handle) => {
                    self.photos.active = Some((id, kind));
                    self.photos.worker = Some(handle);
                }
                Err(_) => {
                    self.photos.cancel();
                    self.notify("Couldn’t open photo. Try again.");
                    return;
                }
            }
            if !wait {
                return;
            }
        }
    }

    fn receive_photo(&mut self, id: Id, kind: Purpose, img: Arc<Photo>) {
        match kind {
            Purpose::Reference if self.choosing_reference() => {
                self.reference = Some(img.clone());
                if let Some(s) = self.studio.as_mut() {
                    s.src = img;
                }
                self.pop();
            }
            Purpose::View if matches!(self.page(), Page::Library | Page::Viewer) => {
                self.view = Some(Viewer {
                    id,
                    shown: img,
                    other: None,
                    clean: false,
                    full: false,
                    crop: Crop::default(),
                });
                if self.page() != Page::Viewer {
                    self.push(Page::Viewer)
                }
            }
            Purpose::Compare(clean) => {
                if let Some(v) = self
                    .view
                    .as_mut()
                    .filter(|v| v.id == id && v.clean != clean)
                {
                    v.other = Some(std::mem::replace(&mut v.shown, img));
                    v.clean = clean;
                    self.dirty = true;
                }
            }
            Purpose::Edit if self.page() == Page::Viewer => {
                if let Some(v) = self.view.as_mut().filter(|v| v.id == id && !v.clean) {
                    v.other = Some(img);
                    self.edit();
                }
            }
            _ => {}
        }
    }

    pub(super) fn choose_reference(&mut self, id: Id) {
        if self.shot(id).is_some_and(|s| !s.trash) {
            self.request_photo(id, Purpose::Reference)
        }
    }
    pub(super) fn show(&mut self, id: Id) {
        self.request_photo(id, Purpose::View);
    }

    pub fn pair(&mut self, clean: bool) {
        let Some(v) = self.view.as_ref() else { return };
        if v.clean == clean {
            // A hold-to-compare may finish before the second JPEG arrives.
            if matches!(self.photos.wanted, Some((_, Purpose::Compare(_)))) {
                self.photos.cancel();
                self.dirty = true;
            }
            return;
        }
        if !self.current().is_some_and(|s| s.paired()) {
            return;
        }
        if let Some(img) = v.other.clone() {
            self.receive_photo(v.id, Purpose::Compare(clean), img)
        } else {
            self.request_photo(v.id, Purpose::Compare(clean))
        }
    }

    pub(super) fn edit(&mut self) {
        let Some(shot) = self.current().cloned().filter(|s| !s.trash) else {
            return;
        };
        let v = self.view.as_ref().unwrap();
        let (src, film) = if shot.paired() && !v.clean {
            let Some(img) = v.other.clone() else {
                self.request_photo(shot.id, Purpose::Edit);
                return;
            };
            (img, shot.film)
        } else {
            (v.shown.clone(), Film::clean())
        };
        self.studio = Some(Studio::new(src, Some(shot.id), film, shot.seed));
        self.push(Page::Studio);
    }
}
