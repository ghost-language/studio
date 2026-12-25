//! The documentation in the window: a page of it is open in a tab, as a file is, and what is
//! asked about a name leads there.

use std::ops::Range;
use std::sync::OnceLock;

use rune::{TextEdit, Tx};
use studio_core::code::Meaning;
use studio_core::docs::{Doc, Docs, PLACE, Shelf, Spot};
use studio_core::{File, Kind};

use crate::app::{App, Over};
use crate::files::{Content, Opened};
use crate::tabs::Shown;

/// What is typed first to find something in the documentation.
pub const SOUGHT: char = '?';

/// How far what was led to is from the top.
const ABOVE: f32 = 28.0;

/// The page that is open, which is the list of all of them if there is none.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Reading {
    pub doc: Option<usize>,
    /// The part of it that something led to.
    pub part: Option<usize>,
}

impl Reading {
    /// Reads what the path of a tab says.
    fn of(path: &str) -> Option<Reading> {
        if path == PLACE {
            return Some(Reading::default());
        }
        let Spot { doc, part } = docs().follow("", path)?;
        Some(Reading { doc: Some(doc), part })
    }

    pub fn page(self) -> Option<&'static Doc> {
        docs().all.get(self.doc?)
    }

    /// What the tab is called.
    pub fn name(self) -> &'static str {
        self.page().map_or("Documentation", |it| &it.page.title)
    }
}

/// Every page there is.
pub fn docs() -> &'static Docs {
    static DOCS: OnceLock<Docs> = OnceLock::new();
    DOCS.get_or_init(|| {
        let of_ghost = ghost_lang::reference::PAGES.iter().map(|(path, text)| {
            let shelf = match path.split('/').nth(1) {
                Some("modules") => Shelf::GhostModules,
                Some("values") => Shelf::GhostValues,
                _ if *path == "tour.md" => Shelf::Start,
                _ => Shelf::Ghost,
            };
            (format!("ghost/{path}"), shelf, *text)
        });
        let of_lumen = lumen::modules::PAGES.iter().map(|(path, text)| {
            let shelf = match path.split('/').nth(1) {
                Some("modules") => Shelf::LumenModules,
                Some("classes") => Shelf::LumenClasses,
                _ => Shelf::Start,
            };
            (format!("lumen/{path}"), shelf, *text)
        });
        let own = [
            ("files", include_str!("../../../docs/files.md")),
            ("code", include_str!("../../../docs/code.md")),
            ("sprites", include_str!("../../../docs/sprites.md")),
            ("maps", include_str!("../../../docs/maps.md")),
            ("sounds", include_str!("../../../docs/sounds.md")),
            ("panels", include_str!("../../../docs/panels.md")),
        ];
        let own = own.map(|(name, text)| (format!("editor/{name}.md"), Shelf::Editor, text));
        Docs::new(of_lumen.chain(of_ghost).chain(own))
    })
}

/// Whether the path of a tab is that of a page of the documentation.
pub fn is_doc(path: &str) -> bool {
    path.starts_with(PLACE)
}

/// What the tab of a page has for a file.
pub fn file(path: &str) -> Option<File> {
    let size = Reading::of(path)?.page().map_or(0, |it| it.text.len() as u64);
    Some(File { path: path.to_owned(), kind: Kind::Other, size, changed: None })
}

/// Opens the page that a path is of.
pub fn open(path: &str) -> Option<Shown> {
    let reading = Reading::of(path)?;
    let path = path.split('#').next().unwrap_or(path);
    Some(Shown::new(Opened { file: file(path)?, content: Content::Doc(reading) }))
}

/// The key of a part of a page.
pub fn part_key(part: usize) -> String {
    format!("part {part}")
}

impl App {
    /// The page of the documentation that is seen.
    pub fn reading(&self) -> Option<Reading> {
        match self.opened()?.content {
            Content::Doc(it) => Some(it),
            _ => None,
        }
    }

    /// Shows the list of all pages.
    pub fn show_docs(&mut self, tx: &mut Tx) {
        self.go_and_remember(PLACE, 0..0, tx);
    }

    /// Shows a page, or a part of one.
    pub fn read_about(&mut self, spot: Spot, tx: &mut Tx) {
        self.go_and_remember(&docs().link(spot), 0..0, tx);
    }

    /// Finds something in the documentation.
    pub fn search_docs(&mut self, words: &str, tx: &mut Tx) {
        self.show_over(Some(Over::Palette), tx);
        self.typed = TextEdit::new(format!("{SOUGHT}{words}"));
    }

    /// Shows what the documentation says of a name, or looks for it there.
    pub fn read_meaning(&mut self, meaning: Option<&Meaning>, tx: &mut Tx) {
        match meaning.map(|it| (docs().about(it), it)) {
            Some((Some(spot), _)) => self.read_about(spot, tx),
            Some((None, it)) => self.search_docs(&it.name, tx),
            None => self.show_docs(tx),
        }
    }

    /// Goes to a page that is known by its path, and as far down as somebody was. It answers
    /// whether there is one.
    pub fn go_to_doc(&mut self, path: &str, down: Range<usize>, tx: &mut Tx) -> bool {
        let Some(shown) = open(path) else { return false };
        let Content::Doc(reading) = shown.opened.content else { return false };
        let was_seen = self.reading().is_some_and(|it| it.doc == reading.doc);
        self.show_tab(shown);
        let Some(shown) = self.tabs.shown_mut() else { return false };
        shown.opened.content = Content::Doc(reading);
        let key = shown.key();
        if let Some(part) = reading.part {
            // One that is only drawn now goes there by itself.
            shown.forget_scroll();
            if was_seen {
                tx.scroll_key_to(part_key(part), ABOVE);
            }
        } else {
            shown.scroll_to(down.start as f32);
            if was_seen {
                tx.scroll_to_instant(key, 0.0, down.start as f32);
            }
        }
        true
    }

    /// Goes where a link in the documentation leads. It answers whether it is one of those.
    pub fn follow_doc(&mut self, link: &str, tx: &mut Tx) -> bool {
        let Some(from) = self.reading().and_then(Reading::page) else { return false };
        let Some(spot) = docs().follow(&from.key, link) else { return false };
        self.read_about(spot, tx);
        true
    }
}

/// Goes to the part that something led to, once it is there.
pub fn goes_to_part(part: usize) -> impl Fn(&mut Tx) + 'static {
    move |tx| tx.scroll_key_to(part_key(part), ABOVE)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_page_can_be_read() {
        let docs = docs();
        assert!(docs.all.len() > 60);
        for doc in &docs.all {
            let (key, page) = (&doc.key, &doc.page);
            assert!(!page.title.is_empty(), "{key} has no title");
            assert!(page.brief.len() > 10, "{key} doesn't say what it is: {}", page.brief);
            assert!(!page.brief.starts_with(['-', '|', '#']), "{key}: {}", page.brief);
        }
    }

    /// A link that leads nowhere is only text to whoever reads, so nobody would say so.
    #[test]
    fn links_between_pages_lead_somewhere() {
        for doc in &docs().all {
            for link in doc.text.split("](").skip(1) {
                let link = link.split(')').next().unwrap_or_default();
                let is_page = link.ends_with(".md") || link.contains(".md#");
                if is_page && !link.contains("://") {
                    assert!(docs().follow(&doc.key, link).is_some(), "{}: {link}", doc.key);
                }
            }
        }
    }
}
