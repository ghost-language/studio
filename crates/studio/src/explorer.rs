//! What can be done with the files of the game: they are made, given other names, put elsewhere,
//! copied and thrown away, and what names them goes on doing so.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use rune::{Icon, PointerPress, TextEdit, Tx};
use rune_kit::MenuItem;
use studio_core::sprite::SpriteFile;
use studio_core::{Edge, File, Kind, Move, edits_of, folders_of, write_edits, write_file};

use crate::app::{App, Over};
use crate::files::Content;
use crate::icons;
use crate::new_tab;
use crate::saving::{file_at, made_by, why_no_name};
use crate::tabs::To;

/// The field that a name is typed into.
pub const NAMING: &str = "naming";

/// A file or a folder of the game. The game's own folder has no path.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Spot {
    pub path: String,
    pub is_folder: bool,
}

impl Spot {
    pub fn file(path: &str) -> Spot {
        Spot { path: path.to_owned(), is_folder: false }
    }

    pub fn folder(path: &str) -> Spot {
        Spot { path: path.to_owned(), is_folder: true }
    }

    pub fn name(&self) -> &str {
        self.path.rsplit_once('/').map_or(&self.path, |it| it.1)
    }

    /// The folder that something goes to that is made here.
    pub fn inside(&self) -> &str {
        if self.is_folder { &self.path } else { self.path.rsplit_once('/').map_or("", |it| it.0) }
    }

    /// Whether it can be moved. A game starts with its `main.gs`, and has none without it.
    pub fn can_move(&self) -> bool {
        !self.path.is_empty() && self.path != "main.gs"
    }
}

/// What gets the name that is typed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Naming {
    /// A file or a folder that is made in a folder.
    New { folder: String, is_folder: bool },
    /// One that is there.
    Of(Spot),
}

/// What the list of files is in the middle of.
#[derive(Default)]
pub struct Explorer {
    /// The menu that is open, what it is about and where it is.
    pub menu: Option<(Spot, PointerPress)>,
    /// Whether what can be made is seen beside that menu.
    pub is_new_open: bool,
    pub naming: Option<Naming>,
    pub typed: TextEdit,
    /// Why what is typed can't be the name.
    pub why: Option<String>,
    /// The folder that something is held over.
    pub over: Option<String>,
    /// The folder that something new is made in, if somebody has chosen one.
    pub new_in: Option<String>,
}

impl Explorer {
    /// Opens the menu of a file or a folder where it was pressed.
    pub fn ask(&mut self, spot: Spot, point: PointerPress) {
        self.menu = Some((spot, point));
        self.is_new_open = false;
    }
}

/// What can be done with a file or a folder, from every menu that is about one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileAct {
    /// Opens it beside the page that is seen.
    Beside,
    Rename,
    Duplicate,
    CopyPath,
    CopyWholePath,
    Reveal,
    Outside,
    Trash,
}

use FileAct::*;

impl FileAct {
    pub const ALL: [FileAct; 8] =
        [Beside, Rename, Duplicate, CopyPath, CopyWholePath, Reveal, Outside, Trash];

