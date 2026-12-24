//! The sidebar: the files of the game, a field to find one, and the game's own menu.

use std::borrow::Cow;
use std::rc::Rc;

use rune::{Cx, El, GrowthSpec, Icon, ScrollFade, ScrollSpec, col, el, icon, row, text};
use rune_kit::{Menu, MenuItem, Placement, TextInput};
use studio_core::{File, Kind};

use crate::icons;
use crate::parts::{command, line};
use crate::studio::Studio;
use crate::theme::*;

pub fn sidebar(studio: &Studio, look: &Look, cx: &Cx<Studio>, layer: &mut Vec<El>) -> El {
    let k = &look.kit;
    let search = TextInput::new(&studio.find)
        .label("Find a file")
        .placeholder("Find a file")
        .leading_icon(&icons::SEARCH)
        .leading_icon_size(15.0)
        .width(None)
        .height(30.0)
        .trailing(look.keycap(&command("K")))
        .on_edit(|studio: &mut Studio| &mut studio.find)
        .build(k)
        .key("find");
    col()
        .key("sidebar")
        .w_full()
        .h_full()
        .child(top(look, cx))
        .child(el().px(10.0).pb(12.0).w_full().child(search))
        .child(list(studio, look))
        .child(foot(studio, look, layer))
}

/// The logo and the name, which leave room for the buttons of a window on a Mac.
fn top(look: &Look, cx: &Cx<Studio>) -> El {
    row()
        .key("top")
        .w_full()
        .h(50.0)
        .pl(16.0_f32.max(cx.titlebar_inset() + 8.0))
        .pr(7.0)
        .items_center()
        .window_drag()
        .child(icon(&icons::LOGO, 18.0).color(look.ink).a11y_hidden())
        .child(text("Studio").font(BRAND).color(look.ink).ml(7.0))
        .child(el().grow(1.0))
        .child(look.icon_button(
            "close-sidebar",
            &icons::SIDE_LEFT,
            "Hide the files",
            |studio, _| {
                studio.sidebar.toggle();
            },
        ))
}

/// The icon of a kind of file.
pub fn icon_of(kind: Kind) -> &'static Icon {
    match kind {
        Kind::Code => &icons::CODE,
        Kind::Picture => &icons::PICTURE,
        Kind::Sound => &icons::SOUND,
        Kind::Data => &icons::DATA,
        Kind::Other => &icons::FILE,
    }
}

/// What is in the list.
enum Entry {
    Title(Kind),
    File(File),
}

/// The files, under what they are.
fn list(studio: &Studio, look: &Look) -> El {
    let Some(project) = &studio.project else { return el().grow(1.0) };
    let found = project.find(&studio.find.text);
    if found.is_empty() {
        let nothing = text("No file is called that").font(BODY).color(look.faint);
        return row().grow(1.0).w_full().px(16.0).pt(6.0).child(nothing);
    }
    let mut entries = Vec::with_capacity(found.len() + Kind::ALL.len());
    let mut last = None;
    for file in found {
        if last.replace(file.kind) != Some(file.kind) {
            entries.push(Entry::Title(file.kind));
        }
        entries.push(Entry::File(file.clone()));
    }
    let entries = Rc::new(entries);
    let (keys, count) = (Rc::clone(&entries), entries.len());
    let look = Look::of(look.is_dark);
    let rows = col()
        .key("files")
        .role("list")
        .label("Files")
        .focus_group()
        .w_full()
        .px(10.0)
        .pb(8.0)
        .growth(GrowthSpec::default())
        .virtual_rows(
            count,
            30.0,
            move |_: &Studio, at| match &keys[at] {
                Entry::Title(kind) => Cow::Borrowed(kind.title()),
                Entry::File(file) => Cow::Owned(file.path.clone()),
            },
            move |studio: &Studio, at| match &entries[at] {
                Entry::Title(kind) => title(*kind, at == 0, &look),
                Entry::File(file) => file_row(studio, file, &look),
            },
        );
    col()
        .key("list")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .scroll(ScrollSpec::default())
        .scroll_fade(ScrollFade::strength(24.0))
        .child(rows)
}

