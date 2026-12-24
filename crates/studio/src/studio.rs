//! What the app remembers while it is open, and what can be done to it.

use std::cell::Cell;
use std::collections::HashSet;
use std::path::{Path, PathBuf};

use rune::{ColorScheme, FileDialogOptions, KeyEvent, TextEdit, Tx};
use rune_kit::shell::PaneState;
use studio_core::{File, Project, folders_of};

use crate::camera::Camera;
use crate::files::{self, Content, Opened};
use crate::pictures::Pictures;
use crate::view::{EDGE, preview};

/// How wide the sidebar and the panel are to begin with.
const SIDEBAR: f32 = 256.0;
const PANEL: f32 = 300.0;
/// The least room a page needs. The panel makes way for it when a window is narrow.
const LEAST_PAGE: f32 = 320.0;

/// What the panel shows.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Details,
    Colors,
}

/// How the files are listed.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Order {
    /// As they are on the disk.
    Folders,
    /// Under what they are.
    Kinds,
}

/// The state of the window.
pub struct Studio {
    pub project: Option<Project>,
    /// Why the last thing that was tried didn't work.
    pub problem: Option<String>,
    pub opened: Option<Opened>,
    /// Where the picture that is open is looked at from.
    pub camera: Option<Camera>,
    /// The pictures of the page of Markdown that is open.
    pub pictures: Pictures,
    /// Whether Markdown is shown as it was written.
    pub is_source: bool,
    pub order: Order,
    pub is_order_open: bool,
    /// The folders that are open in the tree.
    pub folders: HashSet<String>,
    /// What is typed to find a file.
    pub find: TextEdit,
    pub is_menu_open: bool,
    pub sidebar: PaneState,
    /// Whether the panel is open. `shown_panel` says whether there is room for it.
    pub panel: PaneState,
    /// How wide the window was when it was drawn last.
    pub width: Cell<f32>,
    pub tab: Tab,
    /// The colour that was copied last.
    pub copied: Option<[u8; 4]>,
    /// Dark or light, once somebody has chosen. Before that it is what the system is.
    pub is_dark: Option<bool>,
}

impl Studio {
    /// The app as it starts, with the folder it was given.
    pub fn start() -> Studio {
        let mut studio = Studio {
            project: None,
            problem: None,
            opened: None,
            camera: None,
            pictures: Pictures::new(),
            is_source: false,
            order: Order::Folders,
            is_order_open: false,
            folders: HashSet::new(),
            find: TextEdit::new(""),
            is_menu_open: false,
            sidebar: PaneState::new(SIDEBAR).range(200.0, 420.0),
            panel: PaneState::new(PANEL).range(240.0, 480.0),
            width: Cell::new(f32::INFINITY),
            tab: Tab::Details,
            copied: None,
            is_dark: None,
        };
        if let Some(folder) = rune::extra_args().first() {
            studio.open_project(Path::new(folder));
        }
        studio
    }

    /// Opens a game, and the file it starts with.
    pub fn open_project(&mut self, folder: &Path) {
        match Project::open(folder) {
            Ok(project) => {
                self.camera = None;
                let first = project.files.first().map(|file| files::open(&project, file));
                self.project = Some(project);
                self.folders.clear();
                self.show_opened(first);
                self.problem = None;
                self.find = TextEdit::new("");
                self.tab = Tab::Details;
            }
            Err(why) => self.problem = Some(why),
        }
    }

    /// Shows a file.
    pub fn open_file(&mut self, file: &File) {
        let Some(project) = &self.project else { return };
        if self.opened.as_ref().is_some_and(|opened| opened.file == *file) {
            return;
        }
        let opened = files::open(project, file);
        if !matches!(opened.content, Content::Picture { .. }) {
            self.tab = Tab::Details;
        }
        self.copied = None;
        self.problem = None;
        self.camera = None;
        self.show_opened(Some(opened));
    }

    /// Shows what was read. A picture that is as large as before is still seen from the same
    /// place, which is what somebody wants who draws it in another app.
    fn show_opened(&mut self, opened: Option<Opened>) {
        self.camera = match &opened {
            Some(Opened { content: Content::Picture { width, height, .. }, .. }) => Some(
                self.camera
                    .take()
                    .filter(|camera| camera.is_for(*width, *height))
                    .unwrap_or_else(|| Camera::new(*width, *height)),
            ),
            _ => None,
        };
        if let Some(Opened { file, .. }) = &opened {
            self.folders.extend(folders_of(&file.path).map(str::to_owned));
        }
        let page = opened.as_ref().map(|opened| opened.file.clone());
        self.pictures.turn_to(self.project.clone().zip(page));
        self.opened = opened;
    }

    /// Opens a folder of the tree, or closes it.
    pub fn toggle_folder(&mut self, path: &str) {
        if !self.folders.remove(path) {
            self.folders.insert(path.to_owned());
        }
    }

    /// Goes where a link of the open page leads.
    pub fn follow(&mut self, link: &str, tx: &mut Tx) {
        if link.contains("://") || link.starts_with("mailto:") {
            if let Err(why) = tx.open_url(link) {
                self.problem = Some(format!("can't open `{link}`: {why}"));
            }
            return;
        }
        let from = self.project.as_ref().zip(self.opened.as_ref());
        match from.and_then(|(project, opened)| project.linked(&opened.file, link)).cloned() {
            Some(file) => self.open_file(&file),
            None => self.problem = Some(format!("there is no file at `{link}`")),
        }
    }

