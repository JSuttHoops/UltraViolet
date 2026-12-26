//! The only VioletOS-specific adapter. Camera descriptors are scoped to the
//! visible finder. A backgrounded app keeps neither an open camera nor a
//! captured sensor frame. A pending file commit may finish independently.
use std::{
    fs::{File, OpenOptions},
    io::{self, Read, Write},
    os::unix::fs::OpenOptionsExt,
    sync::{mpsc::RecvTimeoutError, Arc},
    time::{Duration, Instant},
};
use ultraviolet::{
    app::{Action as A, App, CameraState as State, Page},
    mark,
    sensor::Sensor,
    store::{Frame, Store},
    touch::Touch,
    ui::Ui,
    zoom::Zoom,
};
use violet::{
    canvas::Rect,
    device::*,
    keyboard::{self, Key, Keyboard},
    Fonts, Screen,
};

// Reuse small allocations for font outlines, JPEG rows and preview buffers
// within the app. The standard musl heap is costly on the VioletOS runtime.
#[cfg(target_env = "musl")]
#[global_allocator]
static HEAP: dlmalloc::GlobalDlmalloc = dlmalloc::GlobalDlmalloc;

struct Entry {
    keyboard: Keyboard,
    fonts: Fonts,
    caught: bool,
}
impl Entry {
    fn new(motion: bool, copy: bool) -> Self {
        let mut keyboard =
            Keyboard::with_action(if copy { "save" } else { "done" }).without_emoji();
        keyboard.exact = true;
        if motion {
            keyboard.show()
        }
        Self {
            keyboard,
            fonts: Fonts::load(),
            caught: false,
        }
    }
    fn apply(&mut self, app: &mut App, keys: Vec<Key>) {
        for k in keys {
            match k {
                Key::Go => {
                    app.act(A::Confirm);
                    break;
                }
                Key::Back => app.erase(),
                Key::BackWord => {
                    let n = app
                        .name
                        .trim_end()
                        .rsplit_once(char::is_whitespace)
                        .map_or(0, |(prefix, _)| prefix.len());
                    app.name.truncate(n);
                    app.dirty = true
                }
                k => {
                    let mut addition = String::new();
                    if self.keyboard.press(k, &mut addition, 12) {
                        for c in addition.chars() {
                            app.type_char(c)
                        }
                    }
                }
            }
        }
    }
    fn event(&mut self, app: &mut App, e: Event) -> bool {
        if e.kind == TOUCH_DOWN {
            self.caught = e.y >= (self.keyboard.top() * violet::faceplate::SCALE) as i32
        }
        if self.caught && matches!(e.kind, TOUCH_DOWN | TOUCH_MOVE | TOUCH_UP) {
            if e.kind == TOUCH_UP {
                self.caught = false
            }
            let keys = self.keyboard.touch(e.kind, e.x, e.y, &app.name);
            self.apply(app, keys);
            app.dirty = true;
            true
        } else if let Some(key) = keyboard::from_event(&e) {
            self.apply(app, vec![key]);
            true
        } else {
            false
        }
    }
}

