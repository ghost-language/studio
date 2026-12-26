//! What draws particles for a picture in the window. It is what draws them in a game as well.

use std::collections::HashMap;
use std::path::PathBuf;
use std::rc::Rc;

use lumen::canvas::{Canvas, Picture};
use lumen::color::Color;
use lumen::paint::Painter;
use lumen::paint::gpu::Gpu;
use lumen::paint::software::Software;
use lumen::particles::{Frames, Look, Playback, System};
use lumen::transform::Transform;
use rune::Pixels;

use super::{Below, Image, ParticleEditor};
use crate::camera::Camera;
use crate::previewing::Ground;
use crate::themes::{Theme, mix};

/// How large the squares are that say that nothing is there.
const CHECK: i32 = 8;

/// What a picture was made from. If nothing of it is another way, it is still right.
#[derive(Clone, PartialEq)]
pub struct Seen {
    steps: u64,
    revision: u64,
    size: [i32; 2],
    at: [f32; 4],
    ground: (Ground, &'static Theme),
}

pub struct Stage {
    canvas: Canvas,
    /// The images that were lent to it, and which reading of them.
    known: HashMap<PathBuf, (Rc<Image>, Rc<Picture>)>,
}

/// Paints with the GPU if there is one. A picture of the window is to be the same everywhere.
fn painter() -> Box<dyn Painter> {
    let is_plain = cfg!(test)
        || std::env::args().any(|it| it == "--snap")
        || std::env::var_os("LUMEN_HEADLESS").is_some();
    match (!is_plain).then(|| Gpu::new(None, 1, 1)) {
        Some(Ok(gpu)) => Box::new(gpu),
        _ => Box::new(Software::new(1, 1)),
    }
}

/// The color that is behind them, and that of every other square.
fn colors((ground, theme): (Ground, &Theme)) -> [Color; 2] {
    let [_, page, ..] = theme.grounds;
    let square = |part| {
        let [_, r, g, b] = mix(page, theme.ink, part).to_be_bytes();
        Color::rgb(r, g, b)
    };
    match ground {
        Ground::Dark => [Color::rgb(16, 16, 20); 2],
        Ground::Light => [Color::rgb(236, 238, 242); 2],
        Ground::Checks => [square(0.02), square(if theme.is_dark { 0.045 } else { 0.065 })],
    }
}

impl Stage {
    pub fn new() -> Stage {
        Stage { canvas: Canvas::new(painter(), 1, 1), known: HashMap::new() }
    }

    /// The image in what draws it.
    fn picture(&mut self, image: &Rc<Image>) -> Result<Rc<Picture>, String> {
        let pixels = || (image.size[0], image.size[1], image.pixels.clone());
        if let Some((of, picture)) = self.known.get_mut(&image.place) {
            if !Rc::ptr_eq(of, image) {
                self.canvas.repaint(picture, pixels())?;
                *of = Rc::clone(image);
            }
            return Ok(Rc::clone(picture));
        }
        let picture = self.canvas.picture(image.place.clone(), |_| Ok(pixels()))?;
        self.known.insert(image.place.clone(), (Rc::clone(image), Rc::clone(&picture)));
        Ok(picture)
    }

    /// Has particles show their image, if they don't yet, and those below as well.
    fn put_looks(&mut self, system: &mut System, image: Option<&Rc<Image>>, below: Option<&Below>) {
        if system.look.is_none() {
            system.look = image.and_then(|image| self.look(image, system));
        }
        if let (Some(system), Some(below)) = (&mut system.below, below) {
            self.put_looks(system, below.shown(), below.next());
        }
    }

    fn look(&mut self, image: &Rc<Image>, system: &System) -> Option<Look> {
        let picture = self.picture(image).ok()?;
        let settings = &system.settings;
        let is_once = settings.playback != Playback::Loop;
        let name = settings.animation.as_deref();
        let frames: Frames = image.about.frames(image.size[0], name, is_once);
        Some(Look { picture, frames: Rc::new(frames) })
    }

    /// Draws the particles as large as their opening, as the camera sees them.
    pub fn draw(
        &mut self,
        editor: &mut ParticleEditor,
        camera: &Camera,
        ground: (Ground, &'static Theme),
    ) {
        let [left, top, ..] = camera.place();
        let (zoom, sight) = (camera.zoom(), camera.sight());
        let size = [sight[2], sight[3]].map(|side| (side * zoom).round() as i32);
        if size.iter().any(|side| *side < 1) {
            return;
        }
        let at = [left, top, zoom, 0.0];
        let (steps, revision) = (editor.steps, editor.document.revision());
        let seen = Seen { steps, revision, size, at, ground };
        if editor.seen.as_ref() == Some(&seen) {
            return;
        }
        let image = editor.shown().cloned();
        let below = editor.below.as_ref().and_then(|it| it.as_deref().ok());
        self.put_looks(&mut editor.system, image.as_ref(), below);
        let canvas = &mut self.canvas;
        let [back, other] = colors(ground);
        canvas.resize(size[0], size[1]);
        canvas.begin_plain(size, back);
        if other != back {
            for row in 0..=size[1] / CHECK {
                for column in (row % 2..=size[0] / CHECK).step_by(2) {
                    let corner = [column * CHECK, row * CHECK].map(|it| it as f32);
                    canvas.fill_box(corner, [CHECK as f32; 2], other);
                }
            }
        }
        let place = Transform::IDENTITY.translate(f64::from(left), f64::from(top));
        canvas.change_transform(|_| place.scale(f64::from(zoom), f64::from(zoom)));
        editor.system.draw(canvas);
        canvas.flush();
        if let Ok(pixels) = canvas.pixels() {
            let pixels = Pixels::from_rgba(size[0] as u32, size[1] as u32, pixels);
            editor.drawn = Some((pixels, size.map(|side| side as f32)));
            editor.seen = Some(seen);
        }
    }
}
