//! What is in the file that is open: what a program declares, or the headings of a page.

use rune::{El, TextStyle, Tx, col, icon, row, text};
use studio_core::code::Entry;
use studio_core::{Heading, headings};

use crate::files::Content;
use crate::parts::line;
use crate::studio::Studio;
use crate::text::TextEditor;
use crate::theme::*;
use crate::view::document::heading_key;
use crate::view::{docs, suggesting};

/// How tall a row is, and how far one is in for each that it is in.
const ROW: f32 = 25.0;
const STEP: f32 = 13.0;

pub fn outline(studio: &Studio, look: &Look) -> El {
    if let Some(reading) = studio.reading() {
        return docs::contents(reading, look);
    }
    let Some(Content::Text(editor)) = studio.opened().map(|it| &it.content) else {
        return col();
    };
    let is_page = studio.tabs.shown().is_some_and(|it| it.is_page());
    let line = editor.known().line_of(editor.edit.focus);
    let rows: Vec<El> = if editor.is_ghost() {
        let all = editor.outline();
        // The innermost one that the caret is in.
        let caret = editor.edit.focus;
        let here = all.iter().rposition(|it| it.whole.start <= caret && caret <= it.whole.end);
        all.iter().enumerate().map(|(at, it)| declared(at, it, Some(at) == here, look)).collect()
    } else {
        let all = headings(editor.text());
        let above = |it: &Heading| editor.known().line_of(it.at) <= line;
        let here = all.iter().rposition(above).filter(|_| !is_page);
        all.iter().enumerate().map(|(at, it)| headed(it, is_page, Some(at) == here, look)).collect()
    };
    if rows.is_empty() {
        let nothing =
            if editor.is_ghost() { "It declares nothing yet." } else { "It has no headings yet." };
        return col().px(super::ROW).child(text(nothing).font(BODY).color(look.faint).wrap());
    }
    col().key("outline").role("tree").label("Outline").focus_group().w_full().children(rows)
}

fn entry(key: String, name: &str, depth: usize, is_here: bool, look: &Look) -> El {
    let it = row()
        .key(key)
        .role("treeitem")
        .label(name.to_owned())
        .level(depth as u32 + 1)
        .checked(is_here)
        .w_full()
        .h(ROW)
        .pl(8.0 + depth as f32 * STEP)
        .pr(8.0)
        .gap(8.0)
        .radius(CONTROL)
        .items_center()
        .focusable(true);
    if is_here { it.fill(look.select) } else { it.hover(look.hover) }
}

/// Something that a program declares, with what it takes.
fn declared(at: usize, it: &Entry, is_here: bool, look: &Look) -> El {
    let meaning = &it.meaning;
    let (image, color) = suggesting::kind(meaning.sort, look);
    let (path, range) = meaning.at.clone().unwrap_or_default();
    // What a function takes is quieter than its name, and so is what a field begins with.
    let after = meaning.written.find(&meaning.name).map(|it| it + meaning.name.len());
    let rest = after.and_then(|it| meaning.written.get(it..)).unwrap_or_default().trim_end();
    let is_told = rest.starts_with('(') || rest.starts_with(" = ");
    let rest = if is_told { rest } else { "" };
    let ink = if is_here || it.depth == 0 { look.ink } else { look.soft };
    let small = TextStyle { size: 11.5, ..CODE };
    entry(format!("outline {at}"), &meaning.name, it.depth, is_here, look)
        .child(icon(image, 14.0).color(color).a11y_hidden())
        .child(
            row()
                .grow(1.0)
                .w(0.0)
                .child(text(meaning.name.clone()).font(CODE).color(ink))
                .child(line(rest, small, look.faint)),
        )
        .on_press(move |studio: &mut Studio, tx: &mut Tx| {
            studio.go_and_remember(&path, range.clone(), tx);
        })
}

/// A heading. On the page that somebody reads it is scrolled to, and in its source the caret goes
/// there.
fn headed(it: &Heading, is_page: bool, is_here: bool, look: &Look) -> El {
    let (font, color) = match it.depth {
        0 => (TITLE, look.ink),
        1 => (BODY, look.ink),
        _ => (BODY, look.muted),
    };
    let at = it.at;
    entry(format!("outline {at}"), &it.words, it.depth.saturating_sub(1), is_here, look)
        .child(line(&it.words, font, color))
        .on_press(move |studio: &mut Studio, tx: &mut Tx| {
            if is_page {
                return tx.scroll_key_to(heading_key(at), 24.0);
            }
            let path = studio.text().map(|it: &TextEditor| it.path.clone());
            if let Some(path) = path {
                studio.go_and_remember(&path, at..at, tx);
            }
        })
}
