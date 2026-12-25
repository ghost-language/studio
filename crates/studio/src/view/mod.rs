//! What is in the window.

mod auto;
pub mod code;
pub mod docs;
pub mod document;
mod field;
mod finding;
mod map;
mod marks;
mod minimap;
mod new_game;
mod new_map;
mod new_song;
mod new_sprite;
mod page;
pub mod palette;
pub mod panels;
pub mod preview;
mod report;
pub mod settings;
pub mod song;
mod sound;
mod sprite;
mod suggesting;
mod tabs;
mod tiles;
mod toolbar;

use rune::{Color, Cx, El, Key, KeyEvent, col, el};
use rune_kit::shell::{PaneMotion, SplitView};
use rune_kit::{Kit, Palette};

use studio_core::Dock;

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
            .region_labels("The left side", "The right side")
    };
    // What is under the page is only under that, so the right side stays as tall as it is.
    let is_under = studio.is_open(Dock::Bottom);
    let under = is_under.then(|| panels::bottom(studio, &look, cx, &mut layer));
    let page = col()
        .w_full()
        .h_full()
        .child(el().w_full().grow(1.0).min_h(0.0).child(page::page(studio, &look, cx, &mut layer)))
        .children(under)
        .children(panels::edges(studio, &look, true));
    // The toolbar goes over the panel too, so what is in it stays where it is when that opens.
    let desk = SplitView::new(page)
        .key("desk")
        .pane_keys("no-files", "page-pane", "panel-pane")
        .grip_keys("no-grip", "panel-grip")
        .inspector(
            &studio.right(),
            |studio: &mut Studio| &mut studio.panel,
            panels::right(studio, &look, cx, &mut layer),
        );
    let main = col().key("main").w_full().h_full().child(toolbar::toolbar(studio, &look)).child(
        el().key("desk-room")
            .w_full()
            .grow(1.0)
            .min_h(0.0)
            .child(motion(desk).build(&split))
            .children(panels::edges(studio, &look, false)),
    );
    let whole = SplitView::new(main).sidebar(
        &studio.left(),
        |studio: &mut Studio| &mut studio.sidebar,
        panels::left(studio, &look, cx, &mut layer),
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
        Some(Over::NewSound) => new_song::new_song(studio, &look, &mut layer, true),
        Some(Over::NewSong) => new_song::new_song(studio, &look, &mut layer, false),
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
            // A key that is let go in another window is never heard of.
            studio.change_song(crate::song::SongEditor::lift_all);
            if is_here {
                studio.catch_up();
            }
        })
        .on_key_up(|studio: &mut Studio, key: &KeyEvent, _| {
            // Space moves the canvas for as long as it is held.
            if matches!(&key.key, Key::Text(it) if it == " ") {
                studio.art.is_space = false;
            }
            if let Key::Text(typed) = &key.key
                && let Some(editor) = studio.song_mut()
            {
                typed.chars().flat_map(char::to_lowercase).for_each(|it| editor.lift(it));
            }
            false
        })
}
