//! A song that is worked on, and every step that was done to it.

use std::sync::Arc;

use lumen::synth::Song;

/// How many steps can be undone.
const MOST: usize = 400;

/// A song, with what it was before.
pub struct SongDocument {
    song: Arc<Song>,
    saved: Arc<Song>,
    back: Vec<(String, Arc<Song>)>,
    forth: Vec<(String, Arc<Song>)>,
    /// What is being pulled, which is one step however long it takes.
    held: Option<String>,
    revision: u64,
    is_changed: bool,
}

impl SongDocument {
    pub fn new(song: Song) -> SongDocument {
        let song = Arc::new(song);
        SongDocument {
            saved: Arc::clone(&song),
            song,
            back: Vec::new(),
            forth: Vec::new(),
            held: None,
            revision: 0,
            is_changed: false,
        }
    }

    pub fn song(&self) -> &Song {
        &self.song
    }

    /// The same, for what plays it.
    pub fn shared(&self) -> Arc<Song> {
        Arc::clone(&self.song)
    }

    pub fn revision(&self) -> u64 {
        self.revision
    }

    pub fn is_changed(&self) -> bool {
        self.is_changed
    }

    pub fn is_busy(&self) -> bool {
        self.held.is_some()
    }

    /// Does something to it, as one step. Says whether anything is another way now.
    pub fn edit(&mut self, name: &str, change: impl FnOnce(&mut Song)) -> bool {
        self.settle();
        self.change(name, change, false)
    }

    /// The same for something that is pulled: everything until it is let go is one step.
    pub fn pull(&mut self, name: &str, change: impl FnOnce(&mut Song)) -> bool {
        let is_same = self.held.as_deref() == Some(name);
        let is_changed = self.change(name, change, is_same);
        if is_changed && !is_same {
            self.held = Some(name.to_owned());
        }
        is_changed
    }

    /// What was pulled was let go.
    pub fn settle(&mut self) {
        self.held = None;
    }

    fn change(&mut self, name: &str, change: impl FnOnce(&mut Song), is_same: bool) -> bool {
        let mut song = Song::clone(&self.song);
        change(&mut song);
        if song == *self.song {
            return false;
        }
        let before = std::mem::replace(&mut self.song, Arc::new(song));
        if !is_same {
            self.back.push((name.to_owned(), before));
            if self.back.len() > MOST {
                self.back.remove(0);
            }
        }
        self.forth.clear();
        self.touch();
        true
    }

    fn touch(&mut self) {
        self.revision += 1;
        self.is_changed = self.song != self.saved;
    }

    pub fn can_undo(&self) -> Option<&str> {
        self.back.last().map(|it| &*it.0)
    }

    pub fn can_redo(&self) -> Option<&str> {
        self.forth.last().map(|it| &*it.0)
    }

    /// Goes a step back, or forth again.
    pub fn go(&mut self, is_back: bool) {
        self.settle();
        let (from, to) = if is_back {
            (&mut self.back, &mut self.forth)
        } else {
            (&mut self.forth, &mut self.back)
        };
        let Some((name, song)) = from.pop() else { return };
        to.push((name, std::mem::replace(&mut self.song, song)));
        self.touch();
    }

    /// What it is now is what its file has.
    pub fn set_saved(&mut self) {
        self.saved = Arc::clone(&self.song);
        self.is_changed = false;
    }

    /// It is another one, and its file doesn't have it.
    pub fn take(&mut self, song: Song) {
        self.edit("What wasn't saved", |it| *it = song);
        self.is_changed = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pull_is_one_step() {
        let mut document = SongDocument::new(Song::default());
        for tempo in [90.0, 95.0, 99.0] {
            assert!(document.pull("Tempo", |song| song.tempo = tempo));
        }
        document.settle();
        assert!(document.edit("Volume", |song| song.volume = -3.0));
        assert!(!document.edit("Volume", |song| song.volume = -3.0), "nothing was changed");
        document.go(true);
        assert_eq!((document.song().tempo, document.song().volume), (99.0, 0.0));
        document.go(true);
        assert_eq!(document.song().tempo, Song::default().tempo);
        assert!(!document.is_changed() && document.can_undo().is_none());
        document.go(false);
        assert_eq!((document.song().tempo, document.can_redo()), (99.0, Some("Volume")));
        assert!(document.is_changed());
        document.set_saved();
        assert!(!document.is_changed());
    }
}
