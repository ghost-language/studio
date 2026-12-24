//! How sprites are kept: when they are saved, when they were changed elsewhere, and what is put
//! aside so that nothing is lost when the app ends by itself.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use rune::Tx;
use studio_core::sprite::{ENDING, Sprite, SpriteFile, png};
use studio_core::{File, Kind, write_file};

use crate::art::Editor;
use crate::files::{self, Content};
use crate::studio::Studio;
use crate::tabs::Shown;

/// How long something is only in the window before it is put aside.
const SOON: Duration = Duration::from_secs(4);

/// What is said over a sprite, with what can be done about it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Bar {
    /// It has changes from last time that were never saved.
    Found,
    /// It was changed here and in another app.
    Clash,
    /// Its file is gone.
    Gone,
    /// It is written by a sprite with layers, whose path this is.
    MadeBy(String),
}

/// What is known of the changes that aren't saved.
#[derive(Clone, Copy, Debug, Default)]
pub struct Aside {
    /// What was put aside.
    revision: u64,
    /// When there is something to put aside.
    due: Option<Instant>,
    is_there: bool,
}

/// A name in a folder that nothing has yet: `hero.sprite`, or `hero-2.sprite`.
fn free_name(folder: &Path, stem: &str) -> String {
    let name = |at: u32| match at {
        1 => format!("{stem}.{ENDING}"),
        _ => format!("{stem}-{at}.{ENDING}"),
    };
    (1..).map(name).find(|it| !folder.join(it).exists()).unwrap_or_default()
}

/// The picture that a sprite writes for the game, if the name is one in its own folder.
fn export_of(file: &SpriteFile) -> Option<&str> {
    let name = file.exports.as_deref()?;
    let is_ours = !name.contains(['/', '\\', ':']) && !name.starts_with('.');
    (is_ours && name.to_ascii_lowercase().ends_with(".png")).then_some(name)
}

/// What a file is after it was written.
fn file_at(folder: &Path, path: &str) -> File {
    let about = fs::metadata(folder.join(path)).ok();
    File {
        path: path.to_owned(),
        kind: Kind::of(path),
        size: about.as_ref().map_or(0, fs::Metadata::len),
        changed: about.and_then(|it| it.modified().ok()),
    }
}

/// Writes a sprite. Answers the path it has now, which is another one if it was a picture and
/// has become more than that.
fn write(folder: &Path, path: &str, editor: &mut Editor) -> Result<String, String> {
    let (inside, name) = path.rsplit_once('/').map_or(("", path), |(inside, name)| (inside, name));
    let beside = folder.join(inside);
    let put = |name: &str, bytes: Vec<u8>| {
        write_file(&beside.join(name), &bytes).map_err(|why| format!("can't write `{name}`: {why}"))
    };
    if editor.is_picture && editor.sprite().is_plain() {
        let sprite = editor.sprite();
        put(name, png(&sprite.flatten(0, sprite.area()))?)?;
        return Ok(path.to_owned());
    }
    let mut now = name.to_owned();
    if editor.is_picture {
        now = free_name(&beside, name.rsplit_once('.').map_or(name, |(stem, _)| stem));
        editor.file.exports = Some(name.to_owned());
    }
    let file = editor.file();
    put(&now, file.write()?)?;
    editor.is_picture = false;
    if let Some(name) = export_of(&file) {
        put(name, png(&file.sprite.sheet())?)?;
    }
    Ok(if inside.is_empty() { now } else { format!("{inside}/{now}") })
}

impl Studio {
    /// Whether the sprite that is seen has changes that aren't saved.
    pub fn is_changed(&self) -> bool {
        self.sprite().is_some_and(|it| it.document.is_changed())
    }

    /// Saves the sprite that is seen.
    pub fn save_shown(&mut self) {
        let path = self.shown_path().to_owned();
        self.save(&path);
    }

    /// Saves a sprite that is open. Answers whether it is saved now.
    pub fn save(&mut self, path: &str) -> bool {
        let Some(folder) = self.project.as_ref().map(|it| it.folder.clone()) else { return false };
        let art = &self.art;
        let Some(shown) = self.tabs.find_mut(path) else { return false };
        let Content::Sprite(editor) = &mut shown.opened.content else { return false };
        editor.document.settle();
        match write(&folder, path, editor) {
            Ok(now) => {
                editor.document.set_saved();
                editor.bar = None;
                editor.refresh(art);
                let gone = std::mem::take(&mut editor.aside);
                shown.opened.file = file_at(&folder, &now);
                self.art.note = None;
                self.art.said = (now != path).then(|| {
                    let name = shown.opened.file.name();
                    format!(
                        "Kept as {name}, as a PNG has no layers or frames. It writes the PNG too."
                    )
                });
                if gone.is_there {
                    self.forget_aside(path);
                }
                self.catch_up();
                true
            }
            Err(why) => {
                self.art.note = Some(format!("It isn't saved: {why}"));
                false
            }
        }
    }

