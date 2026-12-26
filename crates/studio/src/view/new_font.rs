//! What asks for the name of a new font, and with what it begins.

use rune::El;

use super::making::{Making, choice};
use crate::app::App;
use crate::icons;
use crate::pixel_fonts::First;
use crate::theme::*;

pub fn new_font(app: &App, look: &Look, layer: &mut Vec<El>) {
    let chip = |it: First| {
        choice(look, it.name(), app.font_art.first == it, move |app| app.font_art.first = it)
    };
    Making {
        key: "new-font",
        title: "New Font",
        about: "A pixel font that you draw yourself, one character at a time.",
        image: &icons::FONT,
        colors: ORANGE,
        example: "pixels",
        ending: lumen::pixel_font::file::ENDING,
        folder: &app.fonts_folder(),
        choices: vec![First::ALL.into_iter().map(chip).collect()],
        why: App::why_no_font,
        make: App::make_font,
    }
    .build(app, look, layer);
}
