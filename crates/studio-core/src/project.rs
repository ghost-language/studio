//! A game's folder, and what is in it.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use crate::map::{MAP_ENDING, TILES_ENDING};
use crate::sprite::ENDING;

/// A folder with more files than this isn't a game, and listing them all takes too long.
const MOST_FILES: usize = 20_000;

/// Folders that hold what a tool made, not what somebody did.
const NOT_OURS: [&str; 3] = ["target", "node_modules", "dist"];

/// What a file is to a game, which decides how it is shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Kind {
    /// A Ghost program.
    Code,
    /// A picture, such as a sprite sheet.
    Picture,
    /// A sound or a piece of music.
    Sound,
    /// Data that a game reads, such as a map.
    Data,
    /// Anything else.
    Other,
}

impl Kind {
    /// Every kind, in the order they are listed.
    pub const ALL: [Kind; 5] = [Kind::Code, Kind::Picture, Kind::Sound, Kind::Data, Kind::Other];

    /// The kind of a file, going by its name.
    pub fn of(name: &str) -> Kind {
        let end = name.rsplit_once('.').map(|(_, end)| end.to_ascii_lowercase());
        match end.as_deref() {
            Some("gs") => Kind::Code,
            Some("png" | "jpg" | "jpeg" | "gif" | "sprite") => Kind::Picture,
            Some("wav" | "ogg" | "mp3") => Kind::Sound,
            Some("json" | "tmj" | MAP_ENDING | TILES_ENDING) => Kind::Data,
            _ => Kind::Other,
        }
    }

    /// What several files of this kind are called.
    pub fn title(self) -> &'static str {
        match self {
            Kind::Code => "Code",
            Kind::Picture => "Pictures",
            Kind::Sound => "Sounds",
            Kind::Data => "Data",
            Kind::Other => "Other files",
        }
    }
}

/// A file of a project.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct File {
    /// Where it is in the project's folder, with `/` between the parts on every system.
    pub path: String,
    /// What it is.
    pub kind: Kind,
    /// How many bytes it has.
    pub size: u64,
    /// When it was changed last, if the system knows.
    pub changed: Option<SystemTime>,
}

impl File {
    /// Its name, without the folders it is in.
    pub fn name(&self) -> &str {
        self.path.rsplit_once('/').map_or(&self.path, |(_, name)| name)
    }

    /// The folder it is in, which is empty for the project's own.
    pub fn folder(&self) -> &str {
        self.path.rsplit_once('/').map_or("", |(folder, _)| folder)
    }

    /// What it is called, more exactly than its kind.
    pub fn what(&self) -> &'static str {
        let end = self.name().rsplit_once('.').map(|(_, end)| end.to_ascii_lowercase());
        match (self.kind, end.as_deref()) {
            (Kind::Code, _) => "Ghost code",
            (Kind::Picture, Some(ENDING)) => "Sprite",
            (Kind::Picture, _) => "Picture",
            (Kind::Sound, _) => "Sound",
            (Kind::Data, Some(MAP_ENDING)) => "Map",
            (Kind::Data, Some(TILES_ENDING)) => "Tiles",
            (Kind::Data, _) => "Data",
            (Kind::Other, Some("md" | "markdown")) => "Markdown",
            (Kind::Other, Some("wgsl" | "glsl")) => "Shader",
            (Kind::Other, _) => "File",
        }
    }

    /// Whether it is a sprite with its layers and frames.
    pub fn is_sprite(&self) -> bool {
        self.what() == "Sprite"
    }

    /// Whether it is a map.
    pub fn is_map(&self) -> bool {
        self.what() == "Map"
    }

    /// Whether it says what is known of the tiles in a picture.
    pub fn is_tiles(&self) -> bool {
        self.what() == "Tiles"
    }

    /// Whether it is a PNG, which can be drawn on as well.
    pub fn is_png(&self) -> bool {
        self.kind == Kind::Picture && self.path.to_ascii_lowercase().ends_with(".png")
    }

    /// Whether it is Markdown, which is shown as a page.
    pub fn is_page(&self) -> bool {
        self.what() == "Markdown"
    }

    /// How big it is, for somebody to read.
    pub fn size(&self) -> String {
        match self.size {
            1 => "1 byte".to_owned(),
            bytes @ 0..1000 => format!("{bytes} bytes"),
            bytes @ 1000..1_000_000 => format!("{:.1} kB", bytes as f64 / 1e3),
            bytes => format!("{:.1} MB", bytes as f64 / 1e6),
        }
    }
}

/// A game that is open. Its folder is all there is to it.
#[derive(Clone, Debug)]
pub struct Project {
    /// The folder, as an absolute path.
    pub folder: PathBuf,
    /// The folder's name.
    pub name: String,
    /// Its files: `main.gs` first, then by kind and path.
    pub files: Vec<File>,
    /// Its folders, empty ones too, in no order.
    pub folders: Vec<String>,
}