/// The usual SDK Camera::next waits for another frame. Open the same
/// endpoint nonblocking so a sleeping sensor never owns the UI thread.
struct Camera {
    file: File,
    buf: Vec<u8>,
}
impl Camera {
    fn open() -> io::Result<Self> {
        let file = OpenOptions::new()
            .read(true)
            .custom_flags(libc::O_NONBLOCK)
            .open("/dev/violet/camera")?;
        Ok(Self {
            file,
            buf: vec![0; 32 + 4096 * 1024],
        })
    }
    fn next(&mut self) -> io::Result<Option<Sensor>> {
        let n = self.file.read(&mut self.buf)?;
        Sensor::packet(&self.buf[..n])
    }
}
#[derive(Default)]
struct Finder {
    device: Option<Camera>,
    next: u64,
    ready_by: u64,
    old: Option<u32>,
}
impl Finder {
    fn close(&mut self) {
        self.device = None;
        self.next = 0;
        self.old = None;
    }
    fn fail(&mut self, app: &mut App) {
        self.close();
        app.frame = None;
        app.preview = None;
        app.camera = State::Failed;
        app.dirty = true;
    }
    fn dropped(&mut self, a: &mut App) {
        if a.now <= self.ready_by {
            return;
        }
        if a.camera == State::Ready {
            // Releasing the descriptor stops a silent stream. Give the
            // service an idle poll before a single fresh open. Never save
            // the last frame once it has gone stale.
            self.close();
            a.frame = None;
            a.preview = None;
            a.camera = State::Starting;
            self.next = a.now + 125;
            a.dirty = true;
            violet::log("UltraViolet resuming camera");
        } else {
            self.fail(a)
        }
    }
    fn poll(&mut self, a: &mut App) {
        let now = a.now;
        if a.page() != Page::Camera {
            self.close();
            a.frame = None;
            // The shelf can hold a still preview. Re-open a fresh live
            // stream before the next shutter is enabled.
            if !a.stack.contains(&Page::Films) {
                a.preview = None
            }
            if matches!(a.camera, State::Ready | State::Switching) {
                a.camera = State::Starting
            }
            return;
        }
        if a.retry {
            self.close();
            a.camera = State::Starting;
            a.retry = false;
        }
        if a.flip {
            a.flip = false;
            let reply = violet::sys("camera flip");
            if reply == "0" || reply == "1" {
                self.old = Some(a.sensor_id);
                self.ready_by = now + 6000;
                self.next = now + 90
            } else {
                a.camera = State::Starting;
                a.notify("Switch unavailable")
            }
        }
        if now < self.next {
            return;
        }
        if self.device.is_none() {
            if matches!(a.camera, State::Denied | State::Failed) {
                return;
            }
            self.next = now + 180;
            match violet::sys("consent camera").as_str() {
                "allow" => match Camera::open() {
                    Ok(cam) => {
                        self.device = Some(cam);
                        a.preview = None;
                        a.camera = State::Starting;
                        a.dirty = true;
                        self.ready_by = now + 8500;
                        self.next = now;
                    }
                    Err(_) => self.fail(a),
                },
                "deny" => {
                    a.frame = None;
                    a.preview = None;
                    a.camera = State::Denied;
                    a.dirty = true
                }
                _ => {
                    if a.camera != State::Prompt {
                        a.frame = None;
                        a.preview = None;
                        a.camera = State::Prompt;
                        a.dirty = true
                    }
                }
            }
            return;
        }
        self.next = now + 15;
        let c = self.device.as_mut().unwrap();
        let raw = match c.next() {
            Ok(Some(f)) => f,
            Ok(None) => {
                self.dropped(a);
                return;
            }
            Err(e)
                if matches!(
                    e.kind(),
                    io::ErrorKind::WouldBlock | io::ErrorKind::Interrupted
                ) =>
            {
                self.dropped(a);
                return;
            }
            Err(_) => {
                self.fail(a);
                return;
            }
        };
        if self.old == Some(raw.id) {
            self.dropped(a);
            return;
        }
        self.old = None;
        match raw.render(a.lens.zoom < 150) {
            Ok(img) => {
                self.next = now + 39;
                self.ready_by = now + 920;
                if a.camera != State::Ready {
                    violet::log("UltraViolet finder ready")
                }
                a.feed(Frame::Raw(Arc::new(raw)), Arc::new(img))
            }
            Err(_) => self.fail(a),
        }
    }
}
fn launch_mark(a: &mut App) {
    use violet::faceplate::look;
    let s = look::read();
    a.reduced = s.is("reduce", "on");
    if a.settings_blocked || a.settings.icon_set {
        return;
    }
    if s.own_icons.iter().any(|(id, _)| id == "ultraviolet")
        || (s.own_icons.len() < look::OWN_ICONS
            && look::set_own_icon("ultraviolet", Some(mark::IRIS)))
    {
        a.settings.icon_set = true;
        a.remember();
    }
}

fn feedback(a: &mut App) {
    if let Some(pulse) = a.haptic.take() {
        violet::haptic(pulse);
    }
    if let Some(cue) = a.sound.take() {
        // Short stereo bursts, pre-rendered at the OS rate. Queue once and
        // release the speaker. If unavailable or full, skip the sound.
        if let Ok(mut output) = OpenOptions::new()
            .write(true)
            .custom_flags(libc::O_NONBLOCK)
            .open("/dev/violet/audio")
        {
            let _ = output.write_all(cue.pcm());
        }
    }
}

