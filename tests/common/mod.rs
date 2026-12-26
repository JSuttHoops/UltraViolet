use std::{
    fs,
    sync::atomic::{AtomicUsize, Ordering},
};
use ultraviolet::{
    image::Photo,
    store::{self, Store},
};
static INDEX: AtomicUsize = AtomicUsize::new(0);
pub struct Temp(pub Store);
impl std::ops::Deref for Temp {
    type Target = Store;
    fn deref(&self) -> &Store {
        &self.0
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0 .0).unwrap()
    }
}
pub fn temp() -> Temp {
    let dir = std::env::temp_dir().join(format!(
        "uv-{}-{}-{}",
        store::now_ms(),
        std::process::id(),
        INDEX.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir(&dir).unwrap();
    Temp(Store(dir))
}
pub fn chart() -> Photo {
    let mut im = Photo::new(120, 160);
    for (i, p) in im.rgb.as_chunks_mut::<3>().0.iter_mut().enumerate() {
        p.copy_from_slice(&[(i % 120 * 2) as u8, (i / 120) as u8, 108]);
    }
    im
}
