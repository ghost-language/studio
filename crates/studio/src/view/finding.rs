//! What is over the text while something is looked for: the words, what is written instead of
//! them, and how many there are. Going to a line has a small card on it.

use rune::{El, Key, KeyEvent, TextEdit, Tx, col, el, row, text};
use rune_kit::TextInput;

use super::sprite::toggle;
use crate::finding::Found;
use crate::icons;
use crate::parts::line as words;
use crate::studio::Studio;
use crate::text_act::TextAct;
use crate::theme::*;
use crate::view::code::CODE_FIELD;

/// How wide a field is at most, and how tall.
const WIDE: f32 = 420.0;
const TALL: f32 = 26.0;
/// How wide everything beside a field is.
const BESIDE: f32 = 296.0;

fn input(
    label: &'static str,
    it: &TextEdit,
    edit: impl Fn(&mut Studio) -> &mut TextEdit + 'static,
) -> TextInput {
    TextInput::new(it)
        .label(label)
        .placeholder(label)
        .text_style(BODY)
        .height(TALL)
        .width(None)
        .on_edit(edit)
}

pub fn bar(studio: &Studio, found: &Found, look: &Look) -> El {
    let finding = &studio.finding;
    let act = |key, act: TextAct| {
        look.icon_button(key, act.icon(), act.title(), move |studio, tx| act.run(studio, tx))
            .help_keys(act.keys())
            .disabled(found.all.is_empty())
    };
    let is_replacing = finding.is_replacing;
    let more = if is_replacing { &icons::CHEVRON_DOWN } else { &icons::CHEVRON_RIGHT };
    let more = look
        .icon_button("replace-too", more, "Replace too", |studio, _| {
            studio.finding.is_replacing = !studio.finding.is_replacing;
        })
        .w(20.0);
    let field = input("Find", &finding.words, |studio| &mut studio.finding.words)
        .on_change(|studio: &mut Studio, tx: &mut Tx| studio.look_for_typed(tx))
        .on_key_preview(|studio: &mut Studio, key: &KeyEvent, tx: &mut Tx| {
            match key.key {
                Key::Enter => studio.step_found(!key.mods.shift, tx),
                Key::Escape => studio.end_finding(tx),
                _ => return false,
            }
            true
        })
        .build(&look.kit);
    let search = &finding.search;
    let how = row()
        .gap(1.0)
        .child(toggle(look, "case", &icons::CASE, "Capitals matter", search.is_exact, |it, tx| {
            it.change_search(|it| it.is_exact = !it.is_exact, tx);
        }))
        .child(toggle(
            look,
            "whole",
            &icons::WHOLE_WORD,
            "Only whole words",
            search.is_whole,
            |it, tx| it.change_search(|it| it.is_whole = !it.is_whole, tx),
        ))
        .child(toggle(
            look,
            "pattern",
            &icons::PATTERN,
            "A pattern",
            search.is_pattern,
            |it, tx| it.change_search(|it| it.is_pattern = !it.is_pattern, tx),
        ));
    let count = found.all.len();
    let (said, color) = match (&found.why, found.at) {
        (Some(_), _) => ("Not a pattern".to_owned(), look.red.ink),
        _ if search.words.is_empty() => (String::new(), look.muted),
        _ if count == 0 => ("None".to_owned(), look.red.ink),
        (_, Some(at)) => (format!("{} of {count}", at + 1), look.muted),
        _ => (format!("{count} found"), look.muted),
    };
    let said = row()
        .key("count")
        .role("status")
        .w(76.0)
        .px(4.0)
        .child(words(&said, SMALL, color))
        .help(found.why.clone().unwrap_or_default());
    let is_within = finding.within.is_some();
    let can_within = is_within || studio.text().is_some_and(|it| it.edit.anchor != it.edit.focus);
    let first = row()
        .w_full()
        .gap(4.0)
        .items_center()
        .child(more)
        .child(el().grow(1.0).w(0.0).max_w(WIDE).child(field.key("find-words")))
        .child(
            row()
                .key("looking")
                .gap(4.0)
                .w(BESIDE)
                .items_center()
                .child(how)
                .child(said)
                .child(act("last-found", TextAct::Last))
                .child(act("next-found", TextAct::Next))
                .child(
                    toggle(
                        look,
                        "within",
                        &icons::WITHIN,
                        "Only in what is selected",
                        is_within,
                        |it, tx| {
                            it.turn_within(tx);
                        },
                    )
                    .disabled(!can_within),
                )
                .child(look.icon_button("close-find", &icons::CLOSE, "Close", |studio, tx| {
                    studio.end_finding(tx);
                })),
        );
    let second = is_replacing.then(|| {
        let field = input("Replace with", &finding.with, |it| &mut it.finding.with)
            .on_key_preview(|studio: &mut Studio, key: &KeyEvent, tx: &mut Tx| {
                match key.key {
                    Key::Enter => studio.replace_found(key.mods.alt, tx),
                    Key::Escape => studio.end_finding(tx),
                    _ => return false,
                }
                true
            })
            .build(&look.kit);
        let button = |key, image, label: &str, is_all| {
            look.icon_button(key, image, label, move |studio, tx| studio.replace_found(is_all, tx))
                .disabled(count == 0)
        };
        row()
            .w_full()
            .gap(4.0)
            .items_center()
            .child(el().w(20.0))
            .child(el().grow(1.0).w(0.0).max_w(WIDE).child(field.key("replace-words")))
            .child(
                // As wide as what is beside the field over it.
                row()
                    .key("replacing")
                    .gap(4.0)
                    .w(BESIDE)
                    .child(button("replace-one", &icons::REPLACE, "Replace this one", false))
                    .child(button("replace-all", &icons::REPLACE_ALL, "Replace all of them", true)),
            )
    });
    // It is over the text and not on it, so that it hides nothing.
    col()
        .key("finding")
        .role("search")
        .label("Find in the file")
        .w_full()
        .px(6.0)
        .py(5.0)
        .gap(5.0)
        .border_sides([0.0, 0.0, 1.0, 0.0], look.line)
        .child(first)
        .children(second)
}

/// The field for the number of a line.
pub fn line(studio: &Studio, count: usize, look: &Look) -> Option<El> {
    let typed = studio.finding.line.as_ref()?;
    let field = TextInput::new(typed)
        .label("Line")
        .text_style(BODY)
        .height(TALL)
        .width(None)
        .on_edit_opt(|studio: &mut Studio| studio.finding.line.as_mut())
        .on_change(|studio: &mut Studio, tx: &mut Tx| studio.go_to_typed_line(tx))
        .on_key_preview(|studio: &mut Studio, key: &KeyEvent, tx: &mut Tx| {
            match key.key {
                Key::Enter => studio.go_to_typed_line(tx),
                Key::Escape => {}
                _ => return false,
            }
            studio.finding.line = None;
            tx.focus(CODE_FIELD, false);
            true
        })
        .build(&look.kit);
    let it = row()
        .key("to-line")
        .role("dialog")
        .label("Go to a line")
        .pin(None, Some(8.0), Some(110.0), None)
        .h(TALL + 14.0)
        .pl(12.0)
        .pr(12.0)
        .gap(8.0)
        .items_center()
        .child(text("Line").font(BODY).color(look.ink))
        .child(el().w(90.0).child(field.key("line-field")))
        .child(text(format!("of {count}")).font(SMALL).color(look.muted));
    Some(look.float().into_iter().fold(look.raise(it, BLOCK), El::box_shadow))
}
