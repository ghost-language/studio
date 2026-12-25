//! The files that are open, each as it was left.
//!
//! A file that is only looked at makes way for the next one. One that is kept has a tab of its
//! own until it is closed.

use std::cell::Cell;
use std::path::Path;
use std::rc::Rc;

use editor_core::{File, Move};

use rune::{ScrollPos, Tx};

use crate::camera::Camera;
use crate::files::{Content, Opened};
use crate::saving::{Bar, Work};

/// How many closed files can be opened again.
const MOST_CLOSED: usize = 20;

/// A file that is open.
pub struct Shown {
    pub opened: Opened,
    /// Where a picture is looked at from.
    pub camera: Option<Camera>,
    /// Whether Markdown is shown as it was written.
    pub is_source: bool,
    /// The line of a text that something led to, from 0.
    pub line: Option<usize>,
    /// Whether it stays when another file is opened.
    pub is_kept: bool,
    /// How far a text is scrolled: Markdown as a page, and anything as it was written.
    scrolled: Rc<[Cell<[f32; 2]>; 2]>,
}

impl Shown {
    pub fn new(opened: Opened) -> Shown {
        let camera = match opened.content {
            Content::Picture { width, height, .. } => Some(Camera::new(width, height)),
            Content::Sprite(ref editor) => {
                let area = editor.sprite().area();
                Some(Camera::new(area.w as u32, area.h as u32))
            }
            Content::Map(ref editor) => Some(editor.camera()),
            Content::Tiles(ref editor) => Some(editor.camera()),
            _ => None,
        };
        Shown {
            opened,
            camera,
            is_source: false,
            line: None,
            is_kept: false,
            scrolled: Rc::default(),
        }
    }

    /// Takes the place of the same file as it was before it changed. A picture that is as large
    /// as it was is still seen from the same place, which is what somebody wants who draws it
    /// in another app.
    fn follow(&mut self, old: Shown) {
        self.is_kept = old.is_kept;
        self.is_source = old.is_source;
        self.scrolled = old.scrolled;
        // What was done to a text before can still be undone, and the carets stay.
        if let (Content::Text(new), Content::Text(_)) =
            (&mut self.opened.content, &old.opened.content)
            && let Content::Text(mut it) = old.opened.content
        {
            it.take(&new.whole());
            it.is_tiled = new.is_tiled;
            **new = *it;
        }
        if let Some(camera) = &self.camera {
            let same = old.camera.filter(|it| it.is_like(camera));
            self.camera = same.or(self.camera.take());
        }
    }

    /// The key of what is scrolled.
    pub fn key(&self) -> String {
        format!("{} {}", if self.is_page() { "page" } else { "text" }, self.path())
    }

    /// Whether it is shown as a page.
    pub fn is_page(&self) -> bool {
        !self.is_source && self.has_page()
    }

    /// Whether it can be shown as a page.
    pub fn has_page(&self) -> bool {
        matches!(&self.opened.content, Content::Text(editor) if editor.has_page())
    }

    pub fn scrolled(&self) -> [f32; 2] {
        self.scrolled[usize::from(self.is_page())].get()
    }

    /// Lets it begin at its start.
    pub fn forget_scroll(&self) {
        self.scrolled.iter().for_each(|it| it.set([0.0; 2]));
    }

    /// Has it begin so far down.
    pub fn scroll_to(&self, down: f32) {
        self.scrolled.iter().for_each(|it| it.set([0.0, down]));
    }

    /// Whether it is a page of the documentation. One that is only looked at makes way for the
    /// next page, and never for a file, as somebody reads it beside what they write.
    pub fn is_doc(&self) -> bool {
        matches!(self.opened.content, Content::Doc(_))
    }

    /// Whether it is the page of a new tab.
    pub fn is_new(&self) -> bool {
        matches!(self.opened.content, Content::New)
    }

    /// Goes where it was left, once it is there.
    pub fn goes_back(&self) -> impl Fn(&mut Tx) + 'static {
        let (key, [x, y]) = (self.key(), self.scrolled());
        move |tx| {
            if [x, y] != [0.0; 2] {
                tx.scroll_to_instant(key.clone(), x, y);
            }
        }
    }

    /// Takes how far it is scrolled now.
    pub fn hears_scroll(&self) -> impl Fn(ScrollPos) + 'static {
        let (all, at) = (Rc::clone(&self.scrolled), usize::from(self.is_page()));
        move |place| all[at].set(place.offset)
    }

    pub fn path(&self) -> &str {
        &self.opened.file.path
    }

    /// Whether it has changes that aren't saved.
    pub fn is_changed(&self) -> bool {
        self.opened.content.work().is_some_and(Work::is_changed)
    }

    /// Its file has another path now, and is as it was otherwise.
    pub fn goes_to(&mut self, folder: &Path, file: File) {
        let place = folder.join(&file.path);
        let beside = || place.parent().unwrap_or(&place).to_owned();
        match &mut self.opened.content {
            Content::Text(it) => it.path = file.path.clone(),
            Content::Map(it) => it.folder = beside(),
            Content::Tiles(it) => it.folder = beside(),
            Content::Sprite(it) => it.goes_to(&place),
            _ => {}
        }
        if let Some(work) = self.opened.content.work_mut() {
            work.upkeep_mut().aside = Default::default();
        }
        self.opened.file = file;
    }

    /// Shows the same file as it is now, from where it was seen.
    pub fn take(&mut self, opened: Opened) {
        let old = std::mem::replace(self, Shown::new(opened));
        self.follow(old);
    }
}

