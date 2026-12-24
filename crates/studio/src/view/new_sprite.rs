//! What asks for the name and the size of a new sprite, and what becomes of unsaved changes.

use rune::{El, Key, KeyEvent, Tx, col, el, row, text};
use rune_kit::{Button, ButtonVariant, Dialog, TextInput};
use studio_core::sprite::{ENDING, MOST_SIDE};

use super::sprite::{Number, number};
use crate::icons;
use crate::parts::line;
use crate::studio::Studio;
use crate::theme::*;

/// The sizes that are offered.
const SIZES: [i32; 6] = [8, 16, 24, 32, 48, 64];

fn button(
    name: &'static str,
    variant: ButtonVariant,
    look: &Look,
    act: impl Fn(&mut Studio, &mut Tx) + 'static,
) -> El {
    Button::new(name).variant(variant).on_press(act).build(&look.kit).key(name)
}

pub fn new_sprite(studio: &Studio, look: &Look, layer: &mut Vec<El>) {
    let input = TextInput::new(&studio.typed)
        .label("Name")
        .placeholder("hero")
        .invalid(studio.no_game.is_some())
        .width(None)
        .on_edit(|studio: &mut Studio| &mut studio.typed)
        .on_change(|studio: &mut Studio, _| {
            let is_typed = !studio.typed.text.trim().is_empty();
            studio.no_game = studio.why_no_sprite().filter(|_| is_typed);
        })
        .on_key_preview(|studio: &mut Studio, key: &KeyEvent, tx: &mut Tx| {
            let is_enter = key.key == Key::Enter;
            if is_enter {
                studio.make_sprite(tx);
            }
            is_enter
        })
        .build(&look.kit)
        .key("typed");
    let entry = |name: &str| {
        row()
            .w_full()
            .min_h(48.0)
            .px(14.0)
            .gap(12.0)
            .items_center()
            .child(row().w(52.0).child(text(name).font(BODY).color(look.ink)))
    };
    let folder = studio.sprites_folder();
    let folder = if folder.is_empty() { "The game's folder" } else { &folder };
    let side = |part: usize| {
        let it = Number {
            key: ["new-width", "new-height"][part],
            name: ["Width", "Height"][part],
            value: studio.art.new_size[part],
            range: [1, MOST_SIDE],
            wide: 78.0,
            unit: "px",
        };
        number(studio, look, it, move |studio, value| studio.art.new_size[part] = value)
    };
    let fields = look.group([
        entry("Name").child(el().grow(1.0).w(0.0).child(input)),
        entry("In").child(row().grow(1.0).w(0.0).child(line(folder, BODY, look.muted))),
        entry("Size").child(side(0)).child(text("×").font(BODY).color(look.muted)).child(side(1)),
    ]);
    let size = |side: i32| {
        let is_it = studio.art.new_size == [side, side];
        let name = format!("{side} × {side}");
        // The square is as large as the sprite is beside the others.
        let square = 6.0 + side as f32 * 0.4;
        let color = if is_it { look.blue.ink } else { look.faint };
        let it = col()
            .key(name.clone())
            .role("radio")
            .label(name.clone())
            .checked(is_it)
            .grow(1.0)
            .h(66.0)
            .items_center()
            .radius(CONTROL)
            .child(
                row()
                    .h(42.0)
                    .center()
                    .child(el().size(square, square).radius(2.0).border(1.5, color)),
            )
            .child(text(name).font(SMALL).color(if is_it { look.ink } else { look.muted }))
            .on_press(move |studio: &mut Studio| studio.art.new_size = [side, side]);
        if is_it { look.raise(it, CONTROL) } else { it.hover(look.hover) }
    };
    let sizes = row()
        .key("sizes")
        .role("radiogroup")
        .label("Size")
        .w_full()
        .gap(4.0)
        .children(SIZES.map(size));
    let (words, color) = match &studio.no_game {
        Some(why) => (why.clone(), look.red.ink),
        None => {
            let name = studio.typed.text.trim();
            let name = if name.is_empty() { "hero" } else { name };
            (format!("{name}.{ENDING}, and {name}.png for the game"), look.muted)
        }
    };
    let mut said = line(&words, SMALL, color).key("no-game");
    if studio.no_game.is_some() {
        said = said.role("alert");
    }
    let foot = row()
        .w_full()
        .gap(8.0)
        .items_center()
        .child(row().grow(1.0).w(0.0).child(said))
        .child(button("Cancel", ButtonVariant::Neutral, look, |studio, tx| {
            studio.show_over(None, tx);
        }))
        .child(button("Make it", ButtonVariant::Contrast, look, Studio::make_sprite));
    let hero =
        look.hero(&icons::PENCIL, PURPLE, "New sprite", "With layers, frames and animations.");
    Dialog::new("new-sprite", "New sprite")
        .open(true)
        .header(false)
        .fit()
        .width(480.0)
        .on_close_tx(|studio: &mut Studio, tx| studio.show_over(None, tx))
        .child(
            col()
                .w_full()
                .px(24.0)
                .pt(28.0)
                .pb(20.0)
                .gap(20.0)
                .child(hero)
                .child(fields)
                .child(sizes)
                .child(foot),
        )
        .build(&look.kit, layer);
}

/// Asks what is to become of the changes in files that are to be closed.
pub fn closing(studio: &Studio, look: &Look, layer: &mut Vec<El>) {
    let Some(paths) = &studio.closing else { return };
    let unsaved = studio.unsaved(paths);
    let title = match &*unsaved {
        [one] => format!("Save the changes in {}?", one.name()),
        all => format!("Save the changes in {} files?", all.len()),
    };
    let about = match &*unsaved {
        [_] => "They are lost if you don't.".to_owned(),
        all => all.iter().map(|it| it.name()).collect::<Vec<_>>().join(", "),
    };
    let foot = row()
        .w_full()
        .gap(8.0)
        .items_center()
        .child(button("Don't save", ButtonVariant::Neutral, look, |studio, _| {
            studio.answer_closing(Some(false));
        }))
        .child(el().grow(1.0))
        .child(button("Cancel", ButtonVariant::Neutral, look, |studio, _| {
            studio.answer_closing(None);
        }))
        .child(button("Save", ButtonVariant::Contrast, look, |studio, _| {
            studio.answer_closing(Some(true));
        }));
    Dialog::new("closing", title.clone())
        .open(true)
        .header(false)
        .fit()
        .width(400.0)
        .on_close(|studio: &mut Studio| studio.answer_closing(None))
        .child(
            col()
                .w_full()
                .px(20.0)
                .pt(26.0)
                .pb(18.0)
                .gap(22.0)
                .child(look.hero(&icons::SAVE, ORANGE, &title, &about))
                .child(foot),
        )
        .build(&look.kit, layer);
}
