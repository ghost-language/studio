//! Giving something in the code another name in every file that uses it, and finding those uses.
//! Ghost is asked about each of them, in a thread of its own.

use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::thread;

use ghost_lang::Checker;
use rune::{TextEdit, Tx};
use studio_core::Kind;
use studio_core::code::{self, Programs, Uses};

use crate::app::App;
use crate::searching::Written;

/// The key of the field for the new name.
pub const NAME: &str = "new-name";

#[derive(Default)]
pub struct Renaming {
    /// The name that gets another one, while that is typed.
    pub card: Option<Card>,
    pub typed: TextEdit,
    /// What was renamed last, which can be taken back in one go.
    done: Option<Vec<Written>>,
    running: Option<Receiver<Answer>>,
    /// Whether the uses are to be listed, and not renamed.
    is_listing: bool,
}

/// What asks for the new name.
pub struct Card {
    path: String,
    /// The caret when it was opened.
    at: usize,
    /// Where the name begins.
    pub from: usize,
    /// What is known of it, once that is, or why there is nothing.
    pub found: Option<Result<Uses, String>>,
    /// Whether what only might be the same is renamed as well.
    pub with_maybe: bool,
    /// Why it can't be called what was typed.
    pub why: Option<String>,
    /// Whether it is to be renamed as soon as its uses are known.
    is_sent: bool,
}

/// What the thread has found out.
enum Answer {
    Uses(Programs, Result<Uses, String>),
    Renamed(Programs, Result<Programs, String>),
}

fn checker() -> Checker {
    let mut checker = Checker::for_editing();
    lumen::modules::describe(&mut checker);
    checker
}

impl App {
    /// The card, as long as the caret is where it was.
    pub fn renaming_card(&self) -> Option<&Card> {
        let (editor, card) = (self.text()?, self.renaming.card.as_ref()?);
        (card.path == editor.path && card.at == editor.caret()[1]).then_some(card)
    }

    /// Asks for another name for what is at the caret.
    pub fn begin_renaming(&mut self, tx: &mut Tx) {
        self.begin_renaming_here();
        tx.focus_when_shown(NAME, false);
    }

    /// The same without the keys, for a picture of the window.
    pub fn begin_renaming_here(&mut self) {
        let Some((path, text, at)) =
            self.text().map(|it| (it.path.clone(), it.text().to_owned(), it.caret()[1]))
        else {
            return;
        };
        let from = code::word_before(&text, at);
        let is_word = |it: char| it.is_alphanumeric() || it == '_';
        let to = at + text[at..].find(|it| !is_word(it)).unwrap_or(text.len() - at);
        if from == to {
            return;
        }
        let mut typed = TextEdit::new(&text[from..to]);
        typed.set_selection(0, to - from);
        self.renaming.typed = typed;
        self.renaming.card = Some(Card {
            path: path.clone(),
            at,
            from,
            found: None,
            with_maybe: false,
            why: None,
            is_sent: false,
        });
        self.end_suggesting();
        self.ask_for_uses(path, at, false);
    }

    /// Lists every use of what is at the caret.
    pub fn find_uses(&mut self) {
        let Some((path, at)) = self.text().map(|it| (it.path.clone(), it.caret()[1])) else {
            return;
        };
        self.renaming.card = None;
        self.ask_for_uses(path, at, true);
    }

    fn ask_for_uses(&mut self, path: String, at: usize, is_listing: bool) {
        self.renaming.is_listing = is_listing;
        self.in_a_thread(move |programs| {
            let uses = code::uses(&mut checker(), &programs, &path, at);
            Answer::Uses(programs, uses)
        });
    }

    /// Does something with all programs of the game, and tells when it is done.
    fn in_a_thread(&mut self, work: impl FnOnce(Programs) -> Answer + Send + 'static) {
        let Some(project) = &self.project else { return };
        let folder = project.folder.clone();
        let code = project.files.iter().filter(|it| it.kind == Kind::Code);
        let paths: Vec<String> = code.map(|it| it.path.clone()).collect();
        let (mut programs, waker) = (self.programs(), self.waker());
        let (tell, running) = channel();
        self.renaming.running = Some(running);
        thread::spawn(move || {
            for path in paths {
                if !programs.contains_key(&path)
                    && let Some(text) = code::text_in(&folder.join(&path))
                {
                    programs.insert(path, text);
                }
            }
            // Nobody waits for it when the window is closed.
            _ = tell.send(work(programs));
            if let Some(waker) = waker {
                waker();
            }
        });
    }

    /// Whether something is being found out.
    pub fn is_renaming(&self) -> bool {
        self.renaming.running.is_some()
    }

