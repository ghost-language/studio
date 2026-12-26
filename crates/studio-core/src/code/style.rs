//! Puts a program in Ghost's style.

use ghost_lang::color::Profile;
use ghost_lang::format::format;
use ghost_lang::render::{Layout, Look};

use super::{Indent, changed, parts};

/// A program in Ghost's style with an indentation of its own, or nothing if it can't be read as
/// a program.
pub fn formatted(name: &str, text: &str, indent: Indent) -> Option<String> {
    let look = Look { layout: Layout::Plain, profile: Profile::Plain, width: 80 };
    let new = format(name, text, look).ok()?;
    if indent == Indent::GHOST {
        return Some(new);
    }
    Some(changed(&new, &Indent::GHOST.changes_to(indent, &new, &parts(&new))))
}

/// Where a place in a text is once it was formatted: at the same word as before. That changes
/// the blanks between the words, and adds or takes out a `;` or a bracket here and there.
pub fn after_format(text: &str, new: &str, at: usize) -> usize {
    let letters = |it: &str| -> Vec<(usize, char)> {
        it.char_indices().filter(|it| !it.1.is_whitespace()).collect()
    };
    let (old, now) = (letters(text), letters(new));
    let count = old.partition_point(|it| it.0 < at);
    let is_at_letter = old.get(count).is_some_and(|it| it.0 == at);
    // Goes through both until all those before it are behind.
    let (mut from, mut to, mut end) = (0, 0, 0);
    while from < count && to < now.len() {
        if old[from].1 == now[to].1 {
            end = now[to].0 + now[to].1.len_utf8();
            (from, to) = (from + 1, to + 1);
        } else if now.get(to + 1).is_some_and(|it| it.1 == old[from].1) {
            to += 1;
        } else {
            from += 1;
        }
    }
    if is_at_letter {
        let is_same = |it: &&(usize, char)| it.1 == old[count].1;
        let next = now[to..].iter().take(2).find(is_same).or(now.get(to));
        return next.map_or(new.len(), |it| it.0);
    }
    // One on a line of its own stays on the line after.
    let from = text[..at].trim_end().len();
    let lines = text[from..at].matches('\n').count();
    let next = now.get(to).map_or(new.len(), |it| it.0);
    let mut ends = new[end..next].match_indices('\n').map(|it| end + it.0 + 1);
    match lines {
        0 => end,
        _ => ends.nth(lines - 1).unwrap_or(end),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_caret_stays_with_its_word() {
        let text = "let   a=1;\n\nif(a){b( )}\n";
        let new = formatted("a.gs", text, Indent::default()).unwrap();
        assert_eq!(new, "let a = 1;\n\nif (a) { b(); }\n");
        let at = |words: &str| {
            let at = after_format(text, &new, text.find(words).unwrap());
            new[at..].chars().take(2).collect::<String>()
        };
        assert_eq!([at("a="), at("1;"), at("if"), at("b(")], ["a ", "1;", "if", "b("]);
        assert_eq!(at("}"), "}\n", "after a `;` that was added");
        assert_eq!(after_format(text, &new, 11), 11, "the empty line");
        assert_eq!(after_format(text, &new, text.len()), new.len());
        assert_eq!(formatted("a.gs", "let a = ;", Indent::default()), None);
    }

    #[test]
    fn it_is_indented_as_it_is_wanted() {
        let text = "class A{b(){\nlet a=1; // one\nif(a){\nc(); // two\n}\n}}";
        let two = "class A {\n  b() {\n    let a = 1; // one\n    if (a) {\n      c(); // two\n    }\n  }\n}\n";
        let new = formatted("a.gs", text, Indent::default()).unwrap();
        assert_eq!(new, two);
        let four = formatted("a.gs", text, Indent::spaces(4)).unwrap();
        for indent in [Indent::spaces(2), Indent::spaces(3), Indent::TABS] {
            let once = formatted("a.gs", &four, indent).unwrap();
            assert_eq!(formatted("a.gs", &once, indent).unwrap(), once, "{indent:?}");
            assert_eq!(formatted("a.gs", &once, Indent::spaces(4)).unwrap(), four);
        }
        let below = "a() // one\n.bcd() // two\n.c(); // three\n";
        let new = formatted("a.gs", below, Indent::default()).unwrap();
        assert_eq!(new, "a() // one\n  .bcd() // two\n  .c();  // three\n");
    }
}
