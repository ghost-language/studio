//! Everything that can be done to the text that is open. It is a part of the list of commands,
//! and the keys, the menus and the tooltips are made from it as well.

use rune::{Chord, Icon, Key, KeyEvent, TextEdit, Tx};
use studio_core::code::{Ask, LineAct};

use crate::icons;
use crate::studio::{Over, Studio};

/// Something that can be done to a text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextAct {
    Undo,
    Redo,
    Find,
    Replace,
    Next,
    Last,
    GoToLine,
    Line(LineAct),
    CaretAbove,
    CaretBelow,
    NextSame,
    AllSame,
    Grow,
    Shrink,
    ToBracket,
    Fold,
    Unfold,
    FoldAll,
    UnfoldAll,
    Format,
    Wrap,
    NextProblem,
    LastProblem,
    Suggest,
    ShowCall,
    Explain,
    ToMade,
    ToName,
    Read,
    Back,
    Forth,
}

use TextAct::*;

/// What it is called, its icon, and its keys: on a Mac, and elsewhere if they are others.
type Row = (TextAct, &'static str, &'static Icon, &'static str, &'static str);

/// Every one, in the order they are listed.
pub const ALL: &[Row] = &[
    (Undo, "Undo", &icons::UNDO, "mod+z", ""),
    (Redo, "Redo", &icons::REDO, "mod+shift+z", ""),
    (Find, "Find in the file", &icons::SEARCH, "mod+f", ""),
    (Replace, "Find and replace", &icons::REPLACE, "mod+alt+f", "mod+h"),
    (Next, "Next one that was found", &icons::DOWN, "mod+g", "f3"),
    (Last, "Previous one that was found", &icons::UP, "mod+shift+g", "shift+f3"),
    (GoToLine, "Go to a line…", &icons::ENTER, "ctrl+g", ""),
    (Line(LineAct::Up), "Move the line up", &icons::UP, "alt+up", ""),
    (Line(LineAct::Down), "Move the line down", &icons::DOWN, "alt+down", ""),
    (Line(LineAct::CopyUp), "Copy the line up", &icons::COPY, "alt+shift+up", ""),
    (Line(LineAct::CopyDown), "Copy the line down", &icons::COPY, "alt+shift+down", ""),
    (Line(LineAct::Delete), "Delete the line", &icons::DELETE, "mod+shift+k", ""),
    (Line(LineAct::Comment), "Comment, or no comment", &icons::COMMENT, "mod+/", ""),
    (Line(LineAct::Below), "New line below", &icons::PLUS, "mod+enter", ""),
    (Line(LineAct::Above), "New line above", &icons::PLUS, "mod+shift+enter", ""),
    (Line(LineAct::Join), "Join with the next line", &icons::MERGE, "ctrl+j", "-"),
    (CaretAbove, "Caret above", &icons::CARET, "mod+alt+up", ""),
    (CaretBelow, "Caret below", &icons::CARET, "mod+alt+down", ""),
    (NextSame, "Select the next one alike", &icons::SELECT_ONE, "mod+d", ""),
    (AllSame, "Select all that are alike", &icons::SELECT, "mod+shift+l", ""),
    (Grow, "Select more", &icons::SELECT, "ctrl+shift+mod+right", "alt+shift+right"),
    (Shrink, "Select less", &icons::SELECT, "ctrl+shift+mod+left", "alt+shift+left"),
    (ToBracket, "Go to the other bracket", &icons::BRACKETS, "mod+shift+\\", ""),
    (Fold, "Fold", &icons::CHEVRON_RIGHT, "mod+alt+[", "ctrl+shift+["),
    (Unfold, "Unfold", &icons::CHEVRON_DOWN, "mod+alt+]", "ctrl+shift+]"),
    (FoldAll, "Fold everything", &icons::CHEVRON_RIGHT, "-", ""),
    (UnfoldAll, "Unfold everything", &icons::CHEVRON_DOWN, "-", ""),
    (Format, "Format the file", &icons::WAND, "alt+shift+f", ""),
    (Wrap, "Wrap long lines", &icons::WRAP, "alt+z", ""),
    (NextProblem, "Next problem", &icons::PROBLEM, "f8", ""),
    (LastProblem, "Previous problem", &icons::PROBLEM, "shift+f8", ""),
    (Suggest, "Suggest what could be written", &icons::HELP, "ctrl+space", ""),
    (ShowCall, "Show what a call takes", &icons::FUNCTION, "mod+shift+space", ""),
    (Explain, "Explain what is at the caret", &icons::HELP, "mod+shift+i", ""),
    (ToMade, "Go to where it is made", &icons::TEXT_SEARCH, "f12", ""),
    (ToName, "Go to something in the file…", &icons::LIST_TREE, "mod+shift+o", ""),
    (Read, "Read about this in the documentation", &icons::PAGE, "f1", ""),
    (Back, "Go back", &icons::COME_BACK, "ctrl+-", "alt+left"),
    (Forth, "Go forth again", &icons::GO_ON, "ctrl+shift+-", "alt+right"),
];