    /// Reads the folder again, and the file that is open.
    pub fn read_again(&mut self) {
        let Some(folder) = self.project.as_ref().map(|project| project.folder.clone()) else {
            return;
        };
        match Project::open(&folder) {
            Ok(project) => {
                let path = self.opened.take().map(|opened| opened.file.path);
                let file = project.files.iter().find(|file| Some(&file.path) == path.as_ref());
                let opened = file.map(|file| files::open(&project, file));
                self.project = Some(project);
                self.show_opened(opened);
                self.problem = None;
            }
            Err(why) => self.problem = Some(why),
        }
    }

    /// Asks for a folder to open.
    pub fn ask_for_project(&mut self, tx: &mut Tx) {
        let options = FileDialogOptions {
            title: "Open a game".to_owned(),
            directory: self.project.as_ref().and_then(|it| it.folder.parent()).map(PathBuf::from),
            ..FileDialogOptions::default()
        };
        tx.open_folder(options, |studio: &mut Studio, answer, _| match answer {
            Ok(Some(folder)) => studio.open_project(&folder),
            Ok(None) => {}
            Err(why) => studio.problem = Some(format!("can't ask for a folder: {why}")),
        });
    }

    /// Opens a file or folder as the system does.
    pub fn open_outside(&mut self, path: &Path, tx: &mut Tx) {
        if let Err(why) = tx.open_path(path) {
            self.problem = Some(format!("can't open `{}`: {why}", path.display()));
        }
    }

    /// The panel, closed if nothing is open or the window has no room for it.
    pub fn shown_panel(&self) -> PaneState {
        let mut panel = self.panel;
        let beside = if self.sidebar.is_open() { self.sidebar.width() } else { 0.0 };
        let has_room = self.width.get() - beside - panel.width() >= LEAST_PAGE;
        panel.set_open(panel.is_open() && self.opened.is_some() && has_room);
        panel
    }

    /// How wide the page is.
    pub fn page_width(&self) -> f32 {
        let side = |pane: PaneState| if pane.is_open() { pane.width() } else { EDGE };
        self.width.get() - side(self.sidebar) - side(self.shown_panel())
    }

    /// Closes the panel, or opens it. The sidebar makes way if there isn't room for both.
    pub fn toggle_panel(&mut self) {
        let is_shown = self.shown_panel().is_open();
        self.panel.set_open(!is_shown);
        if !is_shown && !self.shown_panel().is_open() && self.opened.is_some() {
            self.sidebar.set_open(false);
        }
    }

    /// Changes between dark and light, given which it is now.
    pub fn change_theme(&mut self, is_dark: bool, tx: &mut Tx) {
        self.is_dark = Some(!is_dark);
        tx.set_color_scheme(if is_dark { ColorScheme::Light } else { ColorScheme::Dark });
    }

    /// The keys that work everywhere.
    pub fn on_key(&mut self, key: &KeyEvent, tx: &mut Tx) -> bool {
        if key.is_command('k') {
            self.sidebar.set_open(true);
            tx.focus_when_shown("find", true);
        } else if key.is_command('b') {
            self.sidebar.toggle();
        } else if key.is_command('i') {
            self.toggle_panel();
        } else if key.is_command('o') {
            self.ask_for_project(tx);
        } else if key.is_command('e') {
            self.is_source = !self.is_source;
        } else if key.is_command('r') {
            self.read_again();
        } else {
            return self.camera.as_mut().is_some_and(|camera| preview::on_key(camera, key));
        }
        true
    }

    /// Shows the first file whose path ends so, for a picture of the window.
    fn show(&mut self, end: &str) {
        let files = self.project.iter().flat_map(|project| &project.files);
        if let Some(file) = files.into_iter().find(|file| file.path.ends_with(end)).cloned() {
            self.open_file(&file);
        }
    }
}

/// A name, and what is done to show it.
type Scene = (&'static str, fn(&mut Studio));

/// What `--scene` can show, for pictures of the window.
pub const SCENES: &[Scene] = &[
    ("code", |studio| studio.show(".gs")),
    ("picture", |studio| studio.show(".png")),
    ("colors", |studio| {
        studio.show(".png");
        studio.tab = Tab::Colors;
    }),
    ("closer", |studio| {
        studio.show(".png");
        if let Some(camera) = &mut studio.camera {
            camera.zoom_to(12.0, None);
            camera.move_by([300.0, 800.0]);
        }
    }),
    ("page", |studio| studio.show(".md")),
    ("source", |studio| {
        studio.show(".md");
        studio.is_source = true;
    }),
    ("shader", |studio| studio.show(".wgsl")),
    ("data", |studio| studio.show(".json")),
    ("kinds", |studio| {
        studio.order = Order::Kinds;
        studio.show(".png");
    }),
    ("order", |studio| studio.is_order_open = true),
    ("sound", |studio| studio.show(".wav")),
    ("menu", |studio| studio.is_menu_open = true),
    ("alone", |studio| {
        studio.show(".png");
        studio.sidebar.set_open(false);
        studio.panel.set_open(false);
    }),
];
