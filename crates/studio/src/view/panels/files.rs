//! The files of the game, what finds one, and the game's own menu.

use std::borrow::Cow;
use std::path::Path;
use std::rc::Rc;

use rune::{
    Color, Cx, El, GrowthSpec, Icon, Key, KeyEvent, PayloadHover, PayloadHoverPhase, PointerPress,
    ScrollFade, ScrollSpec, Tx, col, el, icon, row, text,
};
use rune_kit::{Menu, MenuEntry, MenuItem, Placement, TextInput, context_menu};
use studio_core::{Changed, File, Kind, Project, Row};

use super::Inside;
use crate::app::{App, Over};
use crate::commands::Command;
use crate::docs;
use crate::explorer::{FileAct, NAMING, Naming, Spot, as_file};
use crate::icons;
use crate::new_tab;
use crate::parts::line;
use crate::playing;
use crate::theme::*;
use crate::view::toolbar::{TALL, after_button};

/// How tall a row is, and how far one is in for each folder.
const ROW: f32 = 26.0;
const STEP: f32 = 15.0;

/// How wide the button for the order is in the head.
const BUTTON: f32 = 28.0;

pub fn files(app: &App, look: &Look, layer: &mut Vec<El>) -> Inside {
    let find = el().w_full().px(7.0).py(7.0).child(find(app, look));
    let body = col()
        .key("files-panel")
        .w_full()
        .h_full()
        .child(find)
        .child(list(app, look, layer))
        .child(foot(app, look, layer));
    let buttons = vec![new(app, look, layer), order(app, look, layer)];
    Inside { buttons, wide: 2.0 * BUTTON, body }
}

/// What opens the palette. It looks like a field, as that is where typing goes next.
fn find(app: &App, look: &Look) -> El {
    let command = Command::Find;
    let mut button = row()
        .key("find")
        .role("button")
        .label(command.name(app))
        .w_full()
        .h(26.0)
        .pl(7.0)
        .pr(4.0)
        .gap(7.0)
        .items_center()
        .focusable(true)
        .child(icon(command.icon(), 14.0).color(look.muted))
        .child(line("Search", BODY, look.muted))
        .child(el().grow(1.0));
    if let Some(keys) = command.keys() {
        button = button.child(look.keycap(&keys));
    }
    look.raise(button, CONTROL).on_press(move |app: &mut App, tx: &mut Tx| command.run(app, tx))
}

/// The logo and the short name, after the button that hides all this.
pub fn top(look: &Look, cx: &Cx<App>) -> El {
    row()
        .key("top")
        .w_full()
        .h(TALL)
        .pl(after_button(cx) + 6.0)
        .items_center()
        .window_drag()
        .child(icon(&icons::LOGO, 18.0).color(look.ink).a11y_hidden())
        .child(line("Lumen", BRAND, look.ink).ml(7.0))
}

/// What can be made in a folder, or beside what is seen if none is said. Nothing is a line between
/// two of them.
fn made(app: &App, folder: Option<&str>) -> Vec<Option<MenuItem>> {
    let item = |name: &str, image: &'static Icon, act: fn(&mut App, Option<String>, &mut Tx)| {
        let folder = folder.map(str::to_owned);
        let item = MenuItem::new(name).icon(image).disabled(app.project.is_none());
        Some(item.on_select_tx(move |app: &mut App, tx: &mut Tx| {
            app.explorer.menu = None;
            app.is_new_open = false;
            act(app, folder.clone(), tx);
        }))
    };
    /// What asks more than a name goes where the others of its kind are, if no folder is said.
    fn begin(app: &mut App, over: Over, folder: Option<String>, tx: &mut Tx) {
        match folder {
            Some(folder) => app.begin_made(over, &folder, "", tx),
            None => app.show_over(Some(over), tx),
        }
    }
    let file = item("File…", &icons::NEW_FILE, |app, it, tx| app.begin_new(it, false, tx));
    vec![
        file,
        item("Folder…", &icons::ADD_FOLDER, |app, it, tx| app.begin_new(it, true, tx)),
        None,
        item("Sprite…", &icons::PENCIL, |app, it, tx| begin(app, Over::NewSprite, it, tx)),
        item("Tileset…", &icons::TILES, |app, it, tx| begin(app, Over::NewTiles, it, tx)),
        item("Map…", &icons::MAP, |app, it, tx| begin(app, Over::NewMap, it, tx)),
        item("Sound…", &icons::SOUND, |app, it, tx| begin(app, Over::NewSound, it, tx)),
        item("Song…", &icons::MUSIC, |app, it, tx| begin(app, Over::NewSong, it, tx)),
        item("Particles…", &icons::PARTICLES, |app, it, tx| {
            begin(app, Over::NewParticles, it, tx);
        }),
    ]
}

