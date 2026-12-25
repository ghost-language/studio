//! A picture that can be moved and drawn larger or smaller. Its buttons are in the toolbar,
//! where they hide nothing of it.

use rune::{Cursor, Drag, El, ImageFilter, Key, KeyEvent, MagnifyEvent, Phase, Pixels};
use rune::{PointerButton, Tx, WheelEvent, el, row, text};

use crate::camera::Camera;
use crate::icons;
use crate::parts::command;
use crate::studio::Studio;
use crate::theme::*;

/// How far an arrow key moves it.
const ARROW: f32 = 48.0;
/// How much two fingers zoom for each point they move: about twice for a hundred.
const PER_POINT: f32 = 0.007;

/// A picture on its ground.
pub fn picture(pixels: &Pixels, camera: &Camera, look: &Look) -> El {
    let [left, top, across, down] = camera.place();
    let zoom = camera.zoom();
    let filter = if zoom >= 1.0 { ImageFilter::Nearest } else { ImageFilter::Linear };
    let layer = || el().absolute(0.0, 0.0).size(across, down);
    let shown = el()
        .key("picture")
        .role("image")
        .absolute(left, top)
        .size(across, down)
        .child(layer().pixels_tile(&look.checks, [16.0, 16.0]).image_filter(ImageFilter::Nearest))
        .child(layer().pixels(pixels).image_filter(filter));
    el().key("stage")
        .label("Preview")
        .w_full()
        .h_full()
        .clip_rounded(BLOCK)
        .focusable(true)
        .cursor(if camera.is_held() { Cursor::Grabbing } else { Cursor::Grab })
        .pointer_buttons([PointerButton::Middle])
        .on_drag(drag)
        .on_wheel(wheel)
        .on_magnify(magnify)
        .child(shown)
}

fn drag(studio: &mut Studio, drag: &mut Drag, _: &mut Tx) {
    if let Some(camera) = studio.camera_mut() {
        pull(camera, drag);
    }
}

/// Moves what is seen with the pointer.
pub fn pull(camera: &mut Camera, drag: &Drag) {
    match drag.phase {
        Phase::Down => camera.hold(),
        Phase::Up => {
            camera.pull(if drag.cancelled() { [0.0; 2] } else { [drag.dx, drag.dy] });
            camera.let_go();
        }
        _ => camera.pull([drag.dx, drag.dy]),
    }
}

pub fn wheel(studio: &mut Studio, wheel: WheelEvent, _: &mut Tx) -> bool {
    studio.camera_mut().map(|camera| turn(camera, wheel)).is_some()
}

/// A wheel draws it larger or smaller, as in other editors, and so do two fingers that go up or
/// down on a trackpad. With Shift both move it.
pub fn turn(camera: &mut Camera, wheel: WheelEvent) {
    let at = [wheel.x, wheel.y];
    if wheel.mods.shift {
        camera.move_by([wheel.dx, wheel.dy]);
    } else if !wheel.precise {
        camera.turn(wheel.ticks.unwrap_or(wheel.dy.signum()), at);
    } else if !wheel.momentum && wheel.dy != 0.0 {
        // What a Mac sends after the fingers are lifted would go on for too long.
        camera.zoom_to(camera.zoom() * (wheel.dy * PER_POINT).exp(), Some(at));
    }
}

pub fn magnify(studio: &mut Studio, pinch: MagnifyEvent, _: &mut Tx) -> bool {
    studio.camera_mut().map(|camera| self::pinch(camera, pinch)).is_some()
}

pub fn pinch(camera: &mut Camera, pinch: MagnifyEvent) {
    let at = [pinch.x, pinch.y];
    match pinch.ticks {
        Some(notches) => camera.turn(notches, at),
        None => camera.zoom_to(camera.zoom() * (1.0 + pinch.delta), Some(at)),
    }
}

/// The keys of a preview, which work with the command key and without it.
pub fn on_key(camera: &mut Camera, key: &KeyEvent) -> bool {
    let is = |c: char| {
        key.is_command(c)
            || matches!(&key.key, Key::Text(it) if it.chars().eq([c]) && !key.mods.cmd)
    };
    let plain = !key.mods.cmd && !key.mods.alt;
    match key.key {
        _ if is('+') || is('=') => camera.closer(None),
        _ if is('-') => camera.further(None),
        _ if is('0') => camera.fit(),
        _ if is('1') => camera.zoom_to(1.0, None),
        Key::Left if plain => camera.move_by([ARROW, 0.0]),
        Key::Right if plain => camera.move_by([-ARROW, 0.0]),
        Key::Up if plain => camera.move_by([0.0, ARROW]),
        Key::Down if plain => camera.move_by([0.0, -ARROW]),
        _ => return false,
    }
    true
}

/// How large it is, and the buttons to change that. Where there is little room it is only the
/// buttons.
pub fn controls(camera: &Camera, is_narrow: bool, look: &Look) -> El {
    let act = |act: fn(&mut Camera)| {
        move |studio: &mut Studio, _: &mut Tx| {
            if let Some(camera) = studio.camera_mut() {
                act(camera);
            }
        }
    };
    let keyed = |it: El, keys: &str| it.help_keys([command(keys)]).shortcut_hint(command(keys));
    let zoom = camera.zoom() * 100.0;
    let zoom = if zoom < 10.0 { format!("{zoom:.1}%") } else { format!("{zoom:.0}%") };
    let actual = row()
        .key("actual-size")
        .role("button")
        .label("Actual size")
        .help("Actual size")
        .h(24.0)
        .min_w(46.0)
        .px(6.0)
        .center()
        .radius(CONTROL)
        .hover(look.hover)
        .on_press(act(|camera| camera.zoom_to(1.0, None)))
        .child(text(zoom).font(SMALL).color(look.soft));
    let further =
        look.icon_button("further", &icons::MINUS, "Zoom out", act(|camera| camera.further(None)));
    let closer =
        look.icon_button("closer", &icons::PLUS, "Zoom in", act(|camera| camera.closer(None)));
    let mut fit = look.icon_button("fit", &icons::FIT, "Fit", act(Camera::fit));
    if camera.is_fitting() {
        fit = fit.fill(look.select);
    }
    row()
        .key("controls")
        .items_center()
        .child(keyed(further, "-"))
        .children((!is_narrow).then(|| keyed(actual, "1")))
        .child(keyed(closer, "+"))
        .child(keyed(fit, "0"))
}
