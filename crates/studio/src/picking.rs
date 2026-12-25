//! Changing a colour that is written in the code. What is picked is written at once, and all of
//! it is undone together.

use rune::{TextEdit, Tx};
use rune_kit::Hsv;
use studio_core::code::{Change, Colored};
use studio_core::sprite::{Rgba, color, hex};

use crate::app::App;

/// The key of the field with the figures of the colour.
pub const FIGURES: &str = "picked-figures";

pub struct Picking {
    path: String,
    /// How it was written before.
    from: Colored,
    /// What is written there now.
    now: String,
    /// Where the caret is. The picker is closed once it goes somewhere else.
    caret: [usize; 2],
    /// What is picked, as the hue of gray would be lost otherwise.
    pub picked: Hsv,
    pub typed: TextEdit,
    has_written: bool,
}

impl App {
    /// The picker that is open, and the colour that is written there now.
    pub fn picking_now(&self) -> Option<(&Picking, Colored)> {
        let (editor, it) = (self.text()?, self.picking.as_ref()?);
        let at = it.from.range.start;
        let is_there = editor.path == it.path
            && editor.caret() == it.caret
            && editor.text().get(at..).is_some_and(|text| text.starts_with(&it.now));
        let known = editor.known();
        let mut inside = known.swatches.iter();
        let here = inside.find(|now| (at..at + it.now.len()).contains(&now.range.start))?;
        is_there.then(|| (it, here.clone()))
    }

    /// Opens the picker of a colour, or closes it.
    pub fn press_swatch(&mut self, at: usize, tx: &mut Tx) {
        let open = self.picking_now().map(|it| it.1.range.start);
        if open.is_some() && open == self.swatch(at).map(|it| it.range.start) {
            return self.end_picking(tx);
        }
        self.begin_picking(at);
        tx.focus_when_shown(FIGURES, false);
    }

    fn swatch(&self, at: usize) -> Option<Colored> {
        self.text()?.known().swatches.get(at).cloned()
    }

    pub fn begin_picking(&mut self, at: usize) {
        let (Some(from), Some(editor)) = (self.swatch(at), self.text()) else { return };
        let [r, g, b, _] = from.color;
        self.picking = Some(Picking {
            path: editor.path.clone(),
            now: editor.text()[from.range.clone()].to_owned(),
            caret: editor.caret(),
            picked: Hsv::from_srgb8([r, g, b]),
            typed: TextEdit::new(hex(from.color)),
            has_written: false,
            from,
        });
        self.end_suggesting();
    }

    pub fn end_picking(&mut self, tx: &mut Tx) {
        self.picking = None;
        self.write_here(tx);
    }

    /// Takes what is picked, or how solid it is.
    pub fn pick(&mut self, picked: Hsv, alpha: u8) {
        let [r, g, b] = picked.to_srgb8();
        self.write_picked([r, g, b, alpha]);
        if let Some(it) = &mut self.picking {
            it.picked = picked;
            // The field keeps the keys, if it has them.
            it.typed.set_selection(0, it.typed.text.len());
            it.typed.insert(&hex([r, g, b, alpha]));
        }
    }

    /// Takes the figures that are typed, once they are a colour.
    pub fn pick_typed(&mut self) {
        let Some(color) = self.picking.as_ref().and_then(|it| color(&it.typed.text)) else {
            return;
        };
        self.write_picked(color);
        if let Some(it) = &mut self.picking {
            it.picked = Hsv::from_srgb8([color[0], color[1], color[2]]);
        }
    }

    fn write_picked(&mut self, color: Rgba) {
        if self.picking_now().is_none() {
            return;
        }
        let Some(mut it) = self.picking.take() else { return };
        if let Some(editor) = self.text_mut() {
            // One step takes back all that was tried.
            if it.has_written {
                editor.edit.undo();
            }
            it.now = it.from.written(color);
            it.has_written = true;
            editor.put(Change { range: it.from.range.clone(), text: it.now.clone() });
            it.caret = editor.caret();
            self.has_typed();
            self.end_suggesting();
        }
        self.picking = Some(it);
    }
}