/// The button that makes something new.
fn new(app: &App, look: &Look, layer: &mut Vec<El>) -> El {
    let trigger = head_button("new-in-files", &icons::PLUS, "New…", look);
    let menu = Menu::new("new-menu")
        .label("New")
        .trigger(trigger)
        .placement(Placement::BottomStart)
        .min_width(180.0)
        .open(app.is_new_open)
        .on_toggle(|app: &mut App| app.is_new_open = !app.is_new_open)
        .on_close(|app: &mut App| app.is_new_open = false);
    let with = |menu: Menu, it| match it {
        Some(item) => menu.item(item),
        None => menu.separator(),
    };
    made(app, None).into_iter().fold(menu, with).build(&look.kit, layer)
}

fn head_button(key: &'static str, image: &'static Icon, help: &str, look: &Look) -> El {
    row()
        .key(key)
        .role("button")
        .label(help)
        .help(help)
        .size(26.0, 26.0)
        .center()
        .radius(7.0)
        .focusable(true)
        .hover(look.hover)
        .child(icon(image, 16.0).color(look.muted))
}

/// The menu of what was pressed with the other button, over the list.
fn with_menu(app: &App, list: El, look: &Look, layer: &mut Vec<El>) -> El {
    let Some((spot, point)) = app.explorer.menu.clone() else { return list };
    let mut menu = context_menu("file-menu", list, Some(point))
        .label(if spot.path.is_empty() { "Game folder" } else { "Selected file" })
        .min_width(220.0)
        .on_close(|app: &mut App| app.explorer.menu = None);
    if !spot.is_folder {
        let path = spot.path.clone();
        menu =
            menu.item(MenuItem::new("Open").icon(&icons::FILE).on_select(move |app: &mut App| {
                app.explorer.menu = None;
                app.open_and_keep(&path);
            }));
    }
    if !spot.is_folder {
        menu = menu.item(FileAct::Beside.item(&spot));
    }
    let new = made(app, Some(spot.inside())).into_iter();
    let new = new.map(|it| it.map_or(MenuEntry::Separator, MenuEntry::item)).collect();
    let new = MenuItem::new("New")
        .icon(&icons::PLUS)
        .submenu(new, app.explorer.is_new_open)
        .on_submenu(|app: &mut App, is_open| app.explorer.is_new_open = is_open);
    menu = menu.item(new).separator();
    if spot.path.is_empty() {
        menu = menu.item(Command::CloseFolders.item(app)).item(Command::ReadAgain.item(app));
        return menu.separator().item(FileAct::Reveal.item(&spot)).build(&look.kit, layer);
    }
    menu = menu.item(FileAct::Rename.item(&spot)).item(FileAct::Duplicate.item(&spot)).separator();
    menu = menu.item(FileAct::CopyPath.item(&spot)).item(FileAct::CopyWholePath.item(&spot));
    menu = menu.separator().item(FileAct::Reveal.item(&spot));
    if !spot.is_folder {
        menu = menu.item(FileAct::Outside.item(&spot));
    }
    menu.separator().item(FileAct::Trash.item(&spot)).build(&look.kit, layer)
}

/// The menu that says how the files are listed.
fn order(app: &App, look: &Look, layer: &mut Vec<El>) -> El {
    let trigger = head_button("order", &icons::LIST, "View Options", look);
    let item = |label: &str, is_by_type| {
        MenuItem::new(label)
            .radio(app.settings.is_by_type == is_by_type)
            .on_select(move |app: &mut App| app.settings.is_by_type = is_by_type)
    };
    Menu::new("order-menu")
        .label("View Options")
        .trigger(trigger)
        .placement(Placement::BottomStart)
        .min_width(180.0)
        .open(app.is_order_open)
        .on_toggle(|app: &mut App| app.is_order_open = !app.is_order_open)
        .on_close(|app: &mut App| app.is_order_open = false)
        .item(item("View as Tree", false))
        .item(item("Group by Type", true))
        .separator()
        .item(Command::CloseFolders.item(app))
        .build(&look.kit, layer)
}

