//! The palette: every file, command and game, found by typing some of its name.

use std::borrow::Cow;
use std::path::PathBuf;
use std::rc::Rc;

use rune::{El, GrowthSpec, Icon, Key, KeyEvent, ScrollSpec, Tx, col, el, icon, row, text};
use rune_kit::{Dialog, TextInput};
use studio_core::code::{Entry, fit};
use studio_core::{File, rank};

use super::sidebar::{icon_of, name_of};
use super::suggesting;
use crate::commands::Command;
use crate::icons;
use crate::parts::line;
use crate::studio::Studio;
use crate::text::TextEditor;
use crate::theme::*;

const ROW: f32 = 36.0;
/// Nobody looks further than this.
const MOST: usize = 200;

/// Something that can be chosen.
#[derive(Clone, Debug, PartialEq)]
pub enum Found {
    Command(Command),
    File(File),
    Game(PathBuf),
    /// Something that the program declares that is open, by its place among all of that.
    Name(usize, Rc<Vec<Entry>>),
}

impl Found {
    /// What it is one of.
    fn kind(&self) -> &'static str {
        match self {
            Found::Command(_) => "Commands",
            Found::File(_) => "Files",
            Found::Game(_) => "Games",
            Found::Name(..) => "In this file",
        }
    }

    fn key(&self) -> String {
        match self {
            Found::Command(command) => format!("do {command:?}"),
            Found::File(file) => format!("open {}", file.path),
            Found::Game(folder) => format!("play {}", folder.display()),
            Found::Name(at, _) => format!("go to {at}"),
        }
    }
}

/// What fits what is typed, the best first.
pub fn found(studio: &Studio) -> Vec<Found> {
    let typed = &studio.typed.text;
    if let Some(typed) = typed.strip_prefix('@') {
        return names(studio, typed);
    }
    let mut all = Vec::new();
    let mut add = |rank: Option<u8>, make: &dyn Fn() -> Found| {
        if let Some(rank) = rank {
            all.push((rank, make()));
        }
    };
    // The one that opened this does nothing in it.
    let can = |it: &Command| *it != Command::Find && it.can(studio);
    let (acts, commands): (Vec<_>, Vec<_>) = Command::all()
        .filter(can)
        .partition(|it| matches!(it, Command::Sprite(_) | Command::Map(_) | Command::Text(_)));
    let command = |it: Command| (rank(typed, it.name(studio), ""), Found::Command(it));
    for (rank, found) in commands.into_iter().map(command) {
        add(rank, &|| found.clone());
    }
    for file in studio.project.iter().flat_map(|project| &project.files) {
        add(rank(typed, file.name(), file.folder()), &|| Found::File(file.clone()));
    }
    for game in studio.settings.games.iter().skip(usize::from(studio.project.is_some())) {
        add(rank(typed, &name_of(game), "open game"), &|| Found::Game(game.clone()));
    }
    // There are many of these, so that they come after all that is there in every game.
    for (rank, found) in acts.into_iter().map(command) {
        add(rank, &|| found.clone());
    }
    // Those that fit as well stay in this order.
    all.sort_by_key(|(rank, _)| *rank);
    all.into_iter().take(MOST).map(|(_, found)| found).collect()
}

/// What the program declares that is open.
fn names(studio: &Studio, typed: &str) -> Vec<Found> {
    let Some(all) = studio.text().map(TextEditor::outline) else { return Vec::new() };
    let fits = |(at, entry): (usize, &Entry)| Some((fit(typed.trim(), &entry.meaning.name)?.0, at));
    let mut found: Vec<(u32, usize)> = all.iter().enumerate().filter_map(fits).collect();
    if !typed.trim().is_empty() {
        found.sort_by_key(|it| it.0);
    }
    found.into_iter().map(|it| Found::Name(it.1, Rc::clone(&all))).collect()
}