    pub fn title(self) -> &'static str {
        match self {
            Beside => "Open to the Side",
            Rename => "Rename…",
            Duplicate => "Duplicate",
            CopyPath => "Copy Relative Path",
            CopyWholePath => "Copy Path",
            Reveal if cfg!(target_os = "macos") => "Reveal in Finder",
            Reveal if cfg!(windows) => "Reveal in File Explorer",
            Reveal => "Open Containing Folder",
            Outside => "Open in Default App",
            Trash if cfg!(windows) => "Move to Recycle Bin",
            Trash => "Move to Trash",
        }
    }

    pub fn icon(self) -> &'static Icon {
        match self {
            Beside => &icons::COLUMNS,
            Rename => &icons::PENCIL,
            Duplicate => &icons::ALL_LAYERS,
            CopyPath | CopyWholePath => &icons::COPY,
            Reveal => &icons::FOLDER_OPEN,
            Outside => &icons::OPEN_OUTSIDE,
            Trash => &icons::DELETE,
        }
    }

    /// The key that does it in the list of files.
    pub fn keys(self) -> Option<&'static str> {
        let is_mac = cfg!(target_os = "macos");
        match self {
            Rename => Some("F2"),
            Trash => Some(if is_mac { "⌘⌫" } else { "Del" }),
            _ => None,
        }
    }

    pub fn can(self, spot: &Spot) -> bool {
        match self {
            Rename | Trash => spot.can_move(),
            Duplicate => !spot.path.is_empty(),
            Beside => !spot.is_folder,
            _ => true,
        }
    }

    pub fn run(self, app: &mut App, spot: &Spot, tx: &mut Tx) {
        let Some(folder) = app.project.as_ref().map(|it| it.folder.clone()) else { return };
        if !self.can(spot) {
            return;
        }
        let whole = if spot.path.is_empty() { folder } else { folder.join(&spot.path) };
        match self {
            Rename => app.begin_naming(Naming::Of(spot.clone()), tx),
            Duplicate => app.duplicate(spot, tx),
            Beside => {
                app.put_at(&spot.path, To::Own { pane: app.tabs.here(), edge: Edge::Right });
            }
            CopyPath => tx.copy(spot.path.clone()),
            CopyWholePath => tx.copy(whole.display().to_string()),
            Reveal => {
                if let Err(why) = tx.reveal_path(&whole) {
                    app.problem = Some(format!("can't show `{}`: {why}", whole.display()));
                }
            }
            Outside => app.open_outside(&whole, tx),
            Trash => app.throw_away(spot, tx),
        }
    }

    /// It in a menu about a file or a folder.
    pub fn item(self, spot: &Spot) -> MenuItem {
        let about = spot.clone();
        let item = MenuItem::new(self.title())
            .icon(self.icon())
            .danger(self == Trash)
            .disabled(!self.can(spot))
            .on_select_tx(move |app: &mut App, tx: &mut Tx| {
                app.explorer.menu = None;
                app.tab_menu = None;
                self.run(app, &about, tx);
            });
        match self.keys() {
            Some(keys) => item.shortcut(keys),
            None => item,
        }
    }
}

/// The ending of a name, in small letters.
fn ending(name: &str) -> Option<String> {
    name.rsplit_once('.').map(|it| it.1.to_ascii_lowercase())
}

impl App {
    /// The file that is seen, if it is one of the game.
    pub fn seen_file(&self) -> Option<Spot> {
        let path = &self.opened()?.file.path;
        (!new_tab::is_own(path)).then(|| Spot::file(path))
    }

    /// Where something new goes that nobody has said a folder for: beside the file that is seen.
    fn beside_seen(&self) -> String {
        self.seen_file().map_or_else(String::new, |it| it.inside().to_owned())
    }

    /// Opens every folder that something is in, and shows it in the list.
    pub fn show_in_tree(&mut self, path: &str) {
        self.folders.extend(folders_of(path).map(str::to_owned));
    }

    /// Asks for the name of something in the list.
    pub fn begin_naming(&mut self, naming: Naming, tx: &mut Tx) {
        let mut typed = TextEdit::new("");
        match &naming {
            Naming::New { folder, .. } if !folder.is_empty() => {
                self.show_in_tree(&format!("{folder}/"));
            }
            Naming::New { .. } => {}
            Naming::Of(spot) => {
                self.show_in_tree(&spot.path);
                let name = spot.name();
                typed = TextEdit::new(name);
                // The ending mostly stays as it is.
                let stem = name.rfind('.').filter(|at| *at > 0 && !spot.is_folder);
                typed.set_selection(0, stem.unwrap_or(name.len()));
            }
        }
        if !self.is_in_sight(studio_core::Panel::Files) {
            self.show_or_hide(studio_core::Panel::Files);
        }
        self.explorer.naming = Some(naming);
        self.explorer.typed = typed;
        self.explorer.why = None;
        tx.focus_when_shown(NAMING, false);
    }

    /// Asks for the name of a new file or folder, in the folder that is said or beside what is
    /// seen.
    pub fn begin_new(&mut self, folder: Option<String>, is_folder: bool, tx: &mut Tx) {
        let folder = folder.unwrap_or_else(|| self.beside_seen());
        self.begin_naming(Naming::New { folder, is_folder }, tx);
    }

    /// Makes something with a dialog of its own, in a folder.
    pub fn begin_made(&mut self, over: Over, folder: &str, name: &str, tx: &mut Tx) {
        self.show_over(Some(over), tx);
        self.explorer.new_in = Some(folder.to_owned());
        self.typed = TextEdit::new(name);
    }