/// The icon of a file.
pub fn icon_of(file: &File) -> &'static Icon {
    match file.kind {
        _ if docs::is_doc(&file.path) => &icons::PAGE,
        _ if file.path == new_tab::PLACE => &icons::PLUS,
        _ if file.path == playing::PLACE => &icons::PLAY,
        Kind::Code => &icons::CODE,
        Kind::Picture => &icons::PICTURE,
        Kind::Sound => &icons::SOUND,
        Kind::Data if file.is_map() => &icons::MAP,
        Kind::Data if file.is_tiles() => &icons::EDIT_TILES,
        Kind::Data if file.is_particles() => &icons::PARTICLES,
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
    /// A field for the name of something new, so many folders in.
    New(bool, usize),
    /// Why what is typed can't be a name, under its field.
    Why(usize),
}

impl Entry {
    fn key(&self) -> Cow<'static, str> {
        match self {
            Entry::Title(kind) => Cow::Borrowed(kind.title()),
            Entry::New(..) => Cow::Borrowed("what is new"),
            Entry::Why(_) => Cow::Borrowed("why not"),
            // A file and a folder can't have the same path, but a title and a folder can.
            Entry::Row(Row::Folder { path, .. }) => Cow::Owned(format!("{path}/")),
            Entry::Row(Row::File { file, .. }) | Entry::File(file) => Cow::Owned(file.path.clone()),
        }
    }
}

/// What to list: the tree, or the files under what they are.
fn entries(app: &App, project: &Project) -> Vec<Entry> {
    let mut all = named_entries(app, project);
    if app.explorer.why.is_some() {
        let is_it = |it: &Entry| match it {
            Entry::New(..) => true,
            Entry::Row(Row::Folder { path, .. }) => is_renamed(app, path, true),
            Entry::Row(Row::File { file, .. }) | Entry::File(file) => {
                is_renamed(app, &file.path, false)
            }
            _ => false,
        };
        if let Some(at) = all.iter().position(is_it) {
            let depth = match &all[at] {
                Entry::New(_, depth)
                | Entry::Row(Row::Folder { depth, .. } | Row::File { depth, .. }) => *depth,
                _ => 0,
            };
            all.insert(at + 1, Entry::Why(depth));
        }
    }
    all
}

/// Whether something is getting another name.
fn is_renamed(app: &App, path: &str, is_folder: bool) -> bool {
    matches!(&app.explorer.naming, Some(Naming::Of(it)) if it.path == path && it.is_folder == is_folder)
}

fn named_entries(app: &App, project: &Project) -> Vec<Entry> {
    let new = match &app.explorer.naming {
        Some(Naming::New { folder, is_folder }) => Some((folder, *is_folder)),
        _ => None,
    };
    if !app.settings.is_by_type {
        let mut rows: Vec<Entry> = project.tree(&app.folders).into_iter().map(Entry::Row).collect();
        if let Some((folder, is_folder)) = new {
            // It is the first in its folder, wherever its name will put it.
            let is_it =
                |it: &Entry| matches!(it, Entry::Row(Row::Folder { path, .. }) if path == folder);
            let at = rows.iter().position(is_it).map_or(0, |at| at + 1);
            let depth = if folder.is_empty() { 0 } else { folder.split('/').count() };
            rows.insert(at, Entry::New(is_folder, depth));
        }
        return rows;
    }
    let mut entries: Vec<Entry> = new.map(|it| Entry::New(it.1, 0)).into_iter().collect();
    let mut last = None;
    for file in &project.files {
        if last.replace(file.kind) != Some(file.kind) {
            entries.push(Entry::Title(file.kind));
        }
        entries.push(Entry::File(file.clone()));
    }
    entries
}

