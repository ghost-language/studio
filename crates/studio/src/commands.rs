//! Everything that can be done from anywhere. The keys, the menus, the buttons' tooltips and
//! the list of commands are all made from this one list.

use rune::{Chord, Icon, KeyEvent, Shortcut, Tx};
use rune_kit::MenuItem;
use studio_core::{Dock, Edge, Panel};

use crate::act::{self, Act};
use crate::app::{App, Over};
use crate::docks;
use crate::explorer::FileAct;
use crate::exporting::Exported;
use crate::icons;
use crate::live::Live;
use crate::map_act::{self, MapAct};
use crate::new_tab;
use crate::song_act::{self, SongAct};
use crate::tabs::Shown;
use crate::text::TextEditor;
use crate::text_act::{self, TextAct};

/// Something that can be done.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    Play,
    Stop,
    /// Writes what was changed in the running game into its program.
    Keep,
    /// Saves the sprite or the map that is seen.
    Save,
    /// Saves everything that is open.
    SaveAll,
    /// Makes a file, whatever is in it, or a folder.
    NewFile,
    NewFolder,
    /// Opens a page that says what could be opened.
    NewTab,
    /// Makes a game.
    New,
    NewSprite,
    /// Makes a picture for tiles, and what is known of them.
    NewTiles,
    Open,
    Find,
    /// The same, with only what can be done.
    Commands,
    /// Looks through all files of the game.
    Search,
    CloseFile,
    OpenClosed,
    NextFile,
    LastFile,
    /// Makes a page beside the one that is seen, or under it.
    SplitRight,
    SplitDown,
    /// Goes to the page beside it.
    NextPage,
    LastPage,
    /// Puts every tab on one page.
    JoinPages,
    Source,
    /// The sides of the window.
    Left,
    Right,
    Bottom,
    /// Puts every panel where it was at first.
    ResetPanels,
    ReadAgain,
    /// Makes a file of the game that others can play.
    Export,
    /// Closes every folder in the list of files.
    CloseFolders,
    /// How large the letters of code are.
    Larger,
    Smaller,
    UsualSize,
    ShowFolder,
    OpenOutside,
    Theme,
    Settings,
    /// Shows the documentation.
    Docs,
    /// Finds something in it.
    SearchDocs,
    /// Makes a map.
    NewMap,
    /// Makes a sound, or a song.
    NewSound,
    NewSong,
    /// Makes one of ours of the map of Tiled that is seen.
    FromTiled,
    /// Says of the tiles in the picture that is seen which are in the way, and more.
    MarkTiles,
    /// Shows a panel, or hides it.
    Panel(Panel),
    /// Something that is done with the file that is seen, as a file.
    File(FileAct),
    /// Something that is done to the sprite that is seen.
    Sprite(Act),
    /// Something that is done to the map that is seen, or to the tiles of a sheet.
    Map(MapAct),
    /// Something that is done to the text that is seen.
    Text(TextAct),
    /// Something that is done to the song that is seen, or to the sound.
    Song(SongAct),
}

use Command::*;

/// How keys are written: as signs on a Mac, and elsewhere as words with room between them.
pub fn written(keys: &Chord) -> String {
    // The arrow that means Tab isn't known to everybody.
    let keys = keys.label().replace('⇥', "Tab");
    if cfg!(target_os = "macos") { keys } else { keys.replace('+', " ") }
}

impl Command {
    /// Every one of the app itself, in the order they are listed.
    const OWN: [Command; 46] = [
        Play,
        Stop,
        Save,
        SaveAll,
        Keep,
        NewFile,
        NewFolder,
        NewTab,
        New,
        NewSprite,
        NewTiles,
        NewMap,
        NewSound,
        NewSong,
        FromTiled,
        MarkTiles,
        Open,
        Find,
        Commands,
        Search,
        CloseFile,
        OpenClosed,
        NextFile,
        LastFile,
        SplitRight,
        SplitDown,
        NextPage,
        LastPage,
        JoinPages,
        Source,
        Left,
        Right,
        Bottom,
        ResetPanels,
        ReadAgain,
        Export,
        CloseFolders,
        Larger,
        Smaller,
        UsualSize,
        ShowFolder,
        OpenOutside,
        Theme,
        Settings,
        Docs,
        SearchDocs,
    ];

