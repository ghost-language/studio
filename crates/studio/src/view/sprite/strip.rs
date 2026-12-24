//! The tools, to the right of the canvas.

use rune::{El, PointerButton, Tx, col, el, icon, row, text};
use rune_kit::{Placement, Popover};
use studio_core::sprite::Tool;

use crate::act::about;
use crate::art::{GROUPS, Popup};
use crate::studio::Studio;
use crate::theme::*;

/// How wide the strip is, and how large a tool in it.
const WIDE: f32 = 42.0;
const TOOL: f32 = 30.0;

pub fn strip(studio: &Studio, look: &Look, layer: &mut Vec<El>) -> El {
    let mut strip = col()
        .key("tools")
        .role("toolbar")
        .label("Tools")
        .w(WIDE)
        .h_full()
        .py(6.0)
        .gap(2.0)
        .items_center()
        .fill(look.shell)
        .border_sides([0.0, 0.0, 0.0, 1.0], look.line)
        .scroll(rune::ScrollSpec::default());
    for (at, group) in GROUPS.iter().enumerate() {
        // Choosing, drawing and looking are apart.
        if matches!(at, 2 | 5 | 10) {
            strip = strip.child(el().w(18.0).h(1.0).my(3.0).fill(look.line).a11y_hidden());
        }
        strip = strip.child(tool(studio, look, at, group, layer));
    }
    strip
}

fn tool(studio: &Studio, look: &Look, at: usize, group: &[Tool], layer: &mut Vec<El>) -> El {
    let shown = studio.art.last[at];
    let is_taken = group.contains(&studio.art.tools.tool);
    let (name, image, keys) = about(shown);
    let popup = Popup::Group(at);
    let has_more = group.len() > 1;
    let more = if has_more { "\nPress it again or right-click for more." } else { "" };
    let mut it = row()
        .key(format!("tool {at}"))
        .role("button")
        .label(name)
        .checked(is_taken)
        .help(format!("{name}{more}"))
        .help_keys(keys.map(|it| it.written()))
        .size(TOOL, TOOL)
        .center()
        .radius(CONTROL)
        .pointer_buttons([PointerButton::Secondary])
        .child(icon(image, 16.0).color(if is_taken { look.ink } else { look.soft }))
        .on_press(move |studio: &mut Studio, tx: &mut Tx| {
            // One more press on the tool that is taken shows those it shares its place with.
            if has_more && (is_taken || tx.button() == PointerButton::Secondary) {
                let is_open = studio.art.popup == Some(popup);
                studio.art.popup = (!is_open).then_some(popup);
            } else {
                take(studio, shown);
            }
        });
    if has_more {
        let corner = rune::Shape::new().fill([[0.0, 4.0], [4.0, 0.0], [4.0, 4.0]], look.faint);
        it = it.child(
            el().pin(None, None, Some(3.0), Some(3.0)).size(4.0, 4.0).shape(corner).a11y_hidden(),
        );
    }
    it = if is_taken { look.raise(it, CONTROL) } else { it.hover(look.hover) };
    if !has_more || studio.art.popup != Some(popup) {
        return it;
    }
    let row_of = |tool: &Tool| {
        let (tool, (name, image, keys)) = (*tool, about(*tool));
        let is_it = studio.art.tools.tool == tool;
        row()
            .key(name)
            .role("menuitem")
            .label(name)
            .w_full()
            .h(30.0)
            .px(8.0)
            .gap(9.0)
            .items_center()
            .radius(CONTROL)
            .fill(if is_it { look.select } else { rune::Color::TRANSPARENT })
            .hover(look.hover)
            .child(icon(image, 15.0).color(look.soft).a11y_hidden())
            .child(text(name).font(BODY).color(look.ink))
            .child(el().grow(1.0).min_w(18.0))
            .children(keys.map(|it| look.keycap(&it.written())))
            .on_press(move |studio: &mut Studio| take(studio, tool))
    };
    Popover::new(format!("tools {at}"))
        .label("More tools")
        .trigger(it)
        .placement(Placement::LeftStart)
        .gutter(8.0)
        .padding(5.0)
        .open(true)
        .on_close(|studio: &mut Studio| studio.art.popup = None)
        .child(col().min_w(190.0).children(group.iter().map(row_of)))
        .build(&look.kit, layer)
}

fn take(studio: &mut Studio, tool: Tool) {
    studio.change_sprite(|editor, art| {
        editor.document.finish_with(Some(&art.tools));
        art.take(tool);
    });
}