fn list(app: &App, look: &Look, layer: &mut Vec<El>) -> El {
    let Some(project) = &app.project else { return el().grow(1.0) };
    let entries = Rc::new(entries(app, project));
    let (keys, count) = (Rc::clone(&entries), entries.len());
    let is_tree = !app.settings.is_by_type;
    let rows_look = Look::of(look.is_dark);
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
            move |_: &App, at| keys[at].key(),
            move |app: &App, at| match &entries[at] {
                Entry::Title(kind) => title(*kind, at == 0, &rows_look),
                Entry::Row(Row::Folder { path, depth, is_open }) => {
                    folder_row(app, path, *depth, *is_open, &rows_look)
                }
                Entry::Row(Row::File { file, depth }) => {
                    file_row(app, file, Some(*depth), &rows_look)
                }
                Entry::File(file) => file_row(app, file, None, &rows_look),
                Entry::Why(depth) => {
                    let why = app.explorer.why.as_deref().unwrap_or_default();
                    let it =
                        row().w_full().h(ROW).items_center().role("alert").help(why.to_owned());
                    let left = if is_tree { *depth as f32 * STEP + 45.0 } else { 34.0 };
                    it.pl(left).child(line(why, SMALL, rows_look.red.ink))
                }
                Entry::New(is_folder, depth) => {
                    let image = if *is_folder {
                        &icons::FOLDER
                    } else {
                        icon_of(&as_file(app.explorer.typed.text.trim()))
                    };
                    naming_row(app, image, is_tree.then_some(*depth), "Name", &rows_look)
                }
            },
        );
    // What is under the last row is the game's own folder.
    let rest = el().key("rest").w_full().grow(1.0).min_h(24.0).on_secondary_press(
        |app: &mut App, point: PointerPress, _: &mut Tx| {
            app.explorer.ask(Spot::folder(""), point);
        },
    );
    let scroller = col()
        .key("list")
        .w_full()
        .h_full()
        .scroll(ScrollSpec::default())
        .scroll_fade(ScrollFade::strength(24.0))
        .child(col().w_full().min_h_frac(1.0).child(rows).child(takes(rest, "")));
    let place = el().w_full().grow(1.0).min_h(0.0);
    let is_over = app.explorer.over.as_deref() == Some("");
    let ring = is_over.then(|| {
        let ring = el().pin(Some(4.0), Some(0.0), Some(4.0), Some(4.0)).radius(CONTROL);
        ring.key("into-game").border(1.5, look.blue.ink).inert().a11y_hidden()
    });
    place.child(with_menu(app, scroller, look, layer).w_full().h_full()).children(ring)
}

/// Has a row take what is let go over it, for a folder.
fn takes(it: El, folder: &str) -> El {
    let [over, let_go, from_outside, outside] = std::array::from_fn(|_| folder.to_owned());
    let mark = |app: &mut App, folder: &str, is_over: bool| {
        if is_over {
            app.explorer.over = Some(folder.to_owned());
        } else if app.explorer.over.as_deref() == Some(folder) {
            // The next row may have said so already.
            app.explorer.over = None;
        }
    };
    it.accepts_payload(|_: &App, it| it.is::<Spot>())
        .on_payload_hover(move |app: &mut App, hover: &PayloadHover, _: &mut Tx| {
            let is_here = hover.phase() != PayloadHoverPhase::Leave;
            let spot = hover.payload().downcast_ref::<Spot>();
            let can = spot.is_some_and(|it| app.can_go_into(it, &over));
            mark(app, &over, is_here && can);
        })
        .on_payload_drop_as(move |app: &mut App, spot: &Spot, _, _: &mut Tx| {
            app.explorer.over = None;
            if app.can_go_into(spot, &let_go) {
                app.put_into(spot, &let_go);
            }
        })
        .on_drop_hover(move |app: &mut App, is_over, _| mark(app, &outside, is_over))
        .on_drop_files(move |app: &mut App, paths, _: &mut Tx| {
            app.explorer.over = None;
            app.take_in(paths, &from_outside);
        })
}

