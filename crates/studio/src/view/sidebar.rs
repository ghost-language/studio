//! The sidebar: the files of the game, what finds one, and the game's own menu.

use std::borrow::Cow;
use std::path::Path;
use std::rc::Rc;

use rune::{Cx, El, GrowthSpec, Icon, ScrollFade, ScrollSpec, Tx, col, el, icon, row, text};
use rune_kit::{Menu, MenuItem, Placement};
use studio_core::{File, Kind, Project, Row};

use super::toolbar::{TALL, after_button};
use crate::commands::Command;
use crate::docs;
use crate::icons;
use crate::parts::line;
use crate::studio::Studio;
use crate::theme::*;

/// How tall a row is, and how far one is in for each folder.
const ROW: f32 = 26.0;
const STEP: f32 = 15.0;

pub fn sidebar(studio: &Studio, look: &Look, cx: &Cx<Studio>, layer: &mut Vec<El>) -> El {
    col()
        .key("sidebar")
        .w_full()
        .h_full()
        .child(top(look, cx))
        .child(
            row()
                .w_full()
                .pl(8.0)
                .pr(5.0)
                .pb(6.0)
                .gap(3.0)
                .items_center()
                .child(el().grow(1.0).min_w(0.0).child(find(studio, look)))
                .child(order(studio, look, layer)),
        )
        .child(list(studio, look))
        .child(foot(studio, look, layer))
}

/// What opens the palette. It looks like a field, as that is where typing goes next.
fn find(studio: &Studio, look: &Look) -> El {
    let command = Command::Find;
    let mut button = row()
        .key("find")
        .role("button")
        .label(command.name(studio))
        .w_full()
        .h(26.0)
        .pl(7.0)
        .pr(4.0)
        .gap(7.0)
        .items_center()
        .focusable(true)
        .child(icon(command.icon(), 14.0).color(look.muted))
        .child(line("Find", BODY, look.muted))
        .child(el().grow(1.0));
    if let Some(keys) = command.keys() {
        button = button.child(look.keycap(&keys));
    }
    look.raise(button, CONTROL)
        .on_press(move |studio: &mut Studio, tx: &mut Tx| command.run(studio, tx))
}

/// The logo and the name, after the button that hides all this.
fn top(look: &Look, cx: &Cx<Studio>) -> El {
    row()
        .key("top")
        .w_full()
        .h(TALL)
        .pl(after_button(cx) + 6.0)
        .items_center()
        .window_drag()
        .child(icon(&icons::LOGO, 18.0).color(look.ink).a11y_hidden())
        .child(text("Lumen").font(BRAND).color(look.ink).ml(7.0))
}

/// The menu that says how the files are listed.
fn order(studio: &Studio, look: &Look, layer: &mut Vec<El>) -> El {
    let trigger = row()
        .key("order")
        .role("button")
        .label("How the files are listed")
        .help("How the files are listed")
        .size(26.0, 26.0)
        .center()
        .radius(7.0)
        .focusable(true)
        .hover(look.hover)
        .child(icon(&icons::LIST, 16.0).color(look.muted));
    let item = |label: &str, is_by_type| {
        MenuItem::new(label)
            .radio(studio.settings.is_by_type == is_by_type)
            .on_select(move |studio: &mut Studio| studio.settings.is_by_type = is_by_type)
    };
    Menu::new("order-menu")
        .label("How the files are listed")
        .trigger(trigger)
        .placement(Placement::BottomStart)
        .min_width(180.0)
        .open(studio.is_order_open)
        .on_toggle(|studio: &mut Studio| studio.is_order_open = !studio.is_order_open)
        .on_close(|studio: &mut Studio| studio.is_order_open = false)
        .item(item("As folders", false))
        .item(item("By type", true))
        .build(&look.kit, layer)
}

