//! Everything that can be done from anywhere. The keys, the menus, the buttons' tooltips and
//! the list of commands are all made from this one list.

use rune::{Icon, Key, KeyEvent, Tx};
use rune_kit::MenuItem;

use crate::files::Content;
use crate::icons;
use crate::live::Live;
use crate::studio::{Over, Studio};

/// Something that can be done.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    Play,
    Stop,
    /// Writes what was changed in the running game into its program.
    Keep,
    New,
    Open,
    Find,
    CloseFile,
    OpenClosed,
    NextFile,
    LastFile,
    Source,
    Files,
    Details,
    Output,
    ReadAgain,
    ShowFolder,
    OpenOutside,
    Theme,
    Settings,
}

use Command::*;

impl Command {
    /// Every one, in the order they are listed.
    pub const ALL: [Command; 19] = [
        Play,
        Stop,
        Keep,
        New,
        Open,
        Find,
        CloseFile,
        OpenClosed,
        NextFile,
        LastFile,
        Source,
        Files,
        Details,
        Output,
        ReadAgain,
        ShowFolder,
        OpenOutside,
        Theme,
        Settings,
    ];

    /// What it is called. Some do the opposite when they are used again.
    pub fn name(self, studio: &Studio) -> &'static str {
        let either = |is: bool, one, other| if is { one } else { other };
        match self {
            Play => either(studio.is_running(), "Play again", "Play"),
            Stop => "Stop",
            Keep => "Keep the changes in the code",
            New => "New game…",
            Open => "Open a game…",
            Find => "Find a file or a command",
            Source => either(studio.is_source(), "Show the page", "Show the source"),
            Files => either(studio.sidebar.is_open(), "Hide the files", "Show the files"),
            Details => {
                either(studio.shown_panel().is_open(), "Hide the details", "Show the details")
            }
            Output => either(studio.is_output_open, "Hide the output", "Show the output"),
            ReadAgain => "Read the folder again",
            ShowFolder => "Show the folder",
            OpenOutside => "Open the file in its own app",
            Theme => either(studio.was_dark.get(), "Use the light theme", "Use the dark theme"),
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
            Files => "Show or hide the files",
            Details => "Show or hide the details",
            Output => "Show or hide the output",
            Theme => "Use the other theme",
            Settings => "Settings",
            CloseFile => "Close the file",
            OpenClosed => "Open what was closed",
            NextFile => "Next file",
            LastFile => "Previous file",
            Stop => "Stop",
            Keep => "Keep the changes in the code",
            Find => "Find a file or a command",
            ReadAgain => "Read the folder again",
            ShowFolder => "Show the folder",
            OpenOutside => "Open the file in its own app",
        }
    }

    pub fn icon(self) -> &'static Icon {
        match self {
            Play => &icons::PLAY,
            Stop => &icons::STOP,
            Keep => &icons::SAVE,
            New => &icons::NEW,
            Open => &icons::FOLDER_OPEN,
            Find => &icons::SEARCH,
            Source => &icons::SOURCE,
            Files => &icons::SIDE_LEFT,
            Details => &icons::SIDE_RIGHT,
            Output => &icons::SIDE_BOTTOM,
            ReadAgain => &icons::AGAIN,
            ShowFolder => &icons::FOLDER,
            OpenOutside => &icons::OPEN_OUTSIDE,
            Theme => &icons::CONTRAST,
            Settings => &icons::SETTINGS,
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
            Files => 'b',
            Details => 'i',
            Output => 'j',
            ReadAgain => return Some(('r', true)),
            Settings => ',',
            CloseFile => 'w',
            OpenClosed => return Some(('t', true)),
            NextFile => '\t',
            LastFile => return Some(('\t', true)),
            Keep => 's',
            ShowFolder | OpenOutside | Theme => return None,
        };
        Some((key, false))
    }

    /// How its key is written.
    pub fn keys(self) -> Option<String> {
        let (key, is_shifted) = self.key()?;
        if key == '\t' {
            let (control, shift) =
                if cfg!(target_os = "macos") { ("⌃", "⇧") } else { ("Ctrl ", "Shift ") };
            return Some(format!("{control}{}Tab", if is_shifted { shift } else { "" }));
        }
        let key = key.to_ascii_uppercase();
        Some(match (cfg!(target_os = "macos"), is_shifted) {
            (true, false) => format!("⌘{key}"),
            (true, true) => format!("⇧⌘{key}"),
            (false, false) => format!("Ctrl {key}"),
            (false, true) => format!("Ctrl Shift {key}"),
        })
    }

    /// The one that a key does.
    pub fn of(event: &KeyEvent) -> Option<Command> {
        let is_it = |command: &Command| {
            command.key().is_some_and(|(key, is_shifted)| {
                let is_it = match key {
                    '\t' => event.key == Key::Tab && event.mods.ctrl,
                    key => event.key == Key::Command(key),
                };
                is_it && event.mods.shift == is_shifted
            })
        };
        Command::ALL.into_iter().find(is_it)
    }

    /// Whether it does anything now.
    pub fn can(self, studio: &Studio) -> bool {
        match self {
            Play | ReadAgain | ShowFolder => studio.project.is_some(),
            Stop => studio.is_running(),
            Keep => studio.live.as_ref().is_some_and(Live::has_unkept),
            CloseFile => studio.opened().is_some(),
            OpenClosed => studio.tabs.has_closed(),
            NextFile | LastFile => studio.tabs.all().len() > 1,
            OpenOutside => studio.opened().is_some(),
            Details => studio.has_details(),
            Source => studio
                .opened()
                .is_some_and(|it| matches!(it.content, Content::Text { page: Some(_), .. })),
            New | Open | Find | Files | Output | Theme | Settings => true,
        }
    }

    /// Does it, if it can be done now.
    pub fn run(self, studio: &mut Studio, tx: &mut Tx) {
        if !self.can(studio) {
            return;
        }
        match self {
            Play => studio.play(),
            Stop => studio.stop(),
            Keep => studio.keep(None),
            New => studio.show_over(Some(Over::NewGame), tx),
            Open => studio.ask_for_project(tx),
            Find => studio.show_over(Some(Over::Palette), tx),
            Source => studio.show_source(!studio.is_source()),
            CloseFile => studio.close_shown(),
            OpenClosed => studio.open_closed(),
            NextFile => studio.step(true),
            LastFile => studio.step(false),
            Files => studio.sidebar.toggle(),
            Details => studio.toggle_panel(),
            Output => studio.toggle_output(),
            ReadAgain => studio.read_again(),
            ShowFolder => {
                if let Some(folder) = studio.project.as_ref().map(|it| it.folder.clone()) {
                    studio.open_outside(&folder, tx);
                }
            }
            OpenOutside => {
                if let Some(path) = studio.opened().map(|opened| opened.file.path.clone()) {
                    studio.open_file_outside(&path, tx);
                }
            }
            Theme => studio.change_theme(Some(!studio.was_dark.get()), tx),
            Settings => studio.show_over(Some(Over::Settings), tx),
        }
    }

    /// It in a menu.
    pub fn item(self, studio: &Studio) -> MenuItem {
        let item = MenuItem::new(self.name(studio))
            .icon(self.icon())
            .on_select_tx(move |studio: &mut Studio, tx| self.run(studio, tx));
        match self.keys() {
            Some(keys) => item.shortcut(keys),
            None => item,
        }
    }
}
