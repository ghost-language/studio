//! Which part of a Ghost program is what, for showing it in colour.

use std::ops::Range;

use ghost_lang::names::Names;
use ghost_lang::scanner::Scanner;
use ghost_lang::source::Sources;
use ghost_lang::token::TokenKind;

/// What a part of a program is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    /// A word of the language or an operator.
    Word,
    /// A string, or the text of a template.
    Text,
    /// A number, `true`, `false` or `null`.
    Value,
    /// The name of what is called, or of a method where it is declared.
    Called,
    /// The name of a class.
    Class,
    /// A comment.
    Comment,
    /// What only keeps other things apart.
    Mark,
}

/// Names that are words where another name, a class or `...` follows, as in `private size`.
/// Ghost's own `highlight.rs` has the same list.
const WORDS: [&str; 11] = [
    "abstract",
    "enum",
    "get",
    "implements",
    "interface",
    "is",
    "private",
    "public",
    "readonly",
    "set",
    "static",
];

/// The parts of a program that are not plain names, in order. It is Ghost's own scanner that
/// tells them, so a program that has mistakes in it is shown as Ghost reads it.
pub fn parts(program: &str) -> Vec<(Range<usize>, Part)> {
    use TokenKind::*;
    let mut sources = Sources::default();
    let source = sources.add("", program);
    // A mark at the start of a file is left out by Ghost, which moves everything.
    let skipped = program.len() - sources.text(source).len();
    let text = sources.text(source);
    let mut names = Names::default();
    let mut scanner = Scanner::new(&sources, source, &mut names);
    let mut parts: Vec<(Range<usize>, Part)> = Vec::new();
    // The name that was read last, until it is clear what it is.
    let mut name: Option<Range<usize>> = None;
    let (mut before, mut end) = (EndOfFile, 0);
    loop {
        let token = scanner.token();
        let here = token.span.start as usize..token.span.end as usize;
        if let Some(it) = name.take() {
            let word = &text[it.clone()];
            let is_word = WORDS.contains(&word) && matches!(token.kind, Name | Class | Ellipsis);
            // Classes are the only names that people start with a capital.
            let is_class =
                word.starts_with(char::is_uppercase) && word.contains(char::is_lowercase);
            if is_word {
                parts.push((it, Part::Word));
            } else if is_class || matches!(before, Class | Trait | Extends | New) {
                parts.push((it, Part::Class));
            } else if token.kind == LeftParen {
                parts.push((it, Part::Called));
            }
        }
        // Between tokens there are only blanks and comments.
        let between = &text[end..here.start.max(end)];
        if !between.trim().is_empty() {
            let from = end + between.len() - between.trim_start().len();
            parts.push((from..from + between.trim().len(), Part::Comment));
        }
        end = here.end.max(end);
        let part = match token.kind {
            EndOfFile => break,
            Name => {
                name = Some(here);
                // What came before the name decides, so it is kept until the next token.
                continue;
            }
            String | TemplateText | TemplateEnd => Some(Part::Text),
            Number | True | False | Null => Some(Part::Value),
            Semicolon | Comma | Colon => Some(Part::Mark),
            Dot | QuestionDot | LeftBrace | RightBrace | LeftBracket | RightBracket | LeftParen
            | RightParen => None,
            _ => Some(Part::Word),
        };
        parts.extend(part.map(|part| (here, part)));
        before = token.kind;
    }
    for (range, _) in &mut parts {
        *range = range.start + skipped..range.end + skipped;
    }
    parts
}

#[cfg(test)]
mod tests {
    use super::*;

    fn told(program: &str) -> Vec<(&str, Part)> {
        parts(program).into_iter().map(|(range, part)| (&program[range], part)).collect()
    }

    #[test]
    fn tells_what_every_part_of_a_program_is() {
        use Part::*;
        let program = "// a hero\nclass Hero extends Being {\n  jump(by) { this.y -= 2; draw(\"up\"); }\n}\nlet hero = new Hero();";
        assert_eq!(
            told(program),
            [
                ("// a hero", Comment),
                ("class", Word),
                ("Hero", Class),
                ("extends", Word),
                ("Being", Class),
                ("jump", Called),
                ("this", Word),
                ("-=", Word),
                ("2", Value),
                (";", Mark),
                ("draw", Called),
                ("\"up\"", Text),
                (";", Mark),
                ("let", Word),
                ("=", Word),
                ("new", Word),
                ("Hero", Class),
                (";", Mark),
            ]
        );
    }

    #[test]
    fn a_word_is_one_only_before_a_name() {
        let words = |program| -> Vec<&str> {
            told(program).into_iter().filter(|it| it.1 == Part::Word).map(|it| it.0).collect()
        };
        assert_eq!(words("private size; get;"), ["private"]);
        assert_eq!(words("let set = set;"), ["let", "="]);
    }

    #[test]
    fn a_mark_before_the_program_and_mistakes_in_it_move_nothing() {
        assert_eq!(
            told("\u{feff}let é = 1"),
            [("let", Part::Word), ("=", Part::Word), ("1", Part::Value)]
        );
        assert_eq!(told("let a = \"open").first(), Some(&("let", Part::Word)));
        assert!(told("").is_empty());
    }
}
