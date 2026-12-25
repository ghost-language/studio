//! Finds words in a text, and writes others in their place.

use std::ops::Range;

use regex::{Regex, RegexBuilder};

/// More than this isn't something that somebody goes through.
const MOST: usize = 20_000;

/// What is looked for.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct Search {
    /// What is typed.
    pub words: String,
    /// Whether capitals have to be the same.
    pub is_exact: bool,
    /// Whether only whole words count.
    pub is_whole: bool,
    /// Whether what is typed is a pattern, as in Ghost's own `match()`.
    pub is_pattern: bool,
}

/// What finds it.
#[derive(Clone, Debug)]
pub struct Finder {
    regex: Regex,
    is_whole: bool,
    is_pattern: bool,
}

fn is_word(letter: char) -> bool {
    letter.is_alphanumeric() || letter == '_'
}

impl Search {
    /// What finds it, or why a pattern can't be read. There is none for no words.
    pub fn finder(&self) -> Result<Option<Finder>, String> {
        if self.words.is_empty() {
            return Ok(None);
        }
        let pattern = if self.is_pattern { self.words.clone() } else { regex::escape(&self.words) };
        let regex = RegexBuilder::new(&pattern)
            .case_insensitive(!self.is_exact)
            .multi_line(true)
            .build()
            .map_err(|why| {
                // The last line says what is wrong. Those before it draw where.
                let why = why.to_string();
                let last = why.lines().last().unwrap_or_default();
                last.trim_start_matches("error: ").to_owned()
            })?;
        Ok(Some(Finder { regex, is_whole: self.is_whole, is_pattern: self.is_pattern }))
    }
}

impl Finder {
    /// Everywhere it is in a text, or in a part of it.
    pub fn all(&self, text: &str, within: Option<Range<usize>>) -> Vec<Range<usize>> {
        let within = within.unwrap_or(0..text.len());
        let is_it = |it: &Range<usize>| {
            let is_whole = !self.is_whole
                || !text[..it.start].ends_with(is_word) && !text[it.end..].starts_with(is_word);
            !it.is_empty() && is_whole && it.end <= within.end
        };
        let mut found = Vec::new();
        let mut at = within.start;
        while found.len() < MOST
            && let Some(it) = self.regex.find_at(text, at).map(|it| it.range())
            && it.start <= within.end
        {
            at = it.end;
            if it.is_empty() {
                // A pattern can find nothing at all, over and over.
                let Some(next) = text[at..].chars().next() else { break };
                at += next.len_utf8();
            }
            if is_it(&it) {
                found.push(it);
            }
        }
        found
    }

    /// What is written in the place of one that was found. In a pattern, `$1` is what was found
    /// in its first brackets.
    pub fn instead(&self, text: &str, found: &Range<usize>, with: &str) -> String {
        if !self.is_pattern {
            return with.to_owned();
        }
        let mut made = String::new();
        match self.regex.captures_at(text, found.start) {
            Some(it) => it.expand(with, &mut made),
            None => made.push_str(with),
        }
        made
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found(words: &str, change: impl FnOnce(&mut Search), text: &str) -> Vec<Range<usize>> {
        let mut search = Search { words: words.to_owned(), ..Search::default() };
        change(&mut search);
        search.finder().unwrap().unwrap().all(text, None)
    }

    #[test]
    fn words_are_found_as_somebody_wants_them() {
        let text = "Hero hero heroes\nhero.x(1)";
        assert_eq!(found("hero", |_| {}, text), [0..4, 5..9, 10..14, 17..21]);
        assert_eq!(found("hero", |it| it.is_exact = true, text), [5..9, 10..14, 17..21]);
        assert_eq!(found("hero", |it| it.is_whole = true, text), [0..4, 5..9, 17..21]);
        let (first, more) = (22..24, "nothing in it means more");
        assert_eq!(found("x(", |_| {}, text), std::slice::from_ref(&first), "{more}");
        assert_eq!(found("^h", |it| it.is_pattern = true, text), [0..1, 17..18]);
        assert!(found("z*", |it| it.is_pattern = true, text).is_empty());
        assert!(Search::default().finder().unwrap().is_none());
    }

    #[test]
    fn a_part_of_a_text_can_be_looked_through() {
        let search = Search { words: "a".to_owned(), ..Search::default() };
        let finder = search.finder().unwrap().unwrap();
        assert_eq!(finder.all("a a a a", Some(1..5)), [2..3, 4..5]);
    }

    #[test]
    fn a_pattern_writes_what_it_found() {
        let search =
            Search { words: r"(\w+)\.x".to_owned(), is_pattern: true, ..Search::default() };
        let finder = search.finder().unwrap().unwrap();
        let text = "let a = hero.x;";
        assert_eq!(finder.instead(text, &finder.all(text, None)[0], "$1.at[0]"), "hero.at[0]");
        let broken = Search { words: "(a".to_owned(), is_pattern: true, ..Search::default() };
        assert_eq!(broken.finder().unwrap_err(), "unclosed group");
        let plain = Search { words: "a".to_owned(), ..Search::default() };
        assert_eq!(plain.finder().unwrap().unwrap().instead("a", &(0..1), "$1"), "$1");
    }
}