fn choose(studio: &mut Studio, found: Option<Found>, tx: &mut Tx) {
    let Some(found) = found else { return };
    studio.show_over(None, tx);
    match found {
        Found::Command(command) => command.run(studio, tx),
        Found::File(file) => studio.open_file(&file),
        Found::Game(folder) => studio.open_project(&folder),
        Found::Name(at, all) => {
            let (path, range) = all[at].meaning.at.clone().unwrap_or_default();
            studio.go_and_remember(&path, range, tx);
        }
    }
}

/// The keys that go through the list while something is typed.
fn on_key(studio: &mut Studio, key: &KeyEvent, tx: &mut Tx) -> bool {
    let found = found(studio);
    let last = found.len().saturating_sub(1);
    let at = studio.chosen.min(last);
    studio.chosen = match key.key {
        Key::Up => at.checked_sub(1).unwrap_or(last),
        Key::Down if at == last => 0,
        Key::Down => at + 1,
        Key::PageUp => at.saturating_sub(8),
        Key::PageDown => (at + 8).min(last),
        Key::Enter => {
            choose(studio, found.into_iter().nth(at), tx);
            return true;
        }
        _ => return false,
    };
    if let Some(found) = found.get(studio.chosen) {
        tx.scroll_into_view_in("found", found.key());
    }
    true
}

pub fn palette(studio: &Studio, look: &Look, layer: &mut Vec<El>) {
    let input = TextInput::new(&studio.typed)
        .label("Find a file or a command")
        .placeholder("Find a file or a command")
        .leading_icon(&icons::SEARCH)
        .leading_icon_size(16.0)
        .plain()
        .width(None)
        .height(48.0)
        .on_edit(|studio: &mut Studio| &mut studio.typed)
        .on_change(|studio: &mut Studio, tx: &mut Tx| {
            studio.chosen = 0;
            tx.scroll_to_instant("found", 0.0, 0.0);
        })
        .on_key_preview(on_key)
        .build(&look.kit)
        .key("typed");
    let found = Rc::new(found(studio));
    let list = if found.is_empty() {
        let nothing = text("Nothing is called that").font(BODY).color(look.faint);
        row().w_full().grow(1.0).px(16.0).pt(14.0).child(nothing)
    } else {
        let (keys, rows, look) = (Rc::clone(&found), Rc::clone(&found), Look::of(look.is_dark));
        let rows = col()
            .key("found-rows")
            .role("listbox")
            .label("What is found")
            .w_full()
            .padding(6.0)
            .growth(GrowthSpec::default())
            .virtual_rows(
                found.len(),
                ROW,
                move |_: &Studio, at| Cow::Owned(keys[at].key()),
                move |studio: &Studio, at| {
                    let it = &rows[at];
                    let entry = entry(studio, it, at == studio.chosen.min(rows.len() - 1), &look);
                    // What fits best is first once something is typed, whatever it is.
                    let is_first = at == 0 || rows[at - 1].kind() != it.kind();
                    let is_told =
                        is_first && (studio.typed.text.is_empty() || studio.typed.text == "@");
                    let kind = is_told.then(|| {
                        let kind = text(it.kind()).font(HEADING).color(look.muted).a11y_hidden();
                        kind.key("kind").px(10.0).pt(if at == 0 { 6.0 } else { 14.0 }).pb(6.0)
                    });
                    col().w_full().children(kind).child(entry.key("it"))
                },
            );
        col()
            .key("found")
            .w_full()
            .grow(1.0)
            .min_h(0.0)
            .scroll(ScrollSpec::default())
            .scroll_margin(6.0)
            .child(rows)
    };
    Dialog::new("palette", "Find a file or a command")
        .open(true)
        .header(false)
        .width(560.0)
        .height(460.0)
        .on_close_tx(|studio: &mut Studio, tx| studio.show_over(None, tx))
        .child(
            col()
                .w_full()
                .h_full()
                .child(row().w_full().px(8.0).child(el().grow(1.0).child(input)))
                .child(look.rule())
                .child(list)
                .child(look.rule())
                .child(hints(look)),
        )
        .build(&look.kit, layer);
}