    /// Goes on with it. Answers whether there is something else to be seen.
    pub fn follow_renaming(&mut self, tx: &mut Tx) -> bool {
        let Some(running) = &self.renaming.running else { return false };
        let answer = match running.try_recv() {
            Err(TryRecvError::Empty) => return false,
            Err(TryRecvError::Disconnected) => None,
            Ok(answer) => Some(answer),
        };
        self.renaming.running = None;
        match answer {
            None => self.renaming.card = None,
            Some(Answer::Uses(programs, found)) if self.renaming.is_listing => match found {
                Ok(uses) => self.show_uses(&uses.name, uses.looked(&programs)),
                Err(why) => self.problem = Some(why),
            },
            Some(Answer::Uses(_, found)) => {
                if let Some(card) = &mut self.renaming.card {
                    card.found = Some(found);
                    if card.is_sent {
                        self.rename_now(tx);
                    }
                }
            }
            Some(Answer::Renamed(before, Ok(after))) => {
                self.renaming.card = None;
                self.write_renamed(&before, after);
                self.write_here(tx);
            }
            Some(Answer::Renamed(_, Err(why))) => {
                if let Some(card) = &mut self.renaming.card {
                    (card.why, card.is_sent) = (Some(why), false);
                }
            }
        }
        true
    }

    /// Looks at what is typed as a name.
    pub fn new_name_typed(&mut self) {
        if let Some(card) = &mut self.renaming.card {
            let typed = &self.renaming.typed.text;
            card.why = code::why_no_name(typed).filter(|_| !typed.is_empty());
        }
    }

    /// Puts what was typed in every place, as soon as they are known.
    pub fn rename_now(&mut self, tx: &mut Tx) {
        let Some(card) = &mut self.renaming.card else { return };
        let name = self.renaming.typed.text.trim().to_owned();
        let is_same =
            card.found.as_ref().is_some_and(|it| it.as_ref().is_ok_and(|it| it.name == name));
        if name.is_empty() || is_same {
            return self.end_renaming(tx);
        }
        card.why = code::why_no_name(&name);
        if card.why.is_some() {
            return;
        }
        let uses = match &card.found {
            None => return card.is_sent = true,
            Some(Err(_)) => return,
            Some(Ok(uses)) => uses.clone(),
        };
        if uses.why_not.is_some() || self.renaming.running.is_some() {
            return;
        }
        let with_maybe = card.with_maybe;
        self.in_a_thread(move |programs| {
            let made = code::renamed(
                &mut checker(),
                &programs,
                &uses,
                &name,
                with_maybe,
                lumen::modules::describe,
            );
            Answer::Renamed(programs, made)
        });
    }

    pub fn end_renaming(&mut self, tx: &mut Tx) {
        self.renaming.card = None;
        self.renaming.running = None;
        self.write_here(tx);
    }

    fn write_renamed(&mut self, before: &Programs, after: Programs) {
        // Every one is looked at before the first is written.
        let changed = after.keys().find(|it| self.text_of(it).as_ref() != before.get(*it)).cloned();
        if let Some(path) = changed {
            let why = format!("`{path}` was changed meanwhile, so nothing was renamed");
            return self.problem = Some(why);
        }
        let with_before = |(path, after): (String, String)| {
            let before = before[&path].clone();
            Written { path, before, after }
        };
        let done: Vec<Written> = after.into_iter().map(with_before).collect();
        self.write_every(&done, false);
        self.renaming.done = Some(done);
    }

    /// Has files say what they do after it, or what they did before.
    fn write_every(&mut self, all: &[Written], is_back: bool) {
        let mut why = None;
        for Written { path, before, after } in all {
            why = why.or(self.write_text(path, if is_back { before } else { after }).err());
        }
        self.after_writing(why);
    }

    /// Takes the last renaming back in every file, or does it again, if nothing has happened
    /// to any of them since. Answers whether it did.
    pub fn step_renamed(&mut self, is_back: bool) -> bool {
        let Some(path) = self.text().map(|it| it.path.clone()) else { return false };
        let Some(done) = self.renaming.done.take() else { return false };
        let is_there = done.iter().any(|it| it.path == path)
            && done.iter().all(|it| {
                let now = if is_back { &it.after } else { &it.before };
                self.text_of(&it.path).as_ref() == Some(now)
            });
        if is_there {
            self.write_every(&done, is_back);
        }
        self.renaming.done = Some(done);
        is_there
    }

    /// Waits for what is being found out, for a picture of the window.
    pub fn rename_here(&mut self) {
        let Some(answer) = self.renaming.running.take().and_then(|it| it.recv().ok()) else {
            return;
        };
        match answer {
            Answer::Uses(programs, Ok(uses)) if self.renaming.is_listing => {
                self.show_uses(&uses.name, uses.looked(&programs));
            }
            Answer::Uses(_, found) => {
                if let Some(card) = &mut self.renaming.card {
                    card.found = Some(found);
                }
            }
            Answer::Renamed(..) => {}
        }
    }
}