pub fn run() -> io::Result<()> {
    let mut screen = Screen::open()?;
    let events = violet::events()?;
    let mut pinch = Pinch::new();
    let mut zoom: Option<Zoom> = None;
    let mut suppress = false;
    let _ = violet::enable_multitouch();
    let mut canvas = screen.canvas();
    canvas.fill(canvas.bounds(), 0xff151517);
    for (row, line) in mark::IRIS.iter().enumerate() {
        for col in 0..16 {
            if line & (1 << col) != 0 {
                let x = 280 + 10 * col;
                let y = 720 + 10 * row as i32;
                canvas.fill(Rect::new(x, y, x + 8, y + 8), 0xffc7acff);
            }
        }
    }
    screen.show_all(&canvas);
    let mut a = App::open(Store("/data".into()));
    a.reduced = violet::faceplate::look::read().is("reduce", "on");
    let mut ui = Ui::new();
    let mut touch = Touch::default();
    let mut finder = Finder::default();
    let mut active = true;
    let mut key: Option<Entry> = None;
    let mut input = None;
    let start = Instant::now();
    let mut first = true;
    let mut last_moving = false;
    let mut had_camera = false;
    let mut prepare_intro = true;
    loop {
        let now = start.elapsed().as_millis() as u64;
        let mut interacted = false;
        a.now = now;
        while let Some(e) = input.take().or_else(|| events.try_recv().ok()) {
            interacted = true;
            if e.kind == LIFECYCLE {
                match e.value {
                    FOCUS_LOST | QUIT => {
                        active = false;
                        finder.close();
                        a.suspend();
                        touch.cancel(&mut a);
                        ui.trim();
                        pinch.reset();
                        zoom = None;
                        suppress = false;
                        key = None;
                        had_camera = false;
                        if e.value == QUIT {
                            a.finish();
                            return Ok(());
                        }
                    }
                    FOCUS_GAINED => {
                        active = true;
                        a.dirty = true;
                        a.reduced = violet::faceplate::look::read().is("reduce", "on");
                    }
                    LOW_MEMORY => {
                        ui.trim();
                        a.dirty = true;
                    }
                    _ => {}
                }
                continue;
            }
            if !active {
                continue;
            }
            if matches!(e.kind, MT_DOWN | MT_MOVE | MT_UP) {
                match pinch.feed(&e) {
                    Some(PinchEvent::Start { cx, cy, span }) => {
                        zoom = Zoom::start(&mut a, cx, cy, span);
                        if zoom.is_some() {
                            suppress = true;
                            touch.cancel(&mut a)
                        }
                    }
                    Some(PinchEvent::Move { cx, cy, span, .. }) => {
                        if let Some(z) = &mut zoom {
                            z.update(&mut a, cx, cy, span);
                        }
                    }
                    Some(PinchEvent::End { .. }) => {
                        zoom = None;
                    }
                    None => {}
                }
                if pinch.count() == 0 {
                    suppress = false;
                }
                continue;
            }
            if suppress && matches!(e.kind, TOUCH_DOWN | TOUCH_MOVE | TOUCH_UP) {
                continue;
            }
            if let Some(k) = key.as_mut().filter(|_| a.keyboard()) {
                if k.event(&mut a, e) {
                    continue;
                }
            }
            let before = (a.page(), a.dialog, a.intro.tip);
            match e.kind {
                TOUCH_DOWN | TOUCH_MOVE | TOUCH_UP => {
                    touch.event(&mut a, &ui.d, e.kind, e.x, e.y, e.t_us)
                }
                KEY_DOWN if e.code == 0x129 => a.act(A::Back),
                KEY_DOWN if e.code == KEY_ENTER && a.keyboard() => a.act(A::Confirm),
                KEY_DOWN if e.code == KEY_BACKSPACE && a.keyboard() => a.erase(),
                KEY_DOWN if e.code == KEY_ENTER && a.page() == Page::Camera => a.act(A::Shutter),
                TEXT if a.keyboard() => {
                    if let Some(c) = char::from_u32(e.value as u32) {
                        a.type_char(c)
                    }
                }
                _ => {}
            }
            if before != (a.page(), a.dialog, a.intro.tip) && e.kind != TOUCH_DOWN {
                ui.d.hits.clear();
                touch.cancel(&mut a);
                a.dirty = true;
            }
        }
        // Process a queued focus loss before firing a self-timer.
        a.tick_frame(now, ui.switching());
        let mut moving = false;
        let mut loading = false;
        if active {
            touch.tick(&mut a);
            if a.keyboard() {
                let k = key.get_or_insert_with(|| {
                    Entry::new(
                        a.motion(),
                        a.dialog == Some(ultraviolet::app::Dialog::CopyName),
                    )
                });
                let instant = Instant::now();
                let (keys, changed) = k.keyboard.tick_at(instant);
                k.apply(&mut a, keys);
                k.keyboard.advance(instant);
                moving = k.keyboard.moving() || k.keyboard.next_tick().is_some();
                a.dirty |= changed;
            } else {
                key = None;
            }
            // Submit feedback beside the new frame, even when a live
            // camera frame arrives during the same input cycle.
            a.dirty |= a.haptic.is_some() || a.sound.is_some();
            let static_finder = had_camera && !interacted && !a.dirty;
            let animation = if !interacted && !a.dirty && key.is_none() {
                ui.advance_shutter(&a).or_else(|| ui.advance_switch(&a))
            } else {
                None
            };
            let priority = had_camera
                && a.page() == Page::Camera
                && a.camera == State::Ready
                && (a.flash == Some(now) || a.pressed == Some(A::Shutter) || a.sound.is_some());
            if !first && !priority && animation.is_none() {
                finder.poll(&mut a)
            }
            moving |= touch.moving() || ui.moving(&a);
            if a.dirty || moving || last_moving || animation.is_some() {
                a.dirty = false;
                let partial = if animation.is_some() {
                    animation
                } else if static_finder && !moving && !last_moving {
                    ui.refresh_finder(&a)
                } else {
                    None
                };
                if let Some(r) = partial {
                    for row in r.1..r.bottom() {
                        let range = (row * 720 + r.0) as usize..(row * 720 + r.right()) as usize;
                        canvas.px[range.clone()].copy_from_slice(&ui.d.px[range]);
                    }
                    screen.show(&canvas, Rect::new(r.0, r.1, r.right(), r.bottom()))
                } else {
                    ui.render(&a);
                    moving |= ui.moving(&a);
                    canvas.px.copy_from_slice(&ui.d.px);
                    if let Some(k) = &mut key {
                        k.keyboard.draw_dark(&mut canvas, &k.fonts)
                    }
                    if a.flash == Some(now) {
                        // Time the return from presentation, excluding the cost of rendering.
                        a.flash = Some(start.elapsed().as_millis() as u64);
                    }
                    feedback(&mut a);
                    screen.show_all(&canvas);
                    ui.presented(now, start.elapsed().as_millis() as u64);
                }
                let live = a.page() == Page::Camera && a.camera == State::Ready;
                if !had_camera && live && a.motion() {
                    ui.prepare_motion();
                }
                had_camera = live;
                if first {
                    first = false;
                    launch_mark(&mut a);
                    a.dirty = true;
                    violet::log("UltraViolet shell ready");
                }
            }
            if !moving {
                if prepare_intro && a.page() == Page::Welcome && a.motion() {
                    ui.prepare_motion();
                    prepare_intro = false;
                }
                loading = a.cache_step();
            }
            last_moving = moving;
        }
        let ms = if !active {
            if a.busy() {
                120
            } else {
                900
            }
        } else if loading || a.dirty {
            1
        } else if moving {
            14
        } else if a.loading() || a.busy() {
            28
        } else if a.page() == Page::Camera && !matches!(a.camera, State::Denied | State::Failed) {
            finder
                .next
                .saturating_sub(start.elapsed().as_millis() as u64)
                .clamp(2, 140)
        } else if a.toast.is_some() {
            85
        } else {
            235
        };
        input = match events.recv_timeout(Duration::from_millis(ms)) {
            Ok(e) => Some(e),
            Err(RecvTimeoutError::Timeout) => None,
            Err(RecvTimeoutError::Disconnected) => {
                a.flush();
                a.finish();
                return Ok(());
            }
        };
    }
}
