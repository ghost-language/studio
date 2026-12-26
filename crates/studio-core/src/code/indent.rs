//! How far lines are in that are inside others: with tabs, or by so many spaces.

use std::ops::Range;

use super::{Change, Part, indent_of, starts};

/// How many lines are looked at to find out.
const MOST_LINES: usize = 5_000;

/// How a text is indented.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Indent {
    /// How many spaces a level is, or how wide a tab is seen.
    size: usize,
    is_tabs: bool,
}

impl Default for Indent {
    fn default() -> Indent {
        Indent::spaces(2)
    }
}

impl Indent {
    /// What Ghost's own formatter writes.
    pub(super) const GHOST: Indent = Indent::spaces(4);
    /// A tab for each level. It is seen as wide as four letters.
    pub const TABS: Indent = Indent { size: 4, is_tabs: true };
    /// The sizes that somebody can choose.
    pub const SIZES: Range<usize> = 1..9;

    /// So many spaces for each level.
    pub const fn spaces(size: usize) -> Indent {
        Indent { size, is_tabs: false }
    }

    /// Whether a level is a tab.
    pub const fn is_tabs(self) -> bool {
        self.is_tabs
    }

    /// How many columns a level is.
    pub const fn size(self) -> usize {
        self.size
    }

    /// How a text is indented already, if any of its lines say so.
    pub fn of(text: &str) -> Option<Indent> {
        let (mut tabs, mut spaces) = (0_usize, 0_usize);
        let mut steps = [0_usize; 9];
        let mut last = 0_usize;
        for line in text.lines().take(MOST_LINES).filter(|it| !it.trim().is_empty()) {
            let indent = indent_of(line);
            if indent.starts_with('\t') {
                tabs += 1;
                continue;
            }
            spaces += usize::from(!indent.is_empty());
            // What a line is in by more than the one before says how far it is each time.
            let step = indent.len().saturating_sub(last);
            if (2..=8).contains(&step) {
                steps[step] += 1;
            }
            last = indent.len();
        }
        if tabs > spaces {
            return Some(Indent::TABS);
        }
        let most = (2..=8).rev().max_by_key(|it| steps[*it]).filter(|it| steps[*it] > 0);
        most.map(Indent::spaces)
    }

    /// What is written for one level.
    pub fn unit(self) -> String {
        self.written(self.size)
    }

    /// The blanks that go over so many columns.
    fn written(self, columns: usize) -> String {
        if self.is_tabs {
            "\t".repeat(columns / self.size) + &" ".repeat(columns % self.size)
        } else {
            " ".repeat(columns)
        }
    }

    /// The changes that make a text that is indented like this one like another. What is inside
    /// a string is a part of the program, and stays as it is.
    pub fn changes_to(self, to: Indent, text: &str, parts: &[(Range<usize>, Part)]) -> Vec<Change> {
        let mut changes = Vec::new();
        for start in starts(text) {
            let old = indent_of(&text[start..]);
            let part = parts[..parts.partition_point(|it| it.0.start < start)].last();
            let is_inside = part.is_some_and(|it| it.0.end > start && it.1 == Part::Text);
            if old.is_empty() || is_inside {
                continue;
            }
            let mut columns = 0;
            for letter in old.chars() {
                columns += if letter == '\t' { self.size - columns % self.size } else { 1 };
            }
            // What isn't a whole level only puts something under something else.
            let (levels, rest) = (columns / self.size, columns % self.size);
            let new = to.unit().repeat(levels) + &" ".repeat(rest);
            if new != old {
                changes.push(Change { range: start..start + old.len(), text: new });
            }
        }
        changes
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::code::{changed, parts};

    fn to(text: &str, from: Indent, to: Indent) -> String {
        changed(text, &from.changes_to(to, text, &parts(text)))
    }

    #[test]
    fn it_is_taken_from_the_lines_of_a_text() {
        assert_eq!(Indent::of("{\n  a {\n    b\n  }\n}"), Some(Indent::spaces(2)));
        assert_eq!(Indent::of("{\n    a {\n        b"), Some(Indent::spaces(4)));
        assert!(Indent::of("{\n\ta\n}").unwrap().is_tabs());
        assert_eq!(Indent::of("a\nb"), None);
    }

    #[test]
    fn a_text_is_indented_in_another_way() {
        let tabs = Indent::TABS;
        let four = "if (a) {\n    if (b) {\n        c();\n    }\n}\n";
        let two = "if (a) {\n  if (b) {\n    c();\n  }\n}\n";
        assert_eq!(to(four, Indent::GHOST, Indent::spaces(2)), two);
        assert_eq!(to(two, Indent::spaces(2), Indent::GHOST), four);
        let tabbed = to(four, Indent::GHOST, tabs);
        assert_eq!(tabbed, "if (a) {\n\tif (b) {\n\t\tc();\n\t}\n}\n");
        assert_eq!(to(&tabbed, tabs, Indent::spaces(2)), two);
    }

    #[test]
    fn what_is_in_a_string_stays() {
        let text = "{\n    let a = `\n    b\n        c`;\n    /*\n     * it\n     */\n}\n";
        let new = "{\n  let a = `\n    b\n        c`;\n  /*\n   * it\n   */\n}\n";
        assert_eq!(to(text, Indent::GHOST, Indent::spaces(2)), new);
    }
}