    // What was changed elsewhere.

    /// Reads the sprite that is seen again, and lets go of what was done to it.
    pub fn use_theirs(&mut self) {
        let path = self.shown_path().to_owned();
        self.forget_aside(&path);
        let Some(project) = &self.project else { return };
        let Some(file) = project.files.iter().find(|it| it.path == path) else { return };
        let opened = files::open(project, file);
        if let Some(shown) = self.tabs.shown_mut() {
            shown.take(opened);
        }
        self.turn_to_shown();
    }

    /// Goes on with the sprite as it is here.
    pub fn keep_mine(&mut self) {
        if let Some(editor) = self.sprite_mut() {
            editor.bar = None;
        }
    }

    /// Opens the sprite that writes the picture that is seen.
    pub fn open_maker(&mut self) {
        let Some(Bar::MadeBy(path)) = self.sprite().and_then(|it| it.bar.clone()) else { return };
        let files = self.project.iter().flat_map(|it| &it.files);
        if let Some(file) = files.into_iter().find(|it| it.path == path).cloned() {
            self.open_file(&file);
        }
    }

    // Closing.

    /// Closes files, once it is said what is to become of those with changes.
    pub fn close_files(&mut self, paths: Vec<String>) {
        if self.unsaved(&paths).is_empty() {
            self.close_now(&paths);
        } else {
            self.closing = Some(paths);
        }
    }

    /// Those of the files that have changes.
    pub fn unsaved(&self, paths: &[String]) -> Vec<&File> {
        let all = self.tabs.all().iter();
        all.filter(|it| it.is_changed() && paths.iter().any(|path| path == it.path()))
            .map(|it| &it.opened.file)
            .collect()
    }

    /// Says what becomes of the changes in the files that are to be closed: they are saved, let
    /// go of, or everything stays as it is.
    pub fn answer_closing(&mut self, saves: Option<bool>) {
        let (Some(paths), Some(saves)) = (self.closing.take(), saves) else { return };
        let unsaved: Vec<String> =
            self.unsaved(&paths).into_iter().map(|it| it.path.clone()).collect();
        let mut left = paths;
        for path in unsaved.iter().filter(|_| saves) {
            if !self.save(path) {
                // One that can't be saved stays, and it is said why.
                left.retain(|it| it != path);
                self.go_to_tab(path);
            }
        }
        self.close_now(&left);
        if !saves {
            // After they are closed, as whatever is left behind is put aside.
            unsaved.iter().for_each(|it| self.forget_aside(it));
        }
    }

    // What is put aside.

    /// Where a file's changes are put until they are saved.
    fn aside_of(&self, path: &str) -> Option<PathBuf> {
        let folder = self.settings_file.as_ref()?.parent()?.join("unsaved");
        let whole = self.project.as_ref()?.folder.join(path);
        // A short sum of the whole path, which is the same in every version of the app.
        let sum = whole.to_string_lossy().bytes().fold(0xcbf2_9ce4_8422_2325_u64, |sum, it| {
            (sum ^ u64::from(it)).wrapping_mul(0x0100_0000_01b3)
        });
        let name = whole.file_stem()?.to_string_lossy().into_owned();
        Some(folder.join(format!("{name}-{sum:016x}.{ENDING}")))
    }

    fn forget_aside(&self, path: &str) {
        if let Some(aside) = self.aside_of(path) {
            // Mostly there is none.
            _ = fs::remove_file(aside);
        }
    }

    /// Puts the changes of the sprite that is seen aside, some time after they were made.
    pub fn look_after(&mut self, tx: &mut Tx) {
        let path = self.shown_path().to_owned();
        let Some(editor) = self.sprite_mut() else { return };
        if !editor.document.is_changed() {
            // It is again as it was saved.
            if std::mem::take(&mut editor.aside).is_there {
                self.forget_aside(&path);
            }
            return;
        }
        if editor.aside.revision == editor.document.revision() {
            return;
        }
        let now = Instant::now();
        let due = *editor.aside.due.get_or_insert(now + SOON);
        if now < due || editor.document.is_busy() {
            return tx
                .wake_after(due.saturating_duration_since(now).max(Duration::from_millis(200)));
        }
        self.put_aside(&path);
    }

    /// Puts aside whatever isn't saved, in all the files that are open.
    pub fn put_all_aside(&mut self) {
        let changed = self.tabs.all().iter().filter(|it| it.is_changed());
        let changed: Vec<String> = changed.map(|it| it.path().to_owned()).collect();
        changed.iter().for_each(|it| self.put_aside(it));
    }

    fn put_aside(&mut self, path: &str) {
        let Some(place) = self.aside_of(path) else { return };
        let Some(Content::Sprite(editor)) =
            self.tabs.find_mut(path).map(|it| &mut it.opened.content)
        else {
            return;
        };
        let revision = editor.document.revision();
        let written = editor.file().write().and_then(|bytes| {
            let made = place.parent().map_or(Ok(()), fs::create_dir_all);
            made.and_then(|()| write_file(&place, &bytes)).map_err(|why| why.to_string())
        });
        editor.aside = Aside { revision, due: None, is_there: written.is_ok() };
    }