impl TextAct {
    fn row(self) -> &'static Row {
        ALL.iter().find(|it| it.0 == self).unwrap_or(&ALL[0])
    }

    pub fn title(self) -> &'static str {
        self.row().1
    }

    pub fn icon(self) -> &'static Icon {
        self.row().2
    }

    fn chord(self) -> Option<Chord> {
        let (.., mac, other) = *self.row();
        let is_mac = cfg!(target_os = "macos") || other.is_empty();
        let keys = Some(if is_mac { mac } else { other }).filter(|it| *it != "-")?;
        Chord::parse(keys).ok()
    }

    /// Whether a key is the one that does it.
    pub fn is_on(self, event: &KeyEvent, tx: &Tx) -> bool {
        self.chord().is_some_and(|it| it.matches_tx(event, tx))
    }

    pub fn keys(self) -> Option<String> {
        let label = self.chord()?.label();
        // Elsewhere the keys of every other command stand beside each other too.
        Some(if cfg!(target_os = "macos") { label } else { label.replace('+', " ") })
    }

    /// Whether it does anything now.
    pub fn can(self, studio: &Studio) -> bool {
        let Some(editor) = studio.text() else { return false };
        match self {
            Undo | Redo => editor.edit.has_history(),
            Next | Last => !studio.finding.search.words.is_empty(),
            Line(LineAct::Comment) => editor.can_comment(),
            Fold | FoldAll => !editor.known().folds.is_empty(),
            Unfold | UnfoldAll => editor.has_folded(),
            Format | Suggest | ShowCall | Explain | ToMade | ToName | Read => editor.is_ghost(),
            Back | Forth => studio.can_go(self == Back),
            NextProblem | LastProblem => !editor.known().problems.is_empty(),
            _ => true,
        }
    }

    /// Does it, if it can be done now.
    pub fn run(self, studio: &mut Studio, tx: &mut Tx) {
        if !self.can(studio) {
            return;
        }
        match self {
            Find | Replace => return studio.begin_finding(self == Replace, tx),
            Next | Last => return studio.step_found(self == Next, tx),
            GoToLine => return studio.ask_for_line(tx),
            Suggest => return studio.suggest(Ask::Names),
            ShowCall => return studio.suggest(Ask::Call),
            Explain => return studio.suggest(Ask::Name),
            ToMade => {
                let at = studio.text().map_or(0, |it| it.caret()[1]);
                return studio.go_to_made(at);
            }
            ToName => {
                studio.show_over(Some(Over::Palette), tx);
                studio.typed = TextEdit::new("@");
                return;
            }
            Read => return studio.read_about_caret(tx),
            Back | Forth => return studio.go_back(self == Back, tx),
            Wrap => {
                studio.settings.code.wraps = !studio.settings.code.wraps;
                studio.keep_settings();
                return;
            }
            _ => {}
        }
        let Some(before) = studio.text().map(|it| it.edit.content_revision()) else { return };
        if self == Format {
            studio.format();
        }
        let Some(editor) = studio.text_mut() else { return };
        match self {
            Undo => editor.edit.undo(),
            Redo => editor.edit.redo(),
            Line(act) => editor.act(act),
            CaretAbove => _ = editor.edit.add_caret_above(None),
            CaretBelow => _ = editor.edit.add_caret_below(None),
            NextSame => {
                // The new one is seen, wherever it is.
                let before = editor.carets();
                if editor.edit.add_next_occurrence()
                    && let Some(new) = editor.carets().iter().find(|it| !before.contains(it))
                {
                    editor.show(new[1]);
                }
            }
            AllSame => editor.select_all_like(),
            Grow => editor.grow(true),
            Shrink => editor.grow(false),
            ToBracket => editor.go_to_bracket(),
            Fold => editor.fold_here(true),
            Unfold => editor.fold_here(false),
            FoldAll => editor.fold_all(true),
            UnfoldAll => editor.fold_all(false),
            NextProblem => editor.step_problem(true),
            LastProblem => editor.step_problem(false),
            _ => {}
        }
        if matches!(self, Undo | Redo) {
            let at = editor.edit.focus;
            editor.show(at);
        }
        if editor.edit.content_revision() != before {
            studio.has_typed();
        }
        studio.follow_spot(tx);
    }
}

/// What a key does to the text that is open, before it is typed.
pub fn on_key(studio: &mut Studio, event: &KeyEvent, tx: &mut Tx) -> bool {
    if event.key == Key::Escape {
        return escape(studio, tx);
    }
    let is_it = |it: &&Row| it.0.is_on(event, tx);
    let Some((act, ..)) = ALL.iter().find(is_it) else { return false };
    // One that has nothing to do is still not typed, except where the system has its own.
    if matches!(act, Undo | Redo) && !act.can(studio) {
        return false;
    }
    act.run(studio, tx);
    true
}

/// Goes back by one: an open report closes, then the bar that finds, and then there is one caret.
fn escape(studio: &mut Studio, tx: &mut Tx) -> bool {
    if studio.finding.line.take().is_some() || std::mem::take(&mut studio.finding.is_open) {
        tx.focus(crate::view::code::CODE_FIELD, false);
        return true;
    }
    let Some(editor) = studio.text_mut() else { return false };
    if editor.open.take().is_some() {
        return true;
    }
    let [from, to] = editor.caret();
    if editor.carets().len() > 1 {
        editor.set_carets(&[[from, to]]);
        return true;
    }
    if from != to {
        editor.set_carets(&[[to, to]]);
        return true;
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_key_can_be_read_and_does_one_thing() {
        for column in [0, 1] {
            let mut seen = Vec::new();
            for (act, _, _, mac, other) in ALL {
                let keys = if column == 0 || other.is_empty() { mac } else { other };
                if *keys == "-" {
                    continue;
                }
                let chord = Chord::parse(keys).unwrap_or_else(|why| panic!("{act:?}: {why}"));
                let written = chord.to_string();
                assert!(!seen.contains(&written), "{act:?} has the keys of another: {written}");
                seen.push(written);
            }
        }
    }
}