/// The field for a name, where the row is that gets it.
fn naming_row(
    app: &App,
    image: &'static Icon,
    depth: Option<usize>,
    label: &str,
    look: &Look,
) -> El {
    let is_folder = std::ptr::eq(image, &raw const icons::FOLDER);
    let input = TextInput::new(&app.explorer.typed)
        .label(label)
        .placeholder(if is_folder { "folder" } else { "player.gs" })
        .invalid(app.explorer.why.is_some())
        .width(None)
        .height(ROW - 2.0)
        .on_edit(|app: &mut App| &mut app.explorer.typed)
        .on_change(|app: &mut App, _| app.check_naming())
        .on_key_preview(|app: &mut App, key: &KeyEvent, tx: &mut Tx| {
            match key.key {
                Key::Enter => app.finish_naming(false, tx),
                Key::Escape => app.stop_naming(),
                _ => return false,
            }
            true
        })
        .build(&look.kit)
        .key(NAMING);
    let mut it = row().w_full().h(ROW).pl(4.0).items_center();
    let mut indent = 2.0;
    if let Some(depth) = depth {
        it = it.child(branch(depth, look));
        indent = STEP + 3.0;
    }
    it.child(icon(image, 15.0).color(look.soft).ml(indent).mr(4.0).a11y_hidden())
        .child(el().grow(1.0).w(0.0).child(input))
        .on_focus_within_change(|app: &mut App, is_in, tx: &mut Tx| {
            if !is_in {
                app.finish_naming(true, tx);
            }
        })
}

/// The keys that do something with a row, and what can be done with it by the pointer.
fn handled(app: &App, it: El, spot: &Spot, look: &Look) -> El {
    let [menu, keys, held] = std::array::from_fn(|_| spot.clone());
    let ghost = Look::of(look.is_dark);
    let is_asked = app.explorer.menu.as_ref().is_some_and(|it| it.0 == *spot);
    let into = app.explorer.over.as_deref().filter(|it| !it.is_empty());
    let is_into = into.is_some_and(|it| {
        spot.path == it || spot.path.strip_prefix(it).is_some_and(|it| it.starts_with('/'))
    });
    let it = if is_into {
        it.fill(look.blue.back)
    } else if is_asked {
        it.border(1.0, look.edge)
    } else {
        it
    };
    let it = it
        .on_secondary_press(move |app: &mut App, point: PointerPress, _: &mut Tx| {
            app.explorer.ask(menu.clone(), point);
        })
        .on_key(move |app: &mut App, key: &KeyEvent, tx: &mut Tx| {
            let act = match key.key {
                Key::Function(2) => FileAct::Rename,
                Key::Delete if !cfg!(target_os = "macos") => FileAct::Trash,
                Key::Backspace if key.mods.primary() => FileAct::Trash,
                Key::Right if keys.is_folder => return app.turn_folder(&keys.path, true),
                Key::Left if keys.is_folder => return app.turn_folder(&keys.path, false),
                _ => return false,
            };
            act.run(app, &keys, tx);
            true
        });
    if !spot.can_move() {
        return it;
    }
    let name = spot.name().to_owned();
    let image = if spot.is_folder { &icons::FOLDER } else { icon_of(&as_file(&name)) };
    it.drag_payload(held)
        .drag_preview(move |_: &App| {
            let it = row().h(ROW).px(9.0).gap(7.0).items_center();
            let it = it.child(icon(image, 15.0).color(ghost.soft));
            ghost.raise(it.child(line(&name, BODY, ghost.ink)), CONTROL)
        })
        .on_payload_drag_end(|app: &mut App, _, _| app.explorer.over = None)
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

fn folder_row(app: &App, path: &str, depth: usize, is_open: bool, look: &Look) -> El {
    let spot = Spot::folder(path);
    if app.explorer.naming.as_ref() == Some(&Naming::Of(spot.clone())) {
        return naming_row(app, &icons::FOLDER, Some(depth), "New name", look);
    }
    let name = path.rsplit_once('/').map_or(path, |(_, name)| name);
    let arrow = if is_open { &icons::CHEVRON_DOWN } else { &icons::CHEVRON_RIGHT };
    let image = if is_open { &icons::FOLDER_OPEN } else { &icons::FOLDER };
    let changed = app.comparing.within(path).map(|it| mark(it, look));
    let (folder, path) = (path, path.to_owned());
    let it = row()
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
        .child(line(name, BODY, changed.map_or(look.soft, |it| it.0)))
        .on_press(move |app: &mut App| app.toggle_folder(&path));
    takes(handled(app, it, &spot, look), folder)
}

/// How something is written that was changed since the last commit, and what it is called.
fn mark(changed: Changed, look: &Look) -> (Color, &'static str, &'static str) {
    match changed {
        Changed::New => (look.green.ink, "U", "Untracked"),
        Changed::Modified => (look.amber.ink, "M", "Modified"),
        Changed::Conflict => (look.red.ink, "!", "Conflict"),
    }
}

/// A file, at its place in the tree or with the folder it is in.
fn file_row(app: &App, file: &File, depth: Option<usize>, look: &Look) -> El {
    let spot = Spot::file(&file.path);
    if app.explorer.naming.as_ref() == Some(&Naming::Of(spot.clone())) {
        return naming_row(app, icon_of(file), depth, "New name", look);
    }
    let is_chosen = app.opened().is_some_and(|opened| opened.file.path == file.path);
    let (style, color) = if is_chosen { (TITLE, look.ink) } else { (BODY, look.soft) };
    let image = icon(icon_of(file), 15.0).color(color).a11y_hidden();
    let changed = app.comparing.of(&file.path).map(|it| mark(it, look));
    let color = changed.map_or(color, |it| it.0);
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
            .child(line(file.name(), style, color).grow(1.0)),
        None => it
            .child(image.ml(2.0).mr(7.0))
            .child(line(file.name(), style, color))
            .child(el().grow(1.0).min_w(8.0))
            .child(line(file.folder(), SMALL, look.faint).mr(2.0)),
    };
    if let Some((color, letter, name)) = changed {
        let letter = text(letter).font(SMALL).color(color).a11y_hidden();
        it = it.help(name).child(row().w(16.0).center().child(letter));
    }
    it = if is_chosen { it.fill(look.select) } else { it.hover(look.hover) };
    let (file, path) = (file.clone(), file.path.clone());
    let it = it
        .on_press(move |app: &mut App| app.open_file(&file))
        .on_double_press(move |app: &mut App| app.tabs.keep(&path));
    takes(handled(app, it, &spot, look), spot.inside())
}