    /// Opens a file, with what was done to it and never saved.
    pub fn read_file(&self, file: &File) -> Option<Shown> {
        let project = self.project.as_ref()?;
        let mut opened = files::open(project, file);
        if let Content::Sprite(editor) = &mut opened.content {
            let aside = self.aside_of(&file.path);
            let is_older = || {
                let when = fs::metadata(aside.as_ref()?).ok()?.modified().ok()?;
                Some(when < file.changed?)
            };
            let kept = aside.as_ref().and_then(|it| fs::read(it).ok());
            if let Some(kept) = kept.and_then(|it| SpriteFile::read(&it).ok()) {
                let mut found = Editor::of_file(kept);
                found.is_picture = editor.is_picture;
                found.document.set_unsaved();
                found.bar = Some(if is_older() == Some(true) { Bar::Clash } else { Bar::Found });
                found.aside.is_there = true;
                found.aside.revision = found.document.revision();
                **editor = found;
            } else if editor.is_picture {
                editor.bar = made_by(&project.folder, file).map(Bar::MadeBy);
            }
        }
        Some(Shown::new(opened))
    }

    // New ones.

    /// The folder that a new sprite goes to: beside the picture that is seen, where the others
    /// are, or a folder that has the name of one for pictures.
    pub fn sprites_folder(&self) -> String {
        let shown = self.opened().map(|it| &it.file).filter(|it| it.kind == Kind::Picture);
        let first = || {
            let files = self.project.iter().flat_map(|it| &it.files);
            files.into_iter().find(|it| it.kind == Kind::Picture)
        };
        let empty = || {
            let folders = &self.project.as_ref()?.folders;
            let names = ["resources", "assets", "sprites", "images"];
            names.into_iter().find(|name| folders.iter().any(|it| it == name))
        };
        match shown.or_else(first) {
            Some(it) => it.folder().to_owned(),
            None => empty().map_or_else(String::new, str::to_owned),
        }
    }

    /// Why a sprite can't have the name that is typed.
    pub fn why_no_sprite(&self) -> Option<String> {
        let name = self.typed.text.trim();
        let project = self.project.as_ref()?;
        if name.is_empty() {
            return Some("It needs a name.".to_owned());
        }
        if name.starts_with('.') || name.contains(['/', '\\', ':', '*', '?', '"', '<', '>', '|']) {
            return Some("A name can't have a sign such as `/` in it.".to_owned());
        }
        let folder = project.folder.join(self.sprites_folder());
        let is_there = |ending: &str| folder.join(format!("{name}.{ending}")).exists();
        if is_there(ENDING) || is_there("png") {
            return Some(format!("There is a `{name}` already."));
        }
        None
    }

    pub fn make_sprite(&mut self, tx: &mut Tx) {
        self.no_game = self.why_no_sprite();
        let Some(project) = self.project.as_ref().filter(|_| self.no_game.is_none()) else {
            return;
        };
        let (name, inside) = (self.typed.text.trim().to_owned(), self.sprites_folder());
        let [wide, tall] = self.art.new_size;
        let mut sprite = Sprite::new(wide, tall);
        sprite.palette = studio_core::sprite::palette::preset(0);
        let mut file = SpriteFile::new(sprite);
        file.exports = Some(format!("{name}.png"));
        let path = if inside.is_empty() {
            format!("{name}.{ENDING}")
        } else {
            format!("{inside}/{name}.{ENDING}")
        };
        let mut editor = Editor::of_file(file);
        match write(&project.folder, &path, &mut editor) {
            Ok(path) => {
                let file = file_at(&project.folder, &path);
                self.show_over(None, tx);
                self.catch_up();
                self.open_file(&file);
                self.tabs.keep(&path);
            }
            Err(why) => self.no_game = Some(why),
        }
    }

    /// Whether the sprite that is seen writes a PNG beside it, for the game.
    pub fn turn_export(&mut self) {
        let name = self.opened().map(|it| it.file.name().to_owned()).unwrap_or_default();
        let stem = name.rsplit_once('.').map_or(&*name, |(stem, _)| stem);
        let png = format!("{stem}.png");
        self.change_sprite(|editor, _| {
            editor.file.exports = editor.file.exports.is_none().then_some(png);
            editor.document.set_unsaved();
        });
    }
}

/// The sprite beside a picture that writes it.
fn made_by(folder: &Path, file: &File) -> Option<String> {
    let path = format!("{}.{ENDING}", file.path.rsplit_once('.')?.0);
    let sprite = SpriteFile::read(&fs::read(folder.join(&path)).ok()?).ok()?;
    (sprite.exports.as_deref() == Some(file.name())).then_some(path)
}
