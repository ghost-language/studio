//! The picker for a colour in the code.

use rune::{El, Key, KeyEvent, Tx, col, el, row};
use rune_kit::{ColorPicker, Hsv, Slider, TextInput};
use studio_core::sprite::Rgba;

use crate::app::App;
use crate::picking::{FIGURES, Picking};
use crate::theme::*;
use crate::view::sprite::srgb;

pub const WIDE: f32 = 240.0;
pub const TALL: f32 = 230.0;

pub fn card(it: &Picking, color: Rgba, look: &Look) -> El {
    let [.., alpha] = color;
    let picker = ColorPicker::new(it.picked)
        .size(WIDE - 22.0, 130.0)
        .on_change(move |app: &mut App, picked: Hsv, _: &mut Tx| app.pick(picked, alpha))
        .build(&look.kit)
        .key("picked")
        .label("Color");
    let picked = it.picked;
    let opacity = Slider::new("picked-alpha", f32::from(alpha))
        .range(0.0..=255.0)
        .step(1.0)
        .label("Opacity")
        .hide_label()
        .fill()
        .on_change(move |app: &mut App, value, _| app.pick(picked, value as u8))
        .build(&look.kit);
    let figures = TextInput::new(&it.typed)
        .label("Hex")
        .text_style(CODE)
        .height(24.0)
        .width(Some(92.0))
        .on_edit_opt(|app: &mut App| app.picking.as_mut().map(|it| &mut it.typed))
        .on_change(|app: &mut App, _: &mut Tx| app.pick_typed())
        .on_key_preview(|app: &mut App, key: &KeyEvent, tx: &mut Tx| {
            let is_done = matches!(key.key, Key::Enter | Key::Escape);
            if is_done {
                app.end_picking(tx);
            }
            is_done
        })
        .build(&look.kit)
        .key(FIGURES);
    let swatch = el().size(24.0, 24.0).radius(6.0).fill(srgb(color)).border(1.0, look.edge);
    let foot = row()
        .w_full()
        .gap(8.0)
        .items_center()
        .child(swatch)
        .child(figures)
        .child(el().grow(1.0).w(0.0).child(opacity));
    col()
        .key("picking")
        .role("dialog")
        .label("Color")
        .w(WIDE)
        .padding(10.0)
        .gap(10.0)
        .child(picker)
        .child(foot)
}