/// The icon of a file.
pub fn icon_of(file: &File) -> &'static Icon {
    match file.kind {
        _ if docs::is_doc(&file.path) => &icons::PAGE,
        Kind::Code => &icons::CODE,
        Kind::Picture => &icons::PICTURE,
        Kind::Sound => &icons::SOUND,
        Kind::Data if file.is_map() => &icons::MAP,
        Kind::Data if file.is_tiles() => &icons::EDIT_TILES,
        Kind::Data => &icons::DATA,
        Kind::Other if file.is_page() => &icons::PAGE,
        Kind::Other => &icons::FILE,
    }
}

/// What is in the list.
enum Entry {
    Title(Kind),
    /// A row of the tree.
    Row(Row),
    /// A file by itself, which says where it is.
    File(File),
}

impl Entry {
    fn key(&self) -> Cow<'static, str> {
        match self {
            Entry::Title(kind) => Cow::Borrowed(kind.title()),
            // A file and a folder can't have the same path, but a title and a folder can.
            Entry::Row(Row::Folder { path, .. }) => Cow::Owned(format!("{path}/")),
            Entry::Row(Row::File { file, .. }) | Entry::File(file) => Cow::Owned(file.path.clone()),
        }
    }
}

/// What to list: the tree, or the files under what they are.
fn entries(studio: &Studio, project: &Project) -> Vec<Entry> {
    if !studio.settings.is_by_type {
        return project.tree(&studio.folders).into_iter().map(Entry::Row).collect();
    }
    let mut entries = Vec::new();
    let mut last = None;
    for file in &project.files {
        if last.replace(file.kind) != Some(file.kind) {
            entries.push(Entry::Title(file.kind));
        }
        entries.push(Entry::File(file.clone()));
    }
    entries
}

