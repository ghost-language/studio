//! What is in the window.

mod document;
mod page;
mod panel;
pub mod preview;
mod sidebar;
mod toolbar;

use rune::{Color, Cx, El, col, el};
use rune_kit::shell::{PaneMotion, SplitView};
use rune_kit::{Kit, Palette};

use crate::studio::Studio;
use crate::theme::Look;

/// How far a page is from the window's edge and from a panel.
pub const EDGE: f32 = 8.0;

/// The whole window.
pub fn window(studio: &Studio, cx: &mut Cx<Studio>) -> El {
    let look = Look::of(studio.is_dark.unwrap_or_else(|| cx.system_dark()));
    studio.width.set(cx.window_width());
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
    let desk = SplitView::new(page::page(studio, &look, cx))
        .key("desk")
        .pane_keys("no-files", "page-pane", "panel-pane")
        .grip_keys("no-grip", "panel-grip")
        .inspector(
            &studio.shown_panel(),
            |studio: &mut Studio| &mut studio.panel,
            panel::panel(studio, &look),
        );
    let main = col()
        .key("main")
        .w_full()
        .h_full()
        .child(toolbar::toolbar(studio, &look, cx))
        .child(el().w_full().grow(1.0).min_h(0.0).child(motion(desk).build(&split)));
    let whole = SplitView::new(main).sidebar(
        &studio.sidebar,
        |studio: &mut Studio| &mut studio.sidebar,
        sidebar::sidebar(studio, &look, cx, &mut layer),
    );
    let body = el()
        .w_full()
        .h_full()
        .child(motion(whole).build(&split))
        .child(toolbar::sidebar_button(studio, &look, cx));
    rune_kit::root(body, layer).font(crate::theme::BODY).color(look.ink)
}