    /// Every one, in the order they are listed.
    pub fn all() -> impl Iterator<Item = Command> {
        let of_maps = map_act::ALL.iter().map(|it| Map(it.0));
        let of_texts = text_act::ALL.iter().map(|it| Text(it.0));
        let of_songs = song_act::ALL.iter().map(|it| Song(it.0));
        let of_sprites = act::ALL.iter().map(|it| Sprite(it.0));
        let panels = Panel::ALL.into_iter().map(Command::Panel);
        // These are among the app's own already.
        let is_own = |it: &FileAct| matches!(it, FileAct::Outside | FileAct::Beside);
        let of_files = FileAct::ALL.into_iter().filter(move |it| !is_own(it));
        Command::OWN
            .into_iter()
            .chain(of_files.map(Command::File))
            .chain(panels)
            .chain(of_sprites)
            .chain(of_maps)
            .chain(of_texts)
            .chain(of_songs)
    }

    /// What it is called. Some do the opposite when they are used again.
    pub fn name(self, app: &App) -> &'static str {
        let either = |is: bool, one, other| if is { one } else { other };
        match self {
            Play => either(app.is_running(), "Play again", "Play"),
            Stop => "Stop",
            Keep => "Keep the changes in the code",
            Save => "Save",
            NewSprite => "New sprite…",
            NewTiles => "New tileset…",
            NewMap => "New map…",
            NewSound => "New sound…",
            NewSong => "New song…",
            FromTiled | MarkTiles | Docs | SearchDocs => self.title(),
            SaveAll | NewTab | Commands | CloseFolders | Search => self.title(),
            SplitRight | SplitDown | NextPage | LastPage | JoinPages => self.title(),
            Larger | Smaller | UsualSize => self.title(),
            NewFile => "New file…",
            NewFolder => "New folder…",
            Command::File(act) => act.title(),
            Sprite(act) => act.title(),
            Map(act) => act.title(),
            Text(act) => act.title(),
            Song(act) => act.title(),
            New => "New game…",
            Open => "Open a game…",
            Find => "Find a file or a command",
            Source => either(app.is_source(), "Show the page", "Show the source"),
            Left => either(app.is_open(Dock::Left), "Hide the left side", "Show the left side"),
            Right => either(app.is_open(Dock::Right), "Hide the right side", "Show the right side"),
            Bottom => either(app.is_open(Dock::Bottom), "Hide the bottom", "Show the bottom"),
            Command::Panel(panel) => {
                let [show, hide] = docks::said(panel);
                either(app.is_in_sight(panel), hide, show)
            }
            ResetPanels => self.title(),
            ReadAgain => "Read the folder again",
            Export => "Export the game",
            ShowFolder => "Show the folder",
            OpenOutside => "Open the file in its own app",
            Theme => either(app.was_dark.get(), "Use the light theme", "Use the dark theme"),
            Settings => "Settings…",
            CloseFile => "Close the file",
            OpenClosed => "Open what was closed",
            NextFile => "Next file",
            LastFile => "Previous file",
        }
    }

    /// What it does, whatever is shown now.
    pub fn title(self) -> &'static str {
        match self {
            Play => "Play, or play again",
            New => "New game",
            Open => "Open a game",
            Source => "Show a page or its source",
            Left => "Show or hide the left side",
            Right => "Show or hide the right side",
            Bottom => "Show or hide the bottom",
            Command::Panel(panel) => docks::said(panel)[0],
            ResetPanels => "Put the panels back",
            Theme => "Use the other theme",
            Settings => "Settings",
            CloseFile => "Close the file",
            OpenClosed => "Open what was closed",
            NextFile => "Next file",
            LastFile => "Previous file",
            Stop => "Stop",
            Keep => "Keep the changes in the code",
            Save => "Save",
            SaveAll => "Save everything",
            NewFile => "New file",
            NewFolder => "New folder",
            NewTab => "New tab",
            SplitRight => "Split to the right",
            SplitDown => "Split below",
            NextPage => "Next split",
            LastPage => "Previous split",
            JoinPages => "Put all tabs together",
            Commands => "Find a command",
            Search => "Search in all files",
            CloseFolders => "Close all folders",
            Larger => "Larger letters",
            Smaller => "Smaller letters",
            UsualSize => "The usual size of letters",
            Command::File(act) => act.title(),
            NewSprite => "New sprite",
            NewTiles => "New tileset",
            NewMap => "New map",
            NewSound => "New sound",
            NewSong => "New song",
            FromTiled => "Make a map of the one from Tiled",
            MarkTiles => "Use the picture for tiles",
            Sprite(act) => act.title(),
            Map(act) => act.title(),
            Text(act) => act.title(),
            Song(act) => act.title(),
            Find => "Find a file or a command",
            ReadAgain => "Read the folder again",
            Export => "Export the game",
            ShowFolder => "Show the folder",
            OpenOutside => "Open the file in its own app",
            Docs => "Documentation",
            SearchDocs => "Search the documentation",
        }
    }

    pub fn icon(self) -> &'static Icon {
        match self {
            Play => &icons::PLAY,
            Stop => &icons::STOP,
            Save | Keep => &icons::SAVE,
            SaveAll => &icons::SAVE_ALL,
            NewFile => &icons::NEW_FILE,
            NewFolder => &icons::ADD_FOLDER,
            NewTab => &icons::PLUS,
            SplitRight => &icons::COLUMNS,
            SplitDown => &icons::ROWS,
            NextPage => &icons::RIGHT,
            LastPage => &icons::LEFT,
            JoinPages => &icons::JOIN,
            Commands => &icons::COMMAND,
            Search => &icons::FILE_SEARCH,
            CloseFolders => &icons::FOLD_ALL,
            Larger => &icons::LARGER,
            Smaller => &icons::SMALLER,
            UsualSize => &icons::FIT,
            Command::File(act) => act.icon(),
            NewSprite => &icons::PENCIL,
            NewTiles => &icons::TILES,
            NewMap | FromTiled => &icons::MAP,
            NewSound => &icons::SOUND,
            NewSong => &icons::MUSIC,
            MarkTiles => &icons::EDIT_TILES,
            Sprite(act) => act.icon(),
            Map(act) => act.icon(),
            Text(act) => act.icon(),
            Song(act) => act.icon(),
            New => &icons::NEW,
            Open => &icons::FOLDER_OPEN,
            Find => &icons::SEARCH,
            Source => &icons::SOURCE,
            Left => &icons::SIDE_LEFT,
            Right => &icons::SIDE_RIGHT,
            Bottom => &icons::SIDE_BOTTOM,
            Command::Panel(panel) => docks::icon_of(panel),
            ResetPanels => &icons::COME_BACK,
            ReadAgain => &icons::AGAIN,
            Export => &icons::PACKAGE,
            ShowFolder => &icons::FOLDER,
            OpenOutside => &icons::OPEN_OUTSIDE,
            Theme => &icons::CONTRAST,
            Settings => &icons::SETTINGS,
            Docs => &icons::PAGE,
            SearchDocs => &icons::TEXT_SEARCH,
            CloseFile => &icons::CLOSE,
            OpenClosed => &icons::BACK,
            NextFile => &icons::RIGHT,
            LastFile => &icons::LEFT,
        }
    }

    /// The keys that do it, the one that is written first. `mod` is ⌘ on a Mac and Ctrl elsewhere,
    /// and Tab is held with Control on every system.
    fn chords(self) -> &'static [&'static str] {
        match self {
            Play => &["mod+r"],
            Stop => &["mod+."],
            NewFile => &["mod+n"],
            NewTab => &["mod+t"],
            Search => &["mod+shift+f"],
            Open => &["mod+o"],
            Find => &["mod+k", "mod+p"],
            Commands => &["mod+shift+p"],
            Source => &["mod+e"],
            Left => &["mod+b"],
            Right => &["mod+i"],
            Bottom => &["mod+j"],
            ReadAgain => &["mod+shift+r"],
            Export => &["mod+shift+e"],
            Settings => &["mod+,"],
            Docs => &["f1"],
            SearchDocs => &["shift+f1"],
            CloseFile => &["mod+w"],
            OpenClosed => &["mod+shift+t"],
            NextFile => &["ctrl+tab", "mod+shift+]"],
            LastFile => &["ctrl+shift+tab", "mod+shift+["],
            SplitRight => &["mod+\\"],
            SplitDown => &["mod+alt+\\"],
            NextPage => &["mod+alt+right"],
            LastPage => &["mod+alt+left"],
            // Only one of them has something to do, mostly.
            Save | Keep => &["mod+s"],
            SaveAll => &["mod+alt+s"],
            NewSprite => &["mod+shift+n"],
            NewMap => &["mod+shift+m"],
            Larger => &["mod+=", "mod++"],
            Smaller => &["mod+-"],
            UsualSize => &["mod+0"],
            // Its keys are in the list of what can be done to one.
            Sprite(_) | Map(_) | Text(_) | Song(_) => &[],
            New | NewFolder | NewSound | NewSong | FromTiled | MarkTiles | NewTiles | JoinPages => {
                &[]
            }
            ResetPanels | Command::Panel(_) | ShowFolder | OpenOutside | Theme => &[],
            CloseFolders | Command::File(_) => &[],
        }
    }

    /// The first of its keys, as the menu bar of a Mac takes it.
    pub fn shortcut(self) -> Option<Shortcut> {
        let keys = match self {
            Text(act) => act.first_chord()?,
            _ => self.chords().first()?,
        };
        keys.parse().ok()
    }

    /// How its key is written.
    pub fn keys(self) -> Option<String> {
        match self {
            Sprite(act) => return act.keys(),
            Map(act) => return act.keys(),
            Text(act) => return act.keys(),
            Song(act) => return act.keys(),
            _ => {}
        }
        Some(written(&Chord::parse(self.chords().first()?).ok()?))
    }

    /// The one that a key does. If there are two, it is the one that has something to do.
    pub fn of(event: &KeyEvent, app: &App, tx: &Tx) -> Option<Command> {
        let is_one = |keys: &str| Chord::parse(keys).is_ok_and(|it| it.matches_tx(event, tx));
        let is_it = |command: &Command| command.chords().iter().any(|it| is_one(it));
        let mut those = Command::OWN.into_iter().filter(is_it);
        let first = those.next()?;
        // In a program that key asks about what the caret is at.
        if first == Docs && app.text().is_some_and(TextEditor::is_ghost) {
            return None;
        }
        let one = if first.can(app) { Some(first) } else { those.find(|it| it.can(app)) };
        // Those keys do something else where there are no letters.
        one.or(Some(first)).filter(|it| !matches!(it, Larger | Smaller | UsualSize) || it.can(app))
    }

    /// Whether it does anything now.
    pub fn can(self, app: &App) -> bool {
        match self {
            Export => {
                app.project.is_some() && !matches!(app.export, Some(Exported::Running { .. }))
            }
            Play | ReadAgain | ShowFolder | NewSprite | NewTiles | NewMap | NewSound | NewSong => {
                app.project.is_some()
            }
            NewFile | NewFolder | NewTab | CloseFolders | Search => app.project.is_some(),
            SaveAll => app.tabs.every().any(Shown::is_changed),
            SplitRight | SplitDown => app.opened().is_some(),
            NextPage | LastPage | JoinPages => app.tabs.is_split(),
            Larger | Smaller | UsualSize => app.text().is_some(),
            Command::File(act) => app.seen_file().is_some_and(|it| act.can(&it)),
            FromTiled => app.is_tiled(),
            MarkTiles => app.opened().is_some_and(|it| it.file.is_png()),
            Stop => app.is_running(),
            Keep => app.live.as_ref().is_some_and(Live::has_unkept),
            Save => app.is_changed(),
            Sprite(act) => act.can(app),
            Map(act) => act.can(app),
            Text(act) => act.can(app),
            Song(act) => act.can(app),
            CloseFile => app.opened().is_some(),
            OpenClosed => app.tabs.has_closed(),
            NextFile | LastFile => app.tabs.all().len() > 1,
            OpenOutside => app.opened().is_some_and(|it| !new_tab::is_own(&it.file.path)),
            Left => app.can_open(Dock::Left),
            Right => app.can_open(Dock::Right),
            Bottom => app.can_open(Dock::Bottom),
            Command::Panel(panel) => app.has(panel),
            Source => app.tabs.shown().is_some_and(Shown::has_page),
            New | Open | Find | Commands | Theme | Settings | Docs | SearchDocs | ResetPanels => {
                true
            }
        }
    }

    /// Does it, if it can be done now.
    pub fn run(self, app: &mut App, tx: &mut Tx) {
        if !self.can(app) {
            return;
        }
        match self {
            Play => app.play(),
            Stop => app.stop(),
            Save => app.save_shown(),
            SaveAll => app.save_all(),
            Keep => app.keep(None),
            NewFile => app.begin_new(None, false, tx),
            NewFolder => app.begin_new(None, true, tx),
            NewTab => app.open_new_tab(tx),
            SplitRight => app.split(Edge::Right, tx),
            SplitDown => app.split(Edge::Bottom, tx),
            NextPage => app.next_page(true),
            LastPage => app.next_page(false),
            JoinPages => app.join_pages(),
            Commands => app.find_command(tx),
            Search => app.begin_searching(false, tx),
            CloseFolders => app.folders.clear(),
            Larger => app.change_size(1, tx),
            Smaller => app.change_size(-1, tx),
            UsualSize => app.change_size(0, tx),
            Command::File(act) => {
                if let Some(spot) = app.seen_file() {
                    act.run(app, &spot, tx);
                }
            }
            NewSprite => app.show_over(Some(Over::NewSprite), tx),
            NewTiles => app.show_over(Some(Over::NewTiles), tx),
            NewMap => app.show_over(Some(Over::NewMap), tx),
            NewSound => app.show_over(Some(Over::NewSound), tx),
            NewSong => app.show_over(Some(Over::NewSong), tx),
            FromTiled => app.take_from_tiled(),
            MarkTiles => app.mark_picture(),
            Sprite(act) => act.run(app, tx),
            Map(act) => act.run(app, tx),
            Text(act) => act.run(app, tx),
            Song(act) => act.run(app, tx),
            New => app.show_over(Some(Over::NewGame), tx),
            Open => app.ask_for_project(tx),
            Find => app.show_over(Some(Over::Palette), tx),
            Source => app.show_source(!app.is_source()),
            CloseFile => app.close_shown(),
            OpenClosed => app.open_closed(),
            NextFile => app.step(true),
            LastFile => app.step(false),
            Left => app.toggle(Dock::Left),
            Right => app.toggle(Dock::Right),
            Bottom => app.toggle(Dock::Bottom),
            Command::Panel(panel) => app.show_or_hide(panel),
            ResetPanels => app.reset_panels(),
            ReadAgain => app.read_again(),
            Export => app.ask_for_export(tx),
            ShowFolder => {
                if let Some(folder) = app.project.as_ref().map(|it| it.folder.clone()) {
                    app.open_outside(&folder, tx);
                }
            }
            OpenOutside => {
                if let Some(path) = app.opened().map(|opened| opened.file.path.clone()) {
                    app.open_file_outside(&path, tx);
                }
            }
            Theme => app.change_theme(Some(!app.was_dark.get()), tx),
            Settings => app.show_over(Some(Over::Settings), tx),
            Docs => app.show_docs(tx),
            SearchDocs => app.search_docs("", tx),
        }
    }

    /// It in a menu.
    pub fn item(self, app: &App) -> MenuItem {
        let item = MenuItem::new(self.name(app))
            .icon(self.icon())
            .on_select_tx(move |app: &mut App, tx| self.run(app, tx));
        match self.keys() {
            Some(keys) => item.shortcut(keys),
            None => item,
        }
    }
}