fn list(studio: &Studio, look: &Look) -> El {
    let Some(project) = &studio.project else { return el().grow(1.0) };
    let entries = Rc::new(entries(studio, project));
    let (keys, count) = (Rc::clone(&entries), entries.len());
    let is_tree = matches!(entries[0], Entry::Row(_));
    let look = Look::of(look.is_dark);
    let rows = col()
        .key("files")
        .role(if is_tree { "tree" } else { "list" })
        .label("Files")
        .focus_group()
        .w_full()
        .px(6.0)
        .pb(6.0)
        .growth(GrowthSpec::default())
        .virtual_rows(
            count,
            ROW,
            move |_: &Studio, at| keys[at].key(),
            move |studio: &Studio, at| match &entries[at] {
                Entry::Title(kind) => title(*kind, at == 0, &look),
                Entry::Row(Row::Folder { path, depth, is_open }) => {
                    folder_row(path, *depth, *is_open, &look)
                }
                Entry::Row(Row::File { file, depth }) => {
                    file_row(studio, file, Some(*depth), &look)
                }
                Entry::File(file) => file_row(studio, file, None, &look),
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
        .h(if is_first { 24.0 } else { 34.0 })
        .pt(if is_first { 0.0 } else { 10.0 })
        .px(6.0)
        .items_center()
        .child(text(kind.title()).font(SMALL).color(look.faint))
}

/// The start of a row of the tree: a line down from each folder that it is in.
fn branch(depth: usize, look: &Look) -> El {
    let line = || {
        let line = el().w(1.0).h(ROW).fill(look.line);
        row().w(STEP).h(ROW).justify_center().child(line)
    };
    row().h(ROW).a11y_hidden().children((0..depth).map(|_| line()))
}

fn folder_row(path: &str, depth: usize, is_open: bool, look: &Look) -> El {
    let name = path.rsplit_once('/').map_or(path, |(_, name)| name);
    let arrow = if is_open { &icons::CHEVRON_DOWN } else { &icons::CHEVRON_RIGHT };
    let image = if is_open { &icons::FOLDER_OPEN } else { &icons::FOLDER };
    let path = path.to_owned();
    row()
        .role("treeitem")
        .label(name.to_owned())
        .level(depth as u32 + 1)
        .expanded(is_open)
        .w_full()
        .h(ROW)
        .px(4.0)
        .radius(CONTROL)
        .items_center()
        .focusable(true)
        .hover(look.hover)
        .child(branch(depth, look))
        .child(row().w(STEP).center().child(icon(arrow, 13.0).color(look.muted)))
        .child(icon(image, 15.0).color(look.soft).ml(3.0).mr(7.0).a11y_hidden())
        .child(line(name, BODY, look.soft))
        .on_press(move |studio: &mut Studio| studio.toggle_folder(&path))
}

/// A file, at its place in the tree or with the folder it is in.
fn file_row(studio: &Studio, file: &File, depth: Option<usize>, look: &Look) -> El {
    let is_chosen = studio.opened().is_some_and(|opened| opened.file.path == file.path);
    let (style, color) = if is_chosen { (TITLE, look.ink) } else { (BODY, look.soft) };
    let image = icon(icon_of(file), 15.0).color(color).a11y_hidden();
    let mut it = row()
        .role(if depth.is_some() { "treeitem" } else { "listitem" })
        .label(file.path.clone())
        .w_full()
        .h(ROW)
        .px(4.0)
        .radius(CONTROL)
        .items_center()
        .focusable(true)
        .checked(is_chosen);
    it = match depth {
        // Its icon is under those of the folders beside it.
        Some(depth) => it
            .level(depth as u32 + 1)
            .child(branch(depth, look))
            .child(image.ml(STEP + 3.0).mr(7.0))
            .child(line(file.name(), style, color)),
        None => it
            .child(image.ml(2.0).mr(7.0))
            .child(line(file.name(), style, color))
            .child(el().grow(1.0).min_w(8.0))
            .child(line(file.folder(), SMALL, look.faint).mr(2.0)),
    };
    it = if is_chosen { it.fill(look.select) } else { it.hover(look.hover) };
    let (file, path) = (file.clone(), file.path.clone());
    it.on_press(move |studio: &mut Studio| studio.open_file(&file))
        .on_double_press(move |studio: &mut Studio| studio.tabs.keep(&path))
}

/// The menu of the game that is open, and the button that changes the theme.
fn foot(studio: &Studio, look: &Look, layer: &mut Vec<El>) -> El {
    let name = studio.project.as_ref().map_or("No game", |project| &project.name);
    let trigger = row()
        .key("game")
        .role("button")
        .label(format!("{name}, the game"))
        .h(28.0)
        .px(6.0)
        .gap(8.0)
        .radius(CONTROL)
        .items_center()
        .shrink()
        .min_w(0.0)
        .focusable(true)
        .hover(look.hover)
        .child(icon(&icons::FOLDER, 15.0).color(look.soft))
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
        .item(Command::New.item(studio))
        .item(Command::Open.item(studio));
    // The one that is open is the first of them.
    let others = studio.settings.games.iter().skip(usize::from(studio.project.is_some())).take(5);
    for (at, game) in others.enumerate() {
        if at == 0 {
            menu = menu.separator();
        }
        let folder = game.clone();
        menu = menu.item(
            MenuItem::new(name_of(game))
                .icon(&icons::GAME)
                .key(game.display().to_string())
                .on_select(move |studio: &mut Studio| studio.open_project(&folder)),
        );
    }
    menu = menu.separator();
    if studio.project.is_some() {
        menu = menu.item(Command::ReadAgain.item(studio)).item(Command::ShowFolder.item(studio));
    }
    let menu = menu.item(Command::Settings.item(studio)).build(&look.kit, layer);
    row()
        .key("foot")
        .w_full()
        .h(40.0)
        .px(6.0)
        .gap(2.0)
        .items_center()
        // A long name makes way for the buttons.
        .child(row().grow(1.0).w(0.0).child(menu.shrink().min_w(0.0)))
        .child(look.command_button("docs", Command::Docs, studio))
        .child(look.command_button("theme", Command::Theme, studio))
        .child(look.command_button("settings", Command::Settings, studio))
}

/// What a folder is called.
pub fn name_of(folder: &Path) -> String {
    folder.file_name().unwrap_or(folder.as_os_str()).display().to_string()
}
