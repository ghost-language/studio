//! The editor of Lumen, an app for making games: `studio <folder>`. Lumen itself is a part of it.

// A program with a window has no terminal beside it on Windows.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod act;
mod art;
mod camera;
mod checking;
mod commands;
mod docks;
mod docs;
mod files;
mod finding;
mod fonts;
mod icons;
mod live;
mod map_act;
mod maps;
mod parts;
mod pictures;
mod previewing;
mod saving;
mod sheets;
mod song;
mod song_act;
mod sound;
mod sprites;
mod studio;
mod suggesting;
mod tabs;
#[cfg(test)]
mod tests;
mod text;
mod text_act;
mod theme;
mod tiles;
mod view;

use rune::{App, AppSpec, Chrome};
use studio::Studio;

/// What the app looks like in the Dock and in the taskbar: the logo, in the colour of the text, on
/// a dark tile. Both were drawn from `lumen.svg`. On a Mac an icon has room around it, as
/// Apple's grid has, which would only make it small elsewhere.
const ICON: &[u8] = if cfg!(target_os = "macos") {
    include_bytes!("../../../resources/app/lumen.icns")
} else {
    include_bytes!("../../../resources/app/window.png")
};

fn main() {
    // To play a game, the editor starts itself once more, and is Lumen then. The game has a
    // process of its own, so one that crashes or never ends takes nothing of the editor with it.
    let mut arguments = std::env::args_os().skip(1);
    if arguments.next().is_some_and(|it| it == studio::PLAY) {
        std::process::exit(lumen::cli::run(arguments.collect()));
    }
    let spec = AppSpec {
        min_size: Some((640.0, 420.0)),
        fonts: theme::FONTS,
        families: theme::FAMILIES,
        setup: Some(Studio::set_up),
        poll: Some(Studio::poll),
        on_key: Some(Studio::on_key),
        scenes: studio::SCENES,
        ..AppSpec::new("Lumen", (1200.0, 760.0), Studio::start, view::window)
    };
    let chrome = Chrome {
        // Only a Mac draws its buttons over the sidebar, and only there is room left for them.
        full_size_content: cfg!(target_os = "macos"),
        traffic_lights: cfg!(target_os = "macos").then_some((14.0, 11.0)),
        drag_regions: true,
    };
    if let Err(why) = rune::set_app_icon(ICON) {
        eprintln!("the icon can't be shown: {why}");
    }
    App::new(spec).chrome(chrome).on_close(|studio, _| studio.close()).run();
}
