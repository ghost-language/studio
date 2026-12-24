//! Studio, an app for making games with Lumen: `studio <folder>`.

// A program with a window has no terminal beside it on Windows.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod camera;
mod files;
mod icons;
mod parts;
mod pictures;
mod studio;
#[cfg(test)]
mod tests;
mod theme;
mod view;

use rune::{App, AppSpec, Chrome};
use studio::Studio;

fn main() {
    let spec = AppSpec {
        min_size: Some((640.0, 420.0)),
        fonts: theme::FONTS,
        families: theme::FAMILIES,
        on_key: Some(Studio::on_key),
        scenes: studio::SCENES,
        ..AppSpec::new("Studio", (1200.0, 760.0), Studio::start, view::window)
    };
    let chrome = Chrome {
        // Only a Mac draws its buttons over the sidebar, and only there is room left for them.
        full_size_content: cfg!(target_os = "macos"),
        traffic_lights: cfg!(target_os = "macos").then_some((16.0, 17.0)),
        drag_regions: true,
    };
    App::new(spec).chrome(chrome).run();
}