/// The keys that work here.
fn hints(look: &Look) -> El {
    let hint = |keys: &[&'static Icon], words: &str| {
        let key = |image: &&'static Icon| {
            row()
                .size(18.0, 18.0)
                .center()
                .radius(4.0)
                .border(1.0, look.line)
                .child(icon(image, 11.0).color(look.soft))
        };
        row()
            .gap(4.0)
            .items_center()
            .children(keys.iter().map(key))
            .child(text(words).font(SMALL).color(look.muted).ml(2.0))
    };
    row()
        .w_full()
        .h(38.0)
        .px(14.0)
        .gap(16.0)
        .items_center()
        .child(hint(&[&icons::UP, &icons::DOWN], "Choose"))
        .child(hint(&[&icons::ENTER], "Open"))
        .child(el().grow(1.0))
        .child(look.key_in("Esc", look.soft))
        .child(text("Close").font(SMALL).color(look.muted).ml(-10.0))
        .a11y_hidden()
}

/// Something that the program declares, as far in as it is there.
fn declared(studio: &Studio, found: &Found, entry: &Entry, is_chosen: bool, look: &Look) -> El {
    let (meaning, found) = (&entry.meaning, found.clone());
    let (image, color) = suggesting::kind(meaning.sort, look);
    // What fits what is typed isn't in order any more, so that nothing would say what it is in.
    let is_listed = studio.typed.text.trim() == "@";
    let indent = if is_listed { entry.depth as f32 * 20.0 } else { 0.0 };
    let at = meaning.at.as_ref().map_or(0, |it| it.1.start);
    let number = studio.text().map_or(0, |it| it.known().line_of(at)) + 1;
    let more = if is_listed { String::new() } else { meaning.of.clone() };
    let words = if meaning.written.is_empty() { &meaning.name } else { &meaning.written };
    let it = row()
        .role("option")
        .label(meaning.name.clone())
        .checked(is_chosen)
        .w_full()
        .h(ROW)
        .pl(12.0 + indent)
        .pr(10.0)
        .gap(10.0)
        .radius(CONTROL)
        .items_center()
        .child(icon(image, 15.0).color(color).a11y_hidden())
        .child(line(words, CODE, look.ink))
        .child(el().grow(1.0).min_w(8.0))
        .child(line(&more, SMALL, look.muted))
        .child(text(number.to_string()).font(SMALL).color(look.faint));
    let it = if is_chosen { it.fill(look.select) } else { it.hover(look.hover) };
    it.on_press(move |studio: &mut Studio, tx: &mut Tx| choose(studio, Some(found.clone()), tx))
}

fn entry(studio: &Studio, found: &Found, is_chosen: bool, look: &Look) -> El {
    let (image, name, more, keys) = match found {
        Found::Command(it) => (it.icon(), it.name(studio).to_owned(), String::new(), it.keys()),
        Found::File(it) => (icon_of(it), it.name().to_owned(), it.folder().to_owned(), None),
        Found::Game(it) => (&icons::GAME, name_of(it), "Game".to_owned(), None),
        Found::Name(at, all) => return declared(studio, found, &all[*at], is_chosen, look),
    };
    let found = found.clone();
    let mut it = row()
        .role("option")
        .label(name.clone())
        .checked(is_chosen)
        .w_full()
        .h(ROW)
        .px(10.0)
        .gap(10.0)
        .radius(CONTROL)
        .items_center()
        .child(look.tile(image))
        .child(line(&name, BODY, look.ink))
        .child(el().grow(1.0).min_w(8.0))
        .child(line(&more, SMALL, look.faint));
    if let Some(keys) = keys {
        it = it.child(look.keycap(&keys));
    }
    it = if is_chosen { it.fill(look.select) } else { it.hover(look.hover) };
    it.on_press(move |studio: &mut Studio, tx: &mut Tx| choose(studio, Some(found.clone()), tx))
}
