//! Deterministic desktop contact sheets from user-provided JPEG fixtures.
//! This entry point and its inputs are not present in the phone build.
use std::{env, fs, io, path::Path, sync::Arc};
use ultraviolet::{
    app::{Action as A, App},
    draw::*,
    film::Mode,
    image::{Aspect, Crop, Photo},
    store::{Finish, Frame, Store},
    studio::Panel,
    ui::Ui,
};
fn capture(ui: &mut Ui, app: &App, dir: &Path, name: &str) -> io::Result<()> {
    ui.render(app);
    let mut bytes = Vec::with_capacity((W * H * 3) as usize + 16);
    bytes.extend_from_slice(b"P6\n720 1600\n255\n");
    for px in &ui.d.px {
        bytes.extend_from_slice(&px.to_be_bytes()[1..]);
    }
    fs::write(dir.join(format!("{name}.ppm")), bytes)
}
pub fn run() -> io::Result<()> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    if args.len() < 2 {
        eprintln!("Usage: ultraviolet <output-directory> <input.jpg> [more.jpg ...]");
        return Ok(());
    }
    let out = Path::new(&args[0]);
    fs::create_dir_all(out)?;
    let dir = out.join(format!("contact-{}", ultraviolet::store::now_ms()));
    fs::create_dir(&dir)?;
    let mut a = App::open(Store(dir));
    let mut ui = Ui::new();
    a.reduced = true;
    capture(&mut ui, &a, out, "welcome")?;
    a.act(A::TurnRoll(1));
    a.act(A::SetMode(Mode::Both));
    capture(&mut ui, &a, out, "welcome-both")?;
    a.act(A::TurnRoll(-1));
    a.act(A::SetMode(Mode::Clean));
    capture(&mut ui, &a, out, "welcome-unprocessed")?;
    a.act(A::SetMode(Mode::Film));
    a.act(A::Begin);
    let mut lead = None;
    for (index, path) in args[1..].iter().enumerate() {
        let photo = Photo::decode(&fs::read(path)?, 1800)?;
        let crop = Crop {
            aspect: Aspect::Classic,
            ..Default::default()
        };
        // The host fixtures are landscape scenes. Preserve upright orientation
        // and take a 3:4 crop, as if supplied by a portrait camera.
        let p = if photo.w > photo.h {
            let mut p = Photo::new(photo.h * 3 / 4, photo.h);
            for y in 0..p.h {
                let x0 = (photo.w - p.w) / 2;
                let off = (y * photo.w + x0) * 3;
                p.rgb[y * p.w * 3..(y + 1) * p.w * 3]
                    .copy_from_slice(&photo.rgb[off..off + p.w * 3]);
            }
            p
        } else {
            photo.compose(crop, 1600)
        };
        let im = Arc::new(p);
        a.feed(Frame::Rgb(im.clone()), im.clone());
        if lead.is_none() {
            capture(&mut ui, &a, out, "camera-tip")?;
            a.tick(5000);
            lead = Some(im.clone());
        }
        a.settings.finish = Finish::Graphite;
        a.settings.mode = Mode::Film;
        capture(&mut ui, &a, out, &format!("camera{index}"))?;
        a.settings.finish = Finish::Pearl;
        capture(&mut ui, &a, out, &format!("pearl{index}"))?;
        for j in 0..3 {
            a.act(A::SetMode([Mode::Clean, Mode::Film, Mode::Both][j]));
            a.working = a.stocks[(index * 3 + j) % a.stocks.len()].clone();
            a.act(A::Shutter);
            a.finish();
        }
        a.working = a.stocks[0].clone();
        a.toast = None;
    }
    a.settings.finish = Finish::Graphite;
    a.quick = true;
    capture(&mut ui, &a, out, "exposure")?;
    a.act(A::Films);
    capture(&mut ui, &a, out, "shelf-tour")?;
    a.act(A::TipNext);
    capture(&mut ui, &a, out, "shelf-create")?;
    a.act(A::TipNext);
    capture(&mut ui, &a, out, "shelf")?;
    a.act(A::NewFilm);
    capture(&mut ui, &a, out, "studio-tour")?;
    a.act(A::TipNext);
    // Reuse a recipe made on the emulator for repeatable desktop examples.
    // The captures always run through the production grade and UI.
    let s = a.studio.as_mut().unwrap();
    s.recipe.film.knobs = [91, -6, 0, 0, -11, 29, -22, -1, 23, 0, 26];
    s.recipe.seed = 732;
    capture(&mut ui, &a, out, "create")?;
    a.act(A::Focus(2));
    a.studio.as_mut().unwrap().set(34);
    a.act(A::Lock);
    capture(&mut ui, &a, out, "contrast")?;
    a.act(A::Select(Panel::Color));
    a.studio.as_mut().unwrap().set(-21);
    capture(&mut ui, &a, out, "studio")?;
    a.act(A::Select(Panel::Texture));
    a.act(A::Focus(9));
    a.studio.as_mut().unwrap().set(26);
    capture(&mut ui, &a, out, "grain")?;
    for (group, knobs) in [
        (Panel::Light, &[1, 2, 6, 7][..]),
        (Panel::Color, &[3, 4, 5][..]),
        (Panel::Texture, &[8, 9, 10, 0][..]),
    ] {
        a.act(A::Select(group));
        for &i in knobs {
            a.act(A::Focus(i));
            let label = ultraviolet::film::LABELS[i];
            capture(&mut ui, &a, out, &format!("dial-{label}"))?;
        }
    }
    a.act(A::Focus(9));
    a.compare = true;
    capture(&mut ui, &a, out, "before")?;
    a.compare = false;
    a.act(A::DesignRoll);
    a.act(A::NameRoll);
    for ch in "Sea Mist".chars() {
        a.type_char(ch)
    }
    capture(&mut ui, &a, out, "name")?;
    a.act(A::Confirm);
    use ultraviolet::wrap::{Layer, Print, SWATCHES};
    a.act(A::UseColor(SWATCHES[3]));
    a.act(A::Motif(Print::Bloom));
    capture(&mut ui, &a, out, "wrap")?;
    a.act(A::ColorLayer(Layer::Ink));
    a.act(A::UseColor(0xff442f84));
    capture(&mut ui, &a, out, "paint")?;
    a.act(A::AutoInk);
    a.act(A::ColorLayer(Layer::Paper));
    a.act(A::UseColor(SWATCHES[5]));
    a.act(A::Motif(Print::Tide));
    capture(&mut ui, &a, out, "ocean")?;
    a.act(A::SaveFilm);
    a.toast = None;
    capture(&mut ui, &a, out, "custom")?;
    a.act(A::Films);
    capture(&mut ui, &a, out, "customshelf")?;
    a.act(A::Back);
    // Load the new roll against a second scene and edit a paired shot.
    let im = lead.unwrap();
    a.feed(Frame::Rgb(im.clone()), im);
    a.act(A::Shutter);
    a.finish();
    a.toast = None;
    a.flash = None;
    capture(&mut ui, &a, out, "loaded")?;
    // Preview the print-ready specialty rolls on a common scene.
    use ultraviolet::{effects::Look, film::CLASSICS};
    a.act(A::Films);
    a.act(A::Pick(CLASSICS));
    capture(&mut ui, &a, out, "specials")?;
    a.act(A::Maker);
    a.act(A::ShowLooks);
    capture(&mut ui, &a, out, "choice")?;
    for (kind, control, label) in [
        (Look::Heat, 1, "heat"),
        (Look::Infrared, 3, "infrared"),
        (Look::Mono, 1, "mono"),
        (Look::Warp, 2, "warp"),
        (Look::Retro, 3, "retro"),
        (Look::Duotone, 2, "duotone"),
        (Look::Prism, 2, "prism"),
    ] {
        a.act(A::Audition(kind));
        a.act(A::ApplyLook);
        a.act(A::Focus(ultraviolet::film::N + control));
        capture(&mut ui, &a, out, label)?;
        a.act(A::ShowLooks);
    }
    a.act(A::Back);
    a.act(A::Back);
    if a.dialog.is_some() {
        a.act(A::Confirm)
    }
    a.act(A::Back);
    a.act(A::Settings);
    capture(&mut ui, &a, out, "settings")?;
    a.act(A::Guide);
    capture(&mut ui, &a, out, "guide")?;
    a.act(A::Back);
    a.act(A::Back);
    a.act(A::Library);
    while a.cache_step() {}
    capture(&mut ui, &a, out, "library")?;
    a.act(A::Open(a.album[0].id));
    a.finish();
    capture(&mut ui, &a, out, "viewer")?;
    a.act(A::Pair(true));
    a.finish();
    capture(&mut ui, &a, out, "clean")?;
    a.act(A::Pair(false));
    a.act(A::Info);
    capture(&mut ui, &a, out, "info")?;
    a.act(A::Dismiss);
    a.act(A::Edit);
    a.finish();
    capture(&mut ui, &a, out, "edit")?;
    a.act(A::Focus(2));
    a.studio.as_mut().unwrap().set(-22);
    capture(&mut ui, &a, out, "soften")?;
    a.act(A::Select(Panel::Frame));
    a.act(A::Ratio);
    a.act(A::Ratio);
    a.studio.as_mut().unwrap().set(131);
    capture(&mut ui, &a, out, "crop")?;
    Ok(())
}