/// All of them, in the order of their tabs.
#[derive(Default)]
pub struct Tabs {
    all: Vec<Shown>,
    /// The one that is seen. It is one of them, unless there are none.
    at: usize,
    /// The paths of those that were closed, the last one last.
    closed: Vec<(String, usize)>,
}

impl Tabs {
    /// The file that is seen.
    pub fn shown(&self) -> Option<&Shown> {
        self.all.get(self.at)
    }

    pub fn shown_mut(&mut self) -> Option<&mut Shown> {
        self.all.get_mut(self.at)
    }

    pub fn all(&self) -> &[Shown] {
        &self.all
    }

    pub fn at(&self) -> usize {
        self.at
    }

    fn place(&self, path: &str) -> Option<usize> {
        self.all.iter().position(|it| it.path() == path)
    }

    /// A file, if it is open.
    pub fn find_mut(&mut self, path: &str) -> Option<&mut Shown> {
        self.all.iter_mut().find(|it| it.path() == path)
    }

    /// Goes to a file if it is open.
    pub fn go_to(&mut self, path: &str) -> bool {
        let place = self.place(path);
        self.at = place.unwrap_or(self.at);
        place.is_some()
    }

    /// Opens a file in place of the one that is only looked at, or after the one that is seen.
    pub fn open(&mut self, shown: Shown) {
        // What is opened from a new tab is opened in it.
        if self.shown().is_some_and(Shown::is_new) {
            self.all[self.at] = Shown { is_kept: true, ..shown };
            return;
        }
        if let Some(at) = self
            .all
            .iter()
            .position(|it| !it.is_kept && !shown.is_new() && it.is_doc() == shown.is_doc())
        {
            self.all[at] = shown;
            self.at = at;
        } else {
            self.at = if self.all.is_empty() { 0 } else { self.at + 1 };
            self.all.insert(self.at, shown);
        }
    }

    /// Keeps a file open.
    pub fn keep(&mut self, path: &str) {
        if let Some(at) = self.place(path) {
            self.all[at].is_kept = true;
        }
    }

    /// Closes a file. The one after it is seen then, or the one before if it was the last.
    pub fn close(&mut self, path: &str) {
        let Some(at) = self.place(path) else { return };
        let gone = self.all.remove(at);
        self.closed.retain(|(it, _)| it != gone.path());
        if !gone.is_new() {
            self.closed.push((gone.opened.file.path, at));
        }
        if self.closed.len() > MOST_CLOSED {
            self.closed.remove(0);
        }
        if at < self.at || self.at == self.all.len() {
            self.at = self.at.saturating_sub(1);
        }
    }

    /// Opens one again where it was. It stays, and nothing makes way for it.
    pub fn open_again(&mut self, mut shown: Shown, at: usize) {
        shown.is_kept = true;
        self.at = at.min(self.all.len());
        self.all.insert(self.at, shown);
    }

    /// Goes on knowing those that were closed when something has moved.
    pub fn closed_moved(&mut self, it: &Move) {
        for (path, _) in &mut self.closed {
            *path = it.of(path).unwrap_or(std::mem::take(path));
        }
    }

    /// The path of the file that was closed last, and where it was. It is forgotten.
    pub fn take_closed(&mut self) -> Option<(String, usize)> {
        self.closed.pop()
    }

    pub fn has_closed(&self) -> bool {
        !self.closed.is_empty()
    }

    /// Goes to the next one, or the one before. After the last comes the first.
    pub fn step(&mut self, is_forward: bool) {
        let count = self.all.len().max(1);
        self.at = (self.at + if is_forward { 1 } else { count - 1 }) % count;
    }

    /// Puts the one that is seen at another place among them.
    pub fn move_to(&mut self, to: usize) {
        if self.all.is_empty() {
            return;
        }
        let to = to.min(self.all.len() - 1);
        let it = self.all.remove(self.at);
        self.all.insert(to, it);
        self.at = to;
    }