fn title(kind: Kind, is_first: bool, look: &Look) -> El {
    row()
        .w_full()
        .h(if is_first { 28.0 } else { 40.0 })
        .pt(if is_first { 0.0 } else { 12.0 })
        .px(6.0)
        .items_center()
        .child(text(kind.title()).font(SMALL).color(look.faint))
}

fn file_row(studio: &Studio, file: &File, look: &Look) -> El {
    let is_chosen = studio.opened.as_ref().is_some_and(|opened| opened.file.path == file.path);
    let (style, color) = if is_chosen { (TITLE, look.ink) } else { (BODY, look.soft) };
    let image = icon(icon_of(file.kind), 16.0).color(color).a11y_hidden();
    let mut it = row()
        .role("listitem")
        .label(file.path.clone())
        .w_full()
        .h(30.0)
        .px(6.0)
        .gap(8.0)
        .radius(CONTROL)
        .items_center()
        .focusable(true)
        .checked(is_chosen)
        .child(image)
        .child(line(file.name(), style, color))
        .child(el().grow(1.0))
        .child(line(file.folder(), SMALL, look.faint));
    it = if is_chosen { it.fill(look.select) } else { it.hover(look.hover) };
    let file = file.clone();
    it.on_press(move |studio: &mut Studio| studio.open_file(&file))
}

/// The menu of the game that is open, and the button that changes the theme.
fn foot(studio: &Studio, look: &Look, layer: &mut Vec<El>) -> El {
    let name = studio.project.as_ref().map_or("No game", |project| &project.name);
    let trigger = row()
        .key("game")
        .role("button")
        .label(format!("{name}, the game"))
        .h(34.0)
        .px(6.0)
        .gap(8.0)
        .radius(CONTROL)
        .items_center()
        .shrink()
        .min_w(0.0)
        .focusable(true)
        .hover(look.hover)
        .child(icon(&icons::FOLDER, 16.0).color(look.soft))
        .child(line(name, TITLE, look.ink))
        .child(icon(&icons::UP_DOWN, 13.0).color(look.muted));
    let mut menu = Menu::new("game-menu")
        .label("The game")
        .trigger(trigger)
        .placement(Placement::TopStart)
        .min_width(236.0)
        .open(studio.is_menu_open)
        .on_toggle(|studio: &mut Studio| studio.is_menu_open = !studio.is_menu_open)
        .on_close(|studio: &mut Studio| studio.is_menu_open = false)
        .item(
            MenuItem::new("Open a game…")
                .icon(&icons::FOLDER_OPEN)
                .shortcut(command("O"))
                .on_select_tx(|studio: &mut Studio, tx| studio.ask_for_project(tx)),
        );
    if let Some(project) = &studio.project {
        let folder = project.folder.clone();
        menu = menu
            .item(
                MenuItem::new("Read the folder again")
                    .icon(&icons::AGAIN)
                    .shortcut(command("R"))
                    .on_select(|studio: &mut Studio| studio.read_again()),
            )
            .separator()
            .item(
                MenuItem::new("Show the folder")
                    .icon(&icons::OPEN_OUTSIDE)
                    .on_select_tx(move |studio: &mut Studio, tx| studio.open_outside(&folder, tx)),
            );
    }
    let is_dark = look.is_dark;
    row()
        .key("foot")
        .w_full()
        .h(50.0)
        .px(10.0)
        .gap(8.0)
        .items_center()
        .child(menu.build(&look.kit, layer))
        .child(el().grow(1.0))
        .child(look.icon_button("theme", &icons::CONTRAST, "Dark or light", move |studio, tx| {
            studio.change_theme(is_dark, tx);
        }))
}