    /// The path that is typed, or why there can't be one.
    fn path_typed(&self, naming: &Naming) -> Result<String, String> {
        let typed = self.explorer.typed.text.trim().trim_matches('/');
        if let Some(why) = typed.split('/').find_map(why_no_name) {
            return Err(why);
        }
        let (folder, name) = match naming {
            Naming::New { folder, is_folder: true } => (folder.as_str(), typed.to_owned()),
            Naming::New { folder, .. } => {
                // What somebody writes in a game is mostly a program.
                let last = typed.rsplit('/').next().unwrap_or_default();
                let end = if last.contains('.') { "" } else { ".gs" };
                (folder.as_str(), format!("{typed}{end}"))
            }
            Naming::Of(spot) => {
                let old = spot.name().rfind('.').filter(|at| *at > 0 && !spot.is_folder);
                let end = old.filter(|_| !typed.contains('.')).map_or("", |at| &spot.name()[at..]);
                let folder = spot.path.rsplit_once('/').map_or("", |it| it.0);
                (folder, format!("{typed}{end}"))
            }
        };
        Ok(if folder.is_empty() { name } else { format!("{folder}/{name}") })
    }

    /// Looks whether what is typed can be the name.
    pub fn check_naming(&mut self) {
        let Some(naming) = &self.explorer.naming else { return };
        let is_typed = !self.explorer.typed.text.trim().is_empty();
        let why = match self.path_typed(naming) {
            Err(why) => Some(why),
            Ok(path) => {
                let is_own = matches!(naming, Naming::Of(it) if it.path == path);
                let has = self.project.as_ref().is_some_and(|it| it.has(&path));
                (has && !is_own && !self.is_same_file(naming, &path))
                    .then(|| format!("`{}` already exists.", Spot::file(&path).name()))
            }
        };
        self.explorer.why = why.filter(|_| is_typed);
    }

    /// Whether a name differs only in big and small letters, where those are the same.
    fn is_same_file(&self, naming: &Naming, path: &str) -> bool {
        matches!(naming, Naming::Of(it) if it.path.to_lowercase() == path.to_lowercase())
    }

    pub fn stop_naming(&mut self) {
        self.explorer.naming = None;
        self.explorer.why = None;
    }

    /// Uses the name that is typed. If it can't be one, it is said why and goes on, unless
    /// somebody has left the field already.
    pub fn finish_naming(&mut self, is_left: bool, tx: &mut Tx) {
        self.check_naming();
        let is_empty = self.explorer.typed.text.trim().is_empty();
        if is_empty || is_left && self.explorer.why.is_some() {
            return self.stop_naming();
        }
        if self.explorer.why.is_some() {
            return;
        }
        let Some(naming) = self.explorer.naming.take() else { return };
        let done = self.path_typed(&naming).and_then(|path| match &naming {
            Naming::New { is_folder: true, .. } => self.make_folder(&path),
            Naming::New { .. } => self.make_file(&path, tx),
            Naming::Of(spot) if spot.path == path => Ok(()),
            Naming::Of(spot) => self.put_elsewhere(Move { from: spot.path.clone(), to: path }),
        });
        if let Err(why) = done {
            self.problem = Some(why);
        }
    }

    fn make_folder(&mut self, path: &str) -> Result<(), String> {
        self.project.as_ref().map_or(Ok(()), |it| it.make_folder(path))?;
        self.show_in_tree(&format!("{path}/"));
        self.catch_up();
        Ok(())
    }

    /// Makes a file and opens it. What can't begin empty is asked about first.
    fn make_file(&mut self, path: &str, tx: &mut Tx) -> Result<(), String> {
        let spot = Spot::file(path);
        let end = ending(spot.name()).unwrap_or_default();
        let over = match &*end {
            "sprite" | "png" => Some(Over::NewSprite),
            "map" => Some(Over::NewMap),
            "tiles" => Some(Over::NewTiles),
            "sound" => Some(Over::NewSound),
            "song" => Some(Over::NewSong),
            "particles" => Some(Over::NewParticles),
            _ => None,
        };
        if let Some(over) = over {
            let stem = spot.name().rsplit_once('.').map_or(spot.name(), |it| it.0);
            self.begin_made(over, spot.inside(), stem, tx);
            return Ok(());
        }
        if matches!(Kind::of(path), Kind::Picture | Kind::Sound) {
            return Err(format!(
                "a `.{end}` file can't be empty. Use New Sprite or New Sound \
                instead"
            ));
        }
        let text = if matches!(&*end, "json" | "tmj") { "{}\n" } else { "" };
        let Some(project) = &self.project else { return Ok(()) };
        project.make_file(path, text)?;
        let file = file_at(&project.folder, path);
        self.catch_up();
        self.open_file(&file);
        self.tabs.keep(path);
        Ok(())
    }