    /// Goes through all of them after the folder was read. `now` answers the file as it is, or
    /// nothing if it is gone, and `read` reads one that has changed.
    pub fn read_again(
        &mut self,
        is_all: bool,
        now: impl Fn(&str) -> Option<File>,
        read: impl Fn(&File) -> Opened,
    ) {
        let seen = self.shown().map(|it| it.path().to_owned());
        let before = self.at;
        let mut left = 0;
        for (at, mut old) in std::mem::take(&mut self.all).into_iter().enumerate() {
            let now = now(old.path());
            // Nobody loses what they have done, whatever has become of the file.
            let is_changed = old.is_changed();
            if let Some(work) = old.opened.content.work_mut()
                && (is_changed || now.as_ref() == Some(&old.opened.file))
            {
                match now {
                    Some(file) if file != old.opened.file => {
                        work.upkeep_mut().bar = Some(Bar::Clash);
                        old.opened.file = file;
                    }
                    Some(_) => {}
                    None => work.upkeep_mut().bar = Some(Bar::Gone),
                }
                old.opened.content.look_again();
                self.all.push(old);
                continue;
            }
            let Some(file) = now else {
                left += usize::from(at < before);
                continue;
            };
            // Nobody has touched it, so it stays as it is, a sound that plays too.
            if !is_all && file == old.opened.file {
                self.all.push(old);
                continue;
            }
            let mut shown = Shown::new(read(&file));
            shown.follow(old);
            self.all.push(shown);
        }
        self.at = (before - left).min(self.all.len().saturating_sub(1));
        if let Some(path) = seen {
            self.go_to(&path);
        }
    }
}

#[cfg(test)]
mod tests {
    use editor_core::Kind;

    use super::*;

    fn shown(path: &str) -> Shown {
        let file = File { path: path.to_owned(), kind: Kind::Other, size: 0, changed: None };
        Shown::new(Opened { file, content: Content::Nothing(String::new()) })
    }

    fn kept(paths: &[&str]) -> Tabs {
        let mut tabs = Tabs::default();
        for path in paths {
            tabs.open(shown(path));
            tabs.keep(path);
        }
        tabs
    }

    /// The paths, with the one that is seen in brackets.
    fn names(tabs: &Tabs) -> String {
        let name = |(at, it): (usize, &Shown)| {
            if at == tabs.at { format!("[{}]", it.path()) } else { it.path().to_owned() }
        };
        tabs.all.iter().enumerate().map(name).collect::<Vec<_>>().join(" ")
    }

    #[test]
    fn one_that_is_only_looked_at_makes_way() {
        let mut tabs = kept(&["a", "b"]);
        assert!(tabs.go_to("a"));
        tabs.open(shown("c"));
        assert_eq!(names(&tabs), "a [c] b");
        tabs.go_to("b");
        tabs.open(shown("d"));
        assert_eq!(names(&tabs), "a [d] b");
        tabs.keep("d");
        tabs.open(shown("e"));
        assert_eq!(names(&tabs), "a d [e] b");
    }

    #[test]
    fn closing_one_shows_the_one_beside_it() {
        let mut tabs = kept(&["a", "b", "c", "d"]);
        tabs.go_to("b");
        tabs.close("b");
        assert_eq!(names(&tabs), "a [c] d");
        tabs.close("a");
        assert_eq!(names(&tabs), "[c] d");
        tabs.step(false);
        assert_eq!(names(&tabs), "c [d]");
        tabs.close("d");
        tabs.close("c");
        assert!(tabs.shown().is_none());
        tabs.step(true);
        tabs.close("c");
        while let Some((path, at)) = tabs.take_closed() {
            tabs.open_again(shown(&path), at);
        }
        assert_eq!(names(&tabs), "a [b] c d");
    }

    #[test]
    fn one_can_be_put_elsewhere() {
        let mut tabs = kept(&["a", "b", "c"]);
        tabs.go_to("a");
        tabs.move_to(1);
        assert_eq!(names(&tabs), "b [a] c");
        tabs.move_to(9);
        assert_eq!(names(&tabs), "b c [a]");
        tabs.step(true);
        assert_eq!(names(&tabs), "[b] c a");
    }

    #[test]
    fn those_that_are_gone_are_closed_when_the_folder_is_read() {
        let mut tabs = kept(&["a", "b", "c", "d"]);
        let read = |file: &File| shown(&file.path).opened;
        let without = |gone: &'static [&str]| {
            move |path: &str| (!gone.contains(&path)).then(|| shown(path).opened.file)
        };
        tabs.go_to("c");
        tabs.read_again(false, without(&["a"]), read);
        assert_eq!(names(&tabs), "b [c] d");
        tabs.read_again(true, without(&["c"]), read);
        assert_eq!(names(&tabs), "b [d]");
        assert!(tabs.all.iter().all(|it| it.is_kept));
        tabs.read_again(false, without(&["b", "d"]), read);
        assert!(tabs.shown().is_none());
    }
}