/// The menu of the game that is open, and the button that changes the theme.
fn foot(app: &App, look: &Look, layer: &mut Vec<El>) -> El {
    let name = app.project.as_ref().map_or("No Game", |project| &project.name);
    let trigger = row()
        .key("game")
        .role("button")
        .label(format!("Game: {name}"))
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
        .label("Game")
        .trigger(trigger)
        .placement(Placement::TopStart)
        .min_width(236.0)
        .open(app.is_menu_open)
        .on_toggle(|app: &mut App| app.is_menu_open = !app.is_menu_open)
        .on_close(|app: &mut App| app.is_menu_open = false)
        .item(Command::New.item(app))
        .item(Command::Open.item(app));
    // The one that is open is the first of them.
    let others = app.settings.games.iter().skip(usize::from(app.project.is_some())).take(5);
    for (at, game) in others.enumerate() {
        if at == 0 {
            menu = menu.separator();
        }
        let folder = game.clone();
        menu = menu.item(
            MenuItem::new(name_of(game))
                .icon(&icons::GAME)
                .key(game.display().to_string())
                .on_select(move |app: &mut App| app.open_project(&folder)),
        );
    }
    menu = menu.separator();
    if app.project.is_some() {
        menu = menu.item(Command::ReadAgain.item(app)).item(Command::ShowFolder.item(app));
    }
    let menu = menu.item(Command::Settings.item(app)).build(&look.kit, layer);
    row()
        .key("foot")
        .w_full()
        .h(40.0)
        .px(6.0)
        .gap(2.0)
        .items_center()
        // A long name makes way for the buttons.
        .child(row().grow(1.0).w(0.0).child(menu.shrink().min_w(0.0)))
        .child(look.command_button("docs", Command::Docs, app))
        .child(look.command_button("theme", Command::Theme, app))
        .child(look.command_button("settings", Command::Settings, app))
}

/// What a folder is called.
pub fn name_of(folder: &Path) -> String {
    folder.file_name().unwrap_or(folder.as_os_str()).display().to_string()
}