    /// Copies something beside itself, and asks what the copy is to be called.
    fn duplicate(&mut self, spot: &Spot, tx: &mut Tx) {
        let Some(project) = &self.project else { return };
        let path = project.free_path(&spot.path);
        let folder = project.folder.clone();
        let copied = project.copy(&spot.path, &path).and_then(|()| {
            // Two sprites that write the same picture would each undo the other's.
            let stem = path.rsplit_once('.').map_or(&*path, |it| it.0);
            let name = stem.rsplit_once('/').map_or(stem, |it| it.1);
            let is_sprite = ending(&path).as_deref() == Some("sprite");
            if is_sprite { export_as(&folder.join(&path), &format!("{name}.png")) } else { Ok(()) }
        });
        if let Err(why) = copied {
            self.problem = Some(why);
            return;
        }
        self.catch_up();
        self.begin_naming(Naming::Of(Spot { path, is_folder: spot.is_folder }), tx);
    }

    /// Puts something into a folder.
    pub fn put_into(&mut self, spot: &Spot, folder: &str) {
        let name = spot.name();
        let to = if folder.is_empty() { name.to_owned() } else { format!("{folder}/{name}") };
        if to == spot.path || !spot.can_move() {
            return;
        }
        match self.put_elsewhere(Move { from: spot.path.clone(), to }) {
            Ok(()) if !folder.is_empty() => _ = self.folders.insert(folder.to_owned()),
            Ok(()) => {}
            Err(why) => self.problem = Some(why),
        }
    }

    /// Whether something can be let go over a folder.
    pub fn can_go_into(&self, spot: &Spot, folder: &str) -> bool {
        let is_inside = spot.is_folder
            && (folder == spot.path || folder.starts_with(&format!("{}/", spot.path)));
        let own = spot.path.rsplit_once('/').map_or("", |it| it.0);
        spot.can_move() && !is_inside && own != folder
    }

    /// Takes files from elsewhere into a folder of the game.
    pub fn take_in(&mut self, paths: &[PathBuf], folder: &str) {
        let Some(project) = &self.project else { return };
        let taken: Result<Vec<String>, String> =
            paths.iter().map(|it| project.take_in(it, folder)).collect();
        let root = project.folder.clone();
        if !folder.is_empty() {
            self.folders.insert(folder.to_owned());
        }
        self.catch_up();
        match taken {
            Ok(all) => {
                if let [path] = &*all
                    && root.join(path).is_file()
                {
                    self.open_file(&file_at(&root, path));
                }
            }
            Err(why) => self.problem = Some(why),
        }
    }

    /// What is let go over the window from elsewhere: a game is opened.
    pub fn open_dropped(&mut self, paths: &[PathBuf]) {
        let game = |it: &&PathBuf| it.join("main.gs").is_file();
        let of_main = || {
            let main = paths.iter().find(|it| it.file_name().is_some_and(|it| it == "main.gs"))?;
            main.parent().map(Path::to_owned)
        };
        if let Some(folder) = paths.iter().find(game).cloned().or_else(of_main) {
            return self.open_project(&folder);
        }
        let Some(root) = self.project.as_ref().map(|it| it.folder.clone()) else {
            self.problem = Some(
                "`main.gs` has to stay in the game folder, because the game \
                starts there"
                    .to_owned(),
            );
            return;
        };
        for path in paths {
            let own = path.strip_prefix(&root).ok().filter(|_| path.is_file());
            match own {
                Some(own) => {
                    let own = own.to_string_lossy().replace('\\', "/");
                    self.open_file(&file_at(&root, &own));
                }
                None => {
                    let folder = self.sprites_folder();
                    self.take_in(std::slice::from_ref(path), &folder);
                }
            }
        }
    }

