//! What is in the window.

mod page;
mod panel;
pub mod preview;
mod sidebar;

use rune::{Color, Cx, El};
use rune_kit::shell::{PaneMotion, SplitView};
use rune_kit::{Kit, Palette};

use crate::studio::Studio;
use crate::theme::Look;

/// How far a page is from the window's edge and from a panel.
const EDGE: f32 = 8.0;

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
    let body = SplitView::new(page::page(studio, &look, cx))
        .sidebar(
            &studio.sidebar,
            |studio: &mut Studio| &mut studio.sidebar,
            sidebar::sidebar(studio, &look, cx, &mut layer),
        )
        .inspector(
            &studio.shown_panel(),
            |studio: &mut Studio| &mut studio.panel,
            panel::panel(studio, &look),
        )
        .titlebar(false)
        .hide_sidebar_toggle()
        .flat_main(true)
        .pane_motion(PaneMotion::new())
        .reduced_motion(cx.is_reduced_motion())
        .region_labels("Files", "About the file")
        .build(&split);
    rune_kit::root(body, layer).font(crate::theme::BODY).color(look.ink)
}
