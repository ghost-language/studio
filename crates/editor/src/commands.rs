//! Everything that can be done from anywhere. The keys, the menus, the buttons' tooltips and
//! the list of commands are all made from this one list.

use editor_core::{Dock, Panel};
use rune::{Icon, Key, KeyEvent, Tx};
use rune_kit::MenuItem;

use crate::act::{self, Act};
use crate::app::{App, Over};
use crate::docks;
use crate::docs;
use crate::icons;
use crate::live::Live;
use crate::map_act::{self, MapAct};
use crate::song_act::{self, SongAct};
use crate::tabs::Shown;
use crate::text::TextEditor;
use crate::text_act::{self, TextAct};

/// The key for help, F1, as a letter among the others.
const HELP: char = '\u{f704}';

/// Something that can be done.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    Play,
    Stop,
    /// Writes what was changed in the running game into its program.
    Keep,
    /// Saves the sprite or the map that is seen.
    Save,
    New,
    NewSprite,
    /// Makes a picture for tiles, and what is known of them.
    NewTiles,
    Open,
    Find,
    CloseFile,
    OpenClosed,
    NextFile,
    LastFile,
    Source,
    /// The sides of the window.
    Left,
    Right,
    Bottom,
    /// Puts every panel where it was at first.
    ResetPanels,
    ReadAgain,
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

impl Command {
    /// Every one of the app itself, in the order they are listed.
    const OWN: [Command; 30] = [
        Play,
        Stop,
        Save,
        Keep,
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
        CloseFile,
        OpenClosed,
        NextFile,
        LastFile,
        Source,
        Left,
        Right,
        Bottom,
        ResetPanels,
        ReadAgain,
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
        Command::OWN
            .into_iter()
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

    /// The key that does it with the system's command key, and whether Shift is held too. Tab is
    /// held with Control on every system.
    fn key(self) -> Option<(char, bool)> {
        let key = match self {
            Play => 'r',
            Stop => '.',
            New => 'n',
            Open => 'o',
            Find => 'k',
            Source => 'e',
            Left => 'b',
            Right => 'i',
            Bottom => 'j',
            ReadAgain => return Some(('r', true)),
            Settings => ',',
            Docs => HELP,
            SearchDocs => return Some((HELP, true)),
            CloseFile => 'w',
            OpenClosed => return Some(('t', true)),
            NextFile => '\t',
            LastFile => return Some(('\t', true)),
            // Only one of them has something to do, mostly.
            Save | Keep => 's',
            NewSprite => return Some(('n', true)),
            NewMap => return Some(('m', true)),
            // Its keys are in the list of what can be done to one.
            Sprite(_) | Map(_) | Text(_) | Song(_) | ShowFolder | OpenOutside | Theme => {
                return None;
            }
            NewSound | NewSong => return None,
            FromTiled | MarkTiles | NewTiles | ResetPanels | Command::Panel(_) => return None,
        };
        Some((key, false))
    }

    /// How its key is written.
    pub fn keys(self) -> Option<String> {
        if let Sprite(act) = self {
            return act.keys();
        }
        if let Map(act) = self {
            return act.keys();
        }
        if let Text(act) = self {
            return act.keys();
        }
        if let Song(act) = self {
            return act.keys();
        }
        let (key, is_shifted) = self.key()?;
        if key == '\t' {
            let (control, shift) =
                if cfg!(target_os = "macos") { ("⌃", "⇧") } else { ("Ctrl ", "Shift ") };
            return Some(format!("{control}{}Tab", if is_shifted { shift } else { "" }));
        }
        if key == HELP {
            let shift = if cfg!(target_os = "macos") { "⇧" } else { "Shift " };
            return Some(format!("{}F1", if is_shifted { shift } else { "" }));
        }
        let key = key.to_ascii_uppercase();
        Some(match (cfg!(target_os = "macos"), is_shifted) {
            (true, false) => format!("⌘{key}"),
            (true, true) => format!("⇧⌘{key}"),
            (false, false) => format!("Ctrl {key}"),
            (false, true) => format!("Ctrl Shift {key}"),
        })
    }

    /// The one that a key does. If there are two, it is the one that has something to do.
    pub fn of(event: &KeyEvent, app: &App) -> Option<Command> {
        let is_it = |command: &Command| {
            command.key().is_some_and(|(key, is_shifted)| {
                let is_it = match key {
                    '\t' => event.key == Key::Tab && event.mods.ctrl,
                    HELP => event.key == Key::Function(1),
                    key => event.key == Key::Command(key),
                };
                is_it && event.mods.shift == is_shifted
            })
        };
        let mut those = Command::OWN.into_iter().filter(is_it);
        let first = those.next()?;
        // In a program that key asks about what the caret is at.
        if first == Docs && app.text().is_some_and(TextEditor::is_ghost) {
            return None;
        }
        Some(if first.can(app) { first } else { those.find(|it| it.can(app)).unwrap_or(first) })
    }

    /// Whether it does anything now.
    pub fn can(self, app: &App) -> bool {
        match self {
            Play | ReadAgain | ShowFolder | NewSprite | NewTiles | NewMap | NewSound | NewSong => {
                app.project.is_some()
            }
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
            OpenOutside => app.opened().is_some_and(|it| !docs::is_doc(&it.file.path)),
            Left => app.can_open(Dock::Left),
            Right => app.can_open(Dock::Right),
            Bottom => app.can_open(Dock::Bottom),
            Command::Panel(panel) => app.has(panel),
            Source => app.tabs.shown().is_some_and(Shown::has_page),
            New | Open | Find | Theme | Settings | Docs | SearchDocs | ResetPanels => true,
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
            Keep => app.keep(None),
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
