//! What is in the window.

mod auto;
pub mod code;
pub mod docs;
mod document;
mod field;
mod finding;
mod game;
mod map;
mod marks;
mod minimap;
mod new_game;
mod new_map;
mod new_sprite;
pub mod output;
mod page;
pub mod palette;
mod panel;
pub mod preview;
mod report;
pub mod settings;
mod sidebar;
mod sound;
mod sprite;
mod suggesting;
mod tabs;
mod tiles;
mod toolbar;

use rune::{Color, Cx, El, Key, KeyEvent, col, el};
use rune_kit::shell::{PaneMotion, SplitView};
use rune_kit::{Kit, Palette};

use crate::fonts::Use;
use crate::studio::{Over, Studio};
use crate::theme::Look;

/// How far a page is from the window's edge and from a panel.
pub const EDGE: f32 = 6.0;

/// The whole window.
pub fn window(studio: &Studio, cx: &mut Cx<Studio>) -> El {
    // A click doesn't leave the keys with what was clicked: space plays the sound that is open,
    // not the file that was pressed to open it.
    cx.keyboard_focus_only();
    let [code, output] = [Use::Code, Use::Output].map(|it| it.style(&studio.settings));
    let is_dark = studio.settings.is_dark.unwrap_or_else(|| cx.system_dark());
    let look = Look::with(is_dark, code, output);
    studio.was_dark.set(look.is_dark);
    studio.width.set(cx.window_width());
    studio.height.set(cx.window_height());
    let mut layer = Vec::new();
    // The page draws its own card, so the one of the split view is not to be seen.
    let split = Kit {
        c: Palette { bg_base: Color::TRANSPARENT, border_muted: Color::TRANSPARENT, ..look.kit.c },
        ..look.kit.clone()
    };
    let is_still = cx.is_reduced_motion();
    let motion = |split: SplitView| {
        split
            .titlebar(false)
            .hide_sidebar_toggle()
            .flat_main(true)
            .pane_motion(PaneMotion::new())
            .reduced_motion(is_still)
            .region_labels("Files", "About the file")
    };
    // The toolbar goes over the panel too, so what is in it stays where it is when that opens.
    let desk = SplitView::new(page::page(studio, &look, cx, &mut layer))
        .key("desk")
        .pane_keys("no-files", "page-pane", "panel-pane")
        .grip_keys("no-grip", "panel-grip")
        .inspector(
            &studio.shown_panel(),
            |studio: &mut Studio| &mut studio.panel,
            panel::panel(studio, &look, &mut layer),
        );
    let main = col()
        .key("main")
        .w_full()
        .h_full()
        .child(toolbar::toolbar(studio, &look))
        .child(
            el().key("over-output").w_full().grow(1.0).min_h(0.0).child(motion(desk).build(&split)),
        )
        .children(studio.is_output_open.then(|| output::output(studio, &look)));
    let whole = SplitView::new(main).sidebar(
        &studio.sidebar,
        |studio: &mut Studio| &mut studio.sidebar,
        sidebar::sidebar(studio, &look, cx, &mut layer),
    );
    let body = el()
        .w_full()
        .h_full()
        .child(motion(whole).build(&split))
        .children(toolbar::name(studio, &look))
        .child(toolbar::sidebar_button(studio, &look, cx));
    match studio.over {
        Some(Over::Palette) => palette::palette(studio, &look, &mut layer),
        Some(Over::NewGame) => new_game::new_game(studio, &look, &mut layer),
        Some(Over::NewMap) => new_map::new_map(studio, &look, &mut layer),
        Some(Over::NewSprite) => new_sprite::new_sprite(studio, &look, &mut layer, false),
        Some(Over::NewTiles) => new_sprite::new_sprite(studio, &look, &mut layer, true),
        Some(Over::Settings) => settings::settings(studio, &look, &mut layer),
        None => {}
    }
    new_sprite::closing(studio, &look, &mut layer);
    rune_kit::root(body, layer)
        .font(crate::theme::BODY)
        .color(look.ink)
        .on_window_focus(|studio: &mut Studio, is_here, _| {
            studio.art.is_space = false;
            if is_here {
                studio.catch_up();
            }
        })
        .on_key_up(|studio: &mut Studio, key: &KeyEvent, _| {
            // Space moves the canvas for as long as it is held.
            if matches!(&key.key, Key::Text(it) if it == " ") {
                studio.art.is_space = false;
            }
            false
        })
}