    /// Gives something another path. What names it does so with the new one afterwards, and files
    /// that are open stay so.
    pub fn put_elsewhere(&mut self, it: Move) -> Result<(), String> {
        let Some(project) = &self.project else { return Ok(()) };
        let folder = project.folder.clone();
        let edits = project.edits_after(&it);
        let back = Move { from: it.to.clone(), to: it.from.clone() };
        let edited: HashSet<String> =
            edits.iter().map(|edit| back.of(&edit.file).unwrap_or(edit.file.clone())).collect();
        // What isn't saved can only be written into where it is a text.
        for shown in self.tabs.every() {
            let is_text = matches!(shown.opened.content, Content::Text(_));
            if edited.contains(shown.path()) && shown.is_changed() && !is_text {
                let from = &it.from;
                return Err(format!(
                    "save `{}` first, because it refers to `{from}`",
                    shown.path()
                ));
            }
        }
        let there: HashSet<String> = project.files.iter().map(|it| it.path.clone()).collect();
        let maker = made_by(&folder, &it.from);
        project.put_elsewhere(&it)?;
        let written = write_edits(&folder, &edits);
        let own = |path: &str| path.rsplit_once('/').map_or("", |it| it.0).to_owned();
        if let Some(maker) = maker.filter(|_| own(&it.from) == own(&it.to)) {
            let name = it.to.rsplit('/').next().unwrap_or_default();
            // It would be written under its old name again.
            self.export_open_as(&folder, &maker, name)?;
        }
        let moved: Vec<String> = self.tabs.every().map(|it| it.path().to_owned()).collect();
        for path in moved {
            let now = it.of(&path);
            if now.is_none() && !edited.contains(&path) {
                continue;
            }
            self.forget_aside(&path);
            let Some(shown) = self.tabs.find_mut(&path) else { continue };
            let is_changed = shown.is_changed();
            if let Content::Text(editor) = &mut shown.opened.content
                && is_changed
            {
                editor.write_edits(&edits_of(editor.text(), &path, &it, |it| there.contains(it)));
            }
            let mut file = file_at(&folder, now.as_deref().unwrap_or(&path));
            if edited.contains(&path) && !is_changed {
                // It is read again, as it says something else now.
                file.changed = None;
            }
            shown.goes_to(&folder, file);
        }
        self.tabs.closed_moved(&it);
        self.folders =
            self.folders.iter().map(|path| it.of(path).unwrap_or(path.clone())).collect();
        self.problems.retain(|path, _| it.of(path).is_none());
        self.catch_up();
        self.show_in_tree(&it.to);
        written
    }

    /// Has a sprite write its picture under another name, whether it is open or not.
    fn export_open_as(&mut self, folder: &Path, maker: &str, name: &str) -> Result<(), String> {
        export_as(&folder.join(maker), name)?;
        if let Some(shown) = self.tabs.find_mut(maker)
            && shown.is_changed()
            && let Content::Sprite(editor) = &mut shown.opened.content
        {
            editor.file.exports = Some(name.to_owned());
            shown.opened.file = file_at(folder, maker);
        }
        Ok(())
    }

    /// Moves something to the system's trash, where it can be taken out of again.
    fn throw_away(&mut self, spot: &Spot, tx: &mut Tx) {
        let Some(place) = self.project.as_ref().map(|it| it.folder.join(&spot.path)) else {
            return;
        };
        // What was done to it goes with it, rather than being lost.
        for path in self.open_in(&spot.path) {
            let is_changed = self.tabs.find_mut(&path).is_some_and(|it| it.is_changed());
            if is_changed && !self.save(&path) {
                return;
            }
        }
        let (path, gone) = (spot.path.clone(), spot.path.clone());
        let asked = tx.trash_paths([place], move |app: &mut App, done, _: &mut Tx| {
            app.is_thrown_away(&gone, done.map_err(|why| why.to_string()));
        });
        if let Err(why) = asked {
            self.is_thrown_away(&path, Err(why.to_string()));
        }
    }

    pub fn is_thrown_away(&mut self, path: &str, done: Result<(), String>) {
        match done {
            Ok(()) => {
                let open = self.open_in(path);
                self.close_now(&open);
                self.catch_up();
            }
            Err(why) => self.problem = Some(format!("can't delete `{path}`: {why}")),
        }
    }

    /// The files that are open and are this one, or in this folder.
    fn open_in(&self, path: &str) -> Vec<String> {
        let it = Move { from: path.to_owned(), to: String::new() };
        let all = self.tabs.every().map(|it| it.path());
        all.filter(|path| it.of(path).is_some()).map(str::to_owned).collect()
    }

    /// Goes through the tree with the keys that open and close folders. Answers whether it did.
    pub fn turn_folder(&mut self, path: &str, is_open: bool) -> bool {
        if self.folders.contains(path) == is_open {
            return false;
        }
        self.toggle_folder(path);
        true
    }
}

/// Has the file of a sprite say that its picture has another name.
fn export_as(place: &Path, name: &str) -> Result<(), String> {
    let shown = place.display();
    let bytes = std::fs::read(place).map_err(|why| format!("can't read `{shown}`: {why}"))?;
    let mut file =
        SpriteFile::read(&bytes).map_err(|why| format!("can't read `{shown}`: {why}"))?;
    if file.exports.is_none() {
        return Ok(());
    }
    file.exports = Some(name.to_owned());
    write_file(place, &file.write()?).map_err(|why| format!("can't write `{shown}`: {why}"))
}

/// What a file is that isn't made yet, for its icon.
pub fn as_file(name: &str) -> File {
    let name = if name.contains('.') { name.to_owned() } else { format!("{name}.gs") };
    File { kind: Kind::of(&name), path: name, size: 0, changed: None }
}
