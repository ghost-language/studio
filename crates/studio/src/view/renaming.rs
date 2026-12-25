//! The card at the caret that asks for another name.

use rune::{El, Key, KeyEvent, Tx, col, el, row, text};
use rune_kit::TextInput;
use studio_core::code::Uses;

use crate::app::App;
use crate::parts::{line, sentence};
use crate::renaming::{Card, NAME};
use crate::theme::*;
use crate::view::docs::plain;

pub const WIDE: f32 = 300.0;
/// About how tall it is.
pub const TALL: f32 = 80.0;

pub fn card(app: &App, card: &Card, look: &Look) -> El {
    let field = TextInput::new(&app.renaming.typed)
        .label("New name")
        .placeholder("New name")
        .text_style(CODE)
        .height(28.0)
        .width(None)
        .on_edit(|app: &mut App| &mut app.renaming.typed)
        .on_change(|app: &mut App, _| app.new_name_typed())
        .on_key_preview(|app: &mut App, key: &KeyEvent, tx: &mut Tx| {
            match key.key {
                Key::Enter => app.rename_now(tx),
                Key::Escape => app.end_renaming(tx),
                _ => return false,
            }
            true
        })
        .build(&look.kit)
        .key(NAME);
    let (said, color) = match (&card.why, &card.found) {
        (Some(why), _) | (None, Some(Err(why))) => (says(app, why), look.red.ink),
        (None, None) => ("Finding references…".to_owned(), look.muted),
        (None, Some(Ok(uses))) => match &uses.why_not {
            Some(why) => (says(app, why), look.red.ink),
            None if app.is_renaming() => ("Renaming…".to_owned(), look.muted),
            None => (counted(uses), look.muted),
        },
    };
    let is_ready = matches!(&card.found, Some(Ok(uses)) if uses.why_not.is_none());
    let foot = row()
        .w_full()
        .gap(8.0)
        .items_start()
        .child(
            text(said)
                .key("rename-says")
                .role("status")
                .font(SMALL)
                .color(color)
                .wrap()
                .w(0.0)
                .grow(1.0),
        )
        .children((is_ready && card.why.is_none()).then(|| look.keycap("↵")));
    let maybe = card.found.as_ref().and_then(|it| it.as_ref().ok()).map_or(0, |it| it.maybe.len());
    let maybe = (is_ready && maybe > 0).then(|| {
        let words = format!("Possible matches: {maybe}");
        row()
            .key("maybe")
            .w_full()
            .gap(8.0)
            .items_center()
            .help("The type isn't known here, so these can't be matched for certain.")
            .child(el().grow(1.0).w(0.0).child(line(&words, SMALL, look.soft)))
            .child(
                look.switch(card.with_maybe, "Rename possible matches too", |app| {
                    if let Some(card) = &mut app.renaming.card {
                        card.with_maybe = !card.with_maybe;
                    }
                })
                .key("rename-maybe"),
            )
    });
    col()
        .key("rename")
        .role("dialog")
        .label("Rename")
        .w(WIDE)
        .padding(8.0)
        .gap(8.0)
        .child(field)
        .children(maybe)
        .child(foot)
}

fn counted(uses: &Uses) -> String {
    let some =
        |count: usize, one: &str| format!("{count} {one}{}", if count == 1 { "" } else { "s" });
    format!("{} in {}", some(uses.sure.len(), "reference"), some(uses.files(), "file"))
}

/// Why it can't be done, as a sentence. One that begins with a name leaves that as it is.
fn says(app: &App, why: &str) -> String {
    let typed = &app.renaming.typed.text;
    let is_name = !typed.is_empty() && why.starts_with(typed.as_str());
    plain(&if is_name { why.to_owned() } else { sentence(why) })
}
