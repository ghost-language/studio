//! A field with words in a panel. It is only shown until it is pressed, and then typed into.

use rune::{El, Key, KeyEvent, Tx, row};
use rune_kit::TextInput;

use crate::parts::line;
use crate::studio::Studio;
use crate::theme::*;

/// How tall it is.
const TALL: f32 = 24.0;

/// A field that is known by a key. `set` takes what was typed.
pub fn field(
    studio: &Studio,
    look: &Look,
    key: &str,
    label: &str,
    value: &str,
    set: impl Fn(&mut Studio, &str) + Clone + 'static,
) -> El {
    if studio.art.typing.as_deref() != Some(key) {
        let words = if value.is_empty() {
            line(label, SMALL, look.faint)
        } else {
            line(value, SMALL, look.ink)
        };
        let (name, value) = (key.to_owned(), value.to_owned());
        return row()
            .key(key.to_owned())
            .role("button")
            .label(label.to_owned())
            .help(label.to_owned())
            .w_full()
            .h(TALL)
            .px(7.0)
            .items_center()
            .radius(6.0)
            .border(1.0, look.line)
            .hover(look.hover)
            .child(words.grow(1.0))
            .on_press(move |studio: &mut Studio, tx: &mut Tx| {
                studio.art.begin_typing(&name, &value);
                tx.focus_when_shown("typed-field", true);
            });
    }
    let end = {
        let key = key.to_owned();
        move |studio: &mut Studio| {
            // It ends once: closing the field takes the keys from it as well.
            if studio.art.typing.as_deref() == Some(&key) {
                studio.art.typing = None;
                let words = studio.art.words.text.trim().to_owned();
                set(studio, &words);
            }
        }
    };
    let done = end.clone();
    TextInput::new(&studio.art.words)
        .label(label.to_owned())
        .text_style(SMALL)
        .height(TALL)
        .width(None)
        .on_edit(|studio: &mut Studio| &mut studio.art.words)
        .on_key_preview(move |studio: &mut Studio, key: &KeyEvent, tx: &mut Tx| {
            match key.key {
                Key::Enter => done(studio),
                Key::Escape => studio.art.typing = None,
                _ => return false,
            }
            // The keys are the canvas's again.
            tx.blur();
            true
        })
        .build(&look.kit)
        .key("typed-field")
        .on_focus_within_change(move |studio: &mut Studio, is_in, _: &mut Tx| {
            if !is_in {
                end(studio);
            }
        })
        .w_full()
}
