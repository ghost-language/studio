//! The sidebar: the files of the game, a field to find one, and the game's own menu.

use std::borrow::Cow;
use std::rc::Rc;

use rune::{Cx, El, GrowthSpec, Icon, ScrollFade, ScrollSpec, col, el, icon, row, text};
use rune_kit::{Menu, MenuItem, Placement, TextInput};
use studio_core::{File, Kind, Project, Row};

use super::toolbar::{TALL, after_button};
use crate::icons;
use crate::parts::{command, line};
use crate::studio::{Order, Studio};
use crate::theme::*;

/// How tall a row is, and how far one is in for each folder.
const ROW: f32 = 30.0;
const STEP: f32 = 16.0;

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
        .child(
            row()
                .w_full()
                .pl(10.0)
                .pr(7.0)
                .pb(10.0)
                .gap(3.0)
                .items_center()
                .child(el().grow(1.0).min_w(0.0).child(search))
                .child(order(studio, look, layer)),
        )
        .child(list(studio, look))
        .child(foot(studio, look, layer))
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
        .child(text("Studio").font(BRAND).color(look.ink).ml(7.0))
}

/// The menu that says how the files are listed.
fn order(studio: &Studio, look: &Look, layer: &mut Vec<El>) -> El {
    let trigger = row()
        .key("order")
        .role("button")
        .label("How the files are listed")
        .help("How the files are listed")
        .size(28.0, 28.0)
        .center()
        .radius(7.0)
        .focusable(true)
        .hover(look.hover)
        .child(icon(&icons::LIST, 16.0).color(look.muted));
    let item = |label: &str, order| {
        MenuItem::new(label)
            .radio(studio.order == order)
            .on_select(move |studio: &mut Studio| studio.order = order)
    };
    Menu::new("order-menu")
        .label("How the files are listed")
        .trigger(trigger)
        .placement(Placement::BottomStart)
        .min_width(180.0)
        .open(studio.is_order_open)
        .on_toggle(|studio: &mut Studio| studio.is_order_open = !studio.is_order_open)
        .on_close(|studio: &mut Studio| studio.is_order_open = false)
        .item(item("As folders", Order::Folders))
        .item(item("By type", Order::Kinds))
        .build(&look.kit, layer)
}

/// The icon of a file.
pub fn icon_of(file: &File) -> &'static Icon {
    match file.kind {
        Kind::Code => &icons::CODE,
        Kind::Picture => &icons::PICTURE,
        Kind::Sound => &icons::SOUND,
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

/// What to list: the tree, or what is looked for, or the files under what they are.
fn entries(studio: &Studio, project: &Project) -> Vec<Entry> {
    let wanted = &studio.find.text;
    let is_searching = !wanted.trim().is_empty();
    if studio.order == Order::Folders && !is_searching {
        return project.tree(&studio.folders).into_iter().map(Entry::Row).collect();
    }
    let mut entries = Vec::new();
    let mut last = None;
    for file in project.find(wanted) {
        if studio.order == Order::Kinds && last.replace(file.kind) != Some(file.kind) {
            entries.push(Entry::Title(file.kind));
        }
        entries.push(Entry::File(file.clone()));
    }
    entries
}

fn list(studio: &Studio, look: &Look) -> El {
    let Some(project) = &studio.project else { return el().grow(1.0) };
    let entries = Rc::new(entries(studio, project));
    if entries.is_empty() {
        let nothing = text("No file is called that").font(BODY).color(look.faint);
        return row().grow(1.0).w_full().px(16.0).pt(6.0).child(nothing);
    }
    let (keys, count) = (Rc::clone(&entries), entries.len());
    let is_tree = matches!(entries[0], Entry::Row(_));
    let look = Look::of(look.is_dark);
    let rows = col()
        .key("files")
        .role(if is_tree { "tree" } else { "list" })
        .label("Files")
        .focus_group()
        .w_full()
        .px(10.0)
        .pb(8.0)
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
        .h(if is_first { 28.0 } else { 40.0 })
        .pt(if is_first { 0.0 } else { 12.0 })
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
        .child(icon(image, 16.0).color(look.soft).ml(3.0).mr(8.0).a11y_hidden())
        .child(line(name, BODY, look.soft))
        .on_press(move |studio: &mut Studio| studio.toggle_folder(&path))
}

/// A file, at its place in the tree or with the folder it is in.
fn file_row(studio: &Studio, file: &File, depth: Option<usize>, look: &Look) -> El {
    let is_chosen = studio.opened.as_ref().is_some_and(|opened| opened.file.path == file.path);
    let (style, color) = if is_chosen { (TITLE, look.ink) } else { (BODY, look.soft) };
    let image = icon(icon_of(file), 16.0).color(color).a11y_hidden();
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
            .child(image.ml(STEP + 3.0).mr(8.0))
            .child(line(file.name(), style, color)),
        None => it
            .child(image.ml(2.0).mr(8.0))
            .child(line(file.name(), style, color))
            .child(el().grow(1.0).min_w(8.0))
            .child(line(file.folder(), SMALL, look.faint).mr(2.0)),
    };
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