impl Project {
    /// Opens a folder, or says in a sentence why it can't.
    pub fn open(folder: &Path) -> Result<Project, String> {
        let shown = folder.display();
        let folder = folder.canonicalize().map_err(|why| format!("can't open `{shown}`: {why}"))?;
        if !folder.join("main.gs").is_file() {
            return Err(format!("`{shown}` has no `main.gs`, which is what a game starts with"));
        }
        let (mut files, mut inside) = (Vec::new(), Vec::new());
        let mut folders = vec![(folder.clone(), String::new())];
        while let Some((from, before)) = folders.pop() {
            // One that can't be read is left out, rather than all the others with it.
            let Ok(entries) = fs::read_dir(&from) else { continue };
            for entry in entries.flatten() {
                let Ok(name) = entry.file_name().into_string() else { continue };
                // A link isn't followed, as it may lead back to where it is.
                let Ok(about) = entry.metadata() else { continue };
                if name.starts_with('.') {
                    continue;
                }
                let path = format!("{before}{name}");
                if about.is_dir() && !NOT_OURS.contains(&&*name) {
                    folders.push((entry.path(), format!("{path}/")));
                    inside.push(path);
                } else if about.is_file() {
                    let (kind, changed) = (Kind::of(&name), about.modified().ok());
                    files.push(File { path, kind, size: about.len(), changed });
                }
            }
            if files.len() > MOST_FILES {
                return Err(format!("`{shown}` has more than {MOST_FILES} files"));
            }
        }
        files.sort_by_cached_key(|file| {
            (file.kind, file.path != "main.gs", file.path.to_lowercase(), file.path.clone())
        });
        let name =
            folder.file_name().map_or_else(|| shown.to_string(), |name| name.display().to_string());
        Ok(Project { folder, name, files, folders: inside })
    }

    /// Where a file of it is on the disk.
    pub fn place(&self, file: &File) -> PathBuf {
        self.folder.join(&file.path)
    }

    /// The file that a link in another one leads to, such as `../art/hero.png#top`.
    pub fn linked(&self, from: &File, link: &str) -> Option<&File> {
        let link = link.split(['#', '?']).next().unwrap_or_default().replace("%20", " ");
        // A link that starts with `/` starts in the game's folder, as it does on a website.
        let folder = if link.starts_with('/') { "" } else { from.folder() };
        let mut parts: Vec<&str> = folder.split('/').filter(|part| !part.is_empty()).collect();
        for part in link.split('/') {
            match part {
                "" | "." => {}
                // It leads out of the game.
                ".." => drop(parts.pop()?),
                _ => parts.push(part),
            }
        }
        let path = parts.join("/");
        self.files.iter().find(|file| file.path == path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A folder that is there for one test.
    struct Folder(PathBuf);

    impl Folder {
        fn new(name: &str, files: &[&str]) -> Folder {
            let folder = std::env::temp_dir().join(format!("studio-{name}-{}", std::process::id()));
            for file in files {
                let path = folder.join(file);
                fs::create_dir_all(path.parent().unwrap()).unwrap();
                fs::write(path, "12345").unwrap();
            }
            fs::create_dir_all(&folder).unwrap();
            Folder(folder)
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn paths(files: &[File]) -> Vec<&str> {
        files.iter().map(|file| &*file.path).collect()
    }

    #[test]
    fn lists_a_games_files_by_kind_with_main_first() {
        let names = [
            "world.gs",
            "main.gs",
            "Battle.gs",
            "resources/hero.PNG",
            "resources/hit.wav",
            "maps/town.json",
            "README.md",
        ];
        let folder = Folder::new("lists", &names);
        let project = Project::open(&folder.0).unwrap();
        let listed = [
            "main.gs",
            "Battle.gs",
            "world.gs",
            "resources/hero.PNG",
            "resources/hit.wav",
            "maps/town.json",
            "README.md",
        ];
        assert_eq!(paths(&project.files), listed);
        assert_eq!(project.files[3].kind, Kind::Picture);
        assert_eq!(project.files[3].name(), "hero.PNG");
        assert_eq!(project.files[3].folder(), "resources");
        assert_eq!(project.files[0].folder(), "");
        assert_eq!(project.files[0].size, 5);
        assert!(project.place(&project.files[3]).is_file());
    }

    #[test]
    fn leaves_out_what_is_hidden_or_made_by_a_tool() {
        let names = ["main.gs", ".git/config", ".DS_Store", "target/debug/game.gs", "dist/a.gs"];
        let folder = Folder::new("leaves", &names);
        assert_eq!(paths(&Project::open(&folder.0).unwrap().files), ["main.gs"]);
    }

    #[test]
    fn says_why_a_folder_is_not_a_game() {
        let folder = Folder::new("not", &["notes.txt"]);
        let why = Project::open(&folder.0).unwrap_err();
        assert!(why.ends_with("has no `main.gs`, which is what a game starts with"), "{why}");
        let why = Project::open(&folder.0.join("nowhere")).unwrap_err();
        assert!(why.starts_with("can't open `"), "{why}");
    }

    #[test]
    fn follows_links_between_files_but_not_out_of_the_game() {
        let folder = Folder::new("links", &["main.gs", "docs/a.md", "art/my hero.png"]);
        let project = Project::open(&folder.0).unwrap();
        let from = |path: &str| project.files.iter().find(|file| file.path == path).unwrap();
        let linked = |at, link| project.linked(from(at), link).map(|file| &*file.path);
        assert_eq!(linked("docs/a.md", "../art/my%20hero.png?raw=1"), Some("art/my hero.png"));
        assert_eq!(linked("docs/a.md", "./a.md#top"), Some("docs/a.md"));
        assert_eq!(linked("docs/a.md", "/main.gs"), Some("main.gs"));
        assert_eq!(linked("main.gs", "docs/a.md"), Some("docs/a.md"));
        assert_eq!(linked("docs/a.md", "../../main.gs"), None);
        assert_eq!(linked("docs/a.md", "https://example.com/main.gs"), None);
        assert_eq!(linked("docs/a.md", "#top"), None);
    }

    #[test]
    fn writes_sizes_for_people() {
        let file = |size| File { path: String::new(), kind: Kind::Other, size, changed: None };
        let size = |bytes| file(bytes).size();
        assert_eq!(
            [size(1), size(999), size(1500), size(2_340_000)],
            ["1 byte", "999 bytes", "1.5 kB", "2.3 MB"]
        );
    }
}
