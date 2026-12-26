//! What Ghost knows of a program at one place: what could be written there, what a name means,
//! what a call takes, and what a file declares.

use std::collections::BTreeMap;
use std::ops::Range;
use std::path::PathBuf;

use ghost_lang::Checker;
pub use ghost_lang::{Entry, Meaning, Sort};

use super::{Change, Fix, Part, fixes, starts};

/// What is asked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ask {
    /// What could be written there.
    Names,
    /// What the name there means.
    Name,
    /// Which function the call around it is of.
    Call,
    /// What the file declares.
    Whole,
    /// Which import the name is missing that was just written, if it is certain.
    Import,
    /// What can be done about what is wrong there. This has every place in the file where
    /// something is.
    Fixes(Vec<usize>),
}

/// The answer to each.
#[derive(Clone, Debug, PartialEq)]
#[allow(missing_docs)]
pub enum Answer {
    Names(Vec<Meaning>),
    Name(Option<Box<Meaning>>),
    /// The function, and which of its arguments is there.
    Call(Option<Box<(Meaning, usize)>>),
    Whole(Vec<Entry>),
    Import(Option<String>),
    Fixes(Vec<Fix>),
}

/// The programs of a game, and a place in one of them.
#[derive(Clone, Debug)]
pub struct Question {
    /// The folder of the game.
    pub folder: PathBuf,
    /// The paths of all of its programs.
    pub files: Vec<String>,
    /// Those that are open, as they are now.
    pub texts: BTreeMap<String, String>,
    /// The one that is asked about.
    pub path: String,
    /// The byte in it.
    pub at: usize,
    /// What is asked.
    pub ask: Ask,
}

/// Adds the programs that a question is about, which is needed for each answer.
fn add(checker: &mut Checker, question: &Question) {
    question.texts.iter().for_each(|(file, text)| checker.lend_text(file, text));
    for file in question.files.iter().filter(|it| **it != question.path) {
        // One that is gone since has nothing to say.
        _ = checker.add_file(file);
    }
}

/// What could be written at a place in the text that a question is about.
pub(super) fn names_at(
    checker: &mut Checker,
    question: &Question,
    text: &str,
    at: usize,
) -> Vec<Meaning> {
    add(checker, question);
    checker.suggest(&question.path, text, at)
}

/// Answers a question. The checker is one for editing, and can be used again.
pub fn answer(checker: &mut Checker, question: &Question) -> Answer {
    let Question { folder, texts, path, at, ask, .. } = question;
    checker.set_directory(folder);
    add(checker, question);
    let text = texts.get(path).map_or("", String::as_str);
    match ask {
        Ask::Names => Answer::Names(checker.suggest(path, text, *at)),
        Ask::Name => Answer::Name(checker.about(path, text, *at).map(Box::new)),
        Ask::Call => {
            let mut found = checker.call_at(path, text, *at);
            if found.is_none() {
                // While it isn't closed yet, what follows is taken for more of it.
                let closed = format!("{});{}", &text[..*at], &text[*at..]);
                add(checker, question);
                found = checker.call_at(path, &closed, *at);
            }
            Answer::Call(found.map(Box::new))
        }
        Ask::Whole => Answer::Whole(checker.outline(path, text)),
        Ask::Import => Answer::Import(fixes::import_before(checker, question, text)),
        Ask::Fixes(wrong) => Answer::Fixes(fixes::fixes(checker, question, text, wrong)),
    }
}

/// What a program declares, which can be asked about it alone.
pub fn outline(path: &str, text: &str) -> Vec<Entry> {
    Checker::for_editing().outline(path, text)
}

/// Where the word before a place begins.
pub fn word_before(text: &str, at: usize) -> usize {
    let is_word = |it: &(usize, char)| it.1.is_alphanumeric() || it.1 == '_';
    text[..at].char_indices().rev().take_while(is_word).last().map_or(at, |it| it.0)
}

/// The path that an import has before a place, if that is where it is.
pub fn path_before(text: &str, at: usize) -> Option<Range<usize>> {
    let line = text[..at].rfind('\n').map_or(0, |it| it + 1);
    let written = &text[line..at];
    let quote = written.rfind(['"', '\''])?;
    let before = written[..quote].trim_end();
    let is_import = written.trim_start().starts_with("import");
    let is_path = before.ends_with("from") || before.ends_with("import");
    (is_import && is_path).then_some(line + quote + 1..at)
}

/// Whether something can be suggested at a place: not in words that aren't code.
pub fn is_code(text: &str, parts: &[(Range<usize>, Part)], at: usize) -> bool {
    let index = parts.partition_point(|it| it.0.end < at);
    let around = parts[index..].iter().take_while(|it| it.0.start < at);
    !around.into_iter().any(|(range, part)| match part {
        // One goes on to the end of its line.
        Part::Comment => {
            at > range.start && (at < range.end || !text[range.clone()].ends_with("*/"))
        }
        Part::Text | Part::Value => at > range.start && at < range.end || *part == Part::Value,
        _ => false,
    })
}

/// How well a name fits what is typed, the lower the better, and which of its letters that
/// are. Letters can be left out, but what begins a word of it comes first: `gob` and `gO` both
/// find `getObject`.
pub fn fit(typed: &str, name: &str) -> Option<(u32, Vec<usize>)> {
    let letters: Vec<(usize, char)> = name.char_indices().collect();
    let begins = |at: usize| {
        let now = letters[at].1;
        let before = at.checked_sub(1).map(|it| letters[it].1);
        before.is_none_or(|it| !it.is_alphanumeric() || now.is_uppercase() && !it.is_uppercase())
    };
    let same = |a: char, b: char| a == b || a.to_lowercase().eq(b.to_lowercase());
    let typed: Vec<char> = typed.chars().collect();
    let begins_so = typed.len() <= letters.len()
        && typed.iter().zip(&letters).all(|(typed, letter)| same(*typed, letter.1));
    // Each letter is looked for at the start of a word first, as long as the rest is there too.
    let mut found: Vec<usize> = Vec::new();
    let has_rest = |from: usize, rest: &[char]| {
        let mut left = letters[from..].iter();
        rest.iter().all(|typed| left.any(|letter| same(*typed, letter.1)))
    };
    for (nth, letter) in typed.iter().enumerate() {
        let from = found.last().map_or(0, |it| it + 1);
        let rest = &typed[nth + 1..];
        let can = |at: &usize| same(*letter, letters[*at].1) && has_rest(at + 1, rest);
        let next =
            Some(from).filter(|at| *at < letters.len() && (nth > 0 || begins(*at)) && can(at));
        let word = || (from..letters.len()).find(|at| begins(*at) && can(at));
        found.push(next.or_else(word).or_else(|| (from..letters.len()).find(can))?);
    }
    let gaps = found.windows(2).filter(|it| it[1] != it[0] + 1 && !begins(it[1])).count();
    let jumps = found.windows(2).filter(|it| it[1] != it[0] + 1).count();
    let first = found.first().copied().unwrap_or(0);
    // Who types a capital means one.
    let other = |(typed, at): (&char, &usize)| match *typed == letters[*at].1 {
        true => 0,
        false if typed.is_uppercase() => 40,
        false => 2,
    };
    let other: usize = typed.iter().zip(&found).map(other).sum();
    let base = if begins_so {
        0
    } else if begins(first) || typed.is_empty() {
        100
    } else {
        300
    };
    let rank = base + 60 * gaps + 20 * jumps + other + first.min(20);
    Some((rank as u32, found.into_iter().map(|it| letters[it].0).collect()))
}

/// Writes a suggestion instead of what is typed of it, with the import that it needs. Answers
/// the changes and where the caret is after them.
pub fn accept(text: &str, typed: Range<usize>, meaning: &Meaning) -> (Vec<Change>, usize) {
    let after = &text[typed.end..];
    let is_called = matches!(meaning.sort, Sort::Function | Sort::Method);
    let mut words = meaning.name.clone();
    let mut back = 0;
    if is_called && !after.starts_with('(') {
        let takes = meaning.written.split_once('(').is_none_or(|it| !it.1.starts_with(')'));
        words.push_str("()");
        back = usize::from(takes);
    }
    let mut changes = vec![Change { range: typed.clone(), text: words.clone() }];
    let mut caret = typed.start + words.len() - back;
    if let Some(import) = &meaning.import {
        let change = to_import(text, import);
        caret += change.text.len() - change.range.len();
        changes.insert(0, change);
    }
    (changes, caret)
}

/// Where an import goes: into the braces of one that is there for the same file, and else
/// under the last one. It has the same quotes as that.
pub fn to_import(text: &str, import: &str) -> Change {
    let lines = starts(text).into_iter().map(|at| (at, text[at..].lines().next().unwrap_or("")));
    let imports: Vec<(usize, &str)> = lines.filter(|it| it.1.starts_with("import ")).collect();
    let has_single = imports.last().is_some_and(|it| it.1.contains('\''));
    let import = &if has_single { import.replace('"', "'") } else { import.to_owned() };
    let names = import.split_once(" from ").map_or("", |it| it.0);
    let path = |import: &str| import.split(['"', '\'']).nth(1).unwrap_or_default().to_owned();
    let name = names.trim_start_matches("import").trim_matches([' ', '{', '}']);
    let same = imports.iter().find(|it| path(it.1) == path(import) && it.1.contains('{'));
    if let Some((at, line)) = same.filter(|_| !names.is_empty())
        && let Some(end) = line.find('}')
    {
        let end = line[..end].trim_end().trim_end_matches(',').len();
        let comma = if line[..end].ends_with('{') { " " } else { ", " };
        let at = at + end;
        return Change { range: at..at, text: format!("{comma}{name}") };
    }
    if let Some((at, line)) = imports.last() {
        let at = at + line.len();
        return Change { range: at..at, text: format!("\n{import}") };
    }
    // Comments at the top say what the file is, and stay there.
    let mut top = 0;
    for line in text.split_inclusive('\n').take_while(|it| it.starts_with("//")) {
        top += line.len();
    }
    let at = if text[top..].starts_with('\n') { top + 1 } else { 0 };
    let room = if text[at..].starts_with('\n') || text[at..].is_empty() { "\n" } else { "\n\n" };
    Change { range: at..at, text: format!("{import}{room}") }
}

/// Where each parameter is in how a function is written.
pub fn parameters(written: &str) -> Vec<Range<usize>> {
    let Some(open) = written.find('(') else { return Vec::new() };
    let (mut depth, mut from) = (0usize, open + 1);
    let mut found = Vec::new();
    for (at, letter) in written.char_indices().skip_while(|it| it.0 < open) {
        let is_end = letter == ')' && depth == 1;
        if is_end || letter == ',' && depth == 1 {
            let piece = &written[from..at];
            let start = from + (piece.len() - piece.trim_start().len());
            if start < at {
                found.push(start..at);
            }
            from = at + 1;
        }
        match letter {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth -= 1,
            _ => {}
        }
        if is_end {
            break;
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::super::parts;
    use super::*;

    fn best(typed: &str, names: &[&str]) -> Vec<String> {
        let fits = |name: &&str| fit(typed, name).map(|it| (it.0, (*name).to_owned()));
        let mut found: Vec<_> = names.iter().filter_map(fits).collect();
        found.sort_by_key(|it| it.0);
        found.into_iter().map(|it| it.1).collect()
    }

    #[test]
    fn letters_can_be_left_out() {
        let names = ["setColor", "getColor", "object", "getObject", "forget", "rectangle"];
        assert_eq!(best("get", &names), ["getColor", "getObject", "forget"]);
        assert_eq!(best("gob", &names), ["getObject"]);
        assert_eq!(best("gO", &names)[0], "getObject");
        assert_eq!(best("Ma", &["math", "Tilemap", "Map"])[0], "Map");
        assert_eq!(best("co", &names), ["setColor", "getColor"]);
        assert_eq!(best("rect", &names), ["rectangle"]);
        assert_eq!(best("", &names).len(), names.len());
        assert!(best("zz", &names).is_empty());
        assert_eq!(fit("gob", "getObject").unwrap().1, [0, 3, 4]);
        assert_eq!(fit("é", "café").unwrap().1, [3]);
    }

    fn done(text: &str, meaning: &Meaning) -> String {
        let at = text.find('|').unwrap();
        let text = text.replace('|', "");
        let (changes, caret) = accept(&text, word_before(&text, at)..at, meaning);
        let mut made = text.clone();
        for change in changes.iter().rev() {
            made.replace_range(change.range.clone(), &change.text);
        }
        made.insert(caret, '|');
        made
    }

    #[test]
    fn what_is_chosen_is_written_with_what_it_needs() {
        let walk = Meaning {
            name: "walk".to_owned(),
            sort: Sort::Method,
            written: "walk(dx, dy)".to_owned(),
            ..Meaning::default()
        };
        assert_eq!(done("ada.wa|;", &walk), "ada.walk(|);");
        assert_eq!(done("ada.wa|(1);", &walk), "ada.walk|(1);");
        let rest = Meaning { name: "rest".into(), written: "rest()".into(), ..walk };
        assert_eq!(done("ada.|", &rest), "ada.rest()|");

        let player = Meaning {
            name: "Player".to_owned(),
            sort: Sort::Class,
            import: Some("import { Player } from \"player\";".to_owned()),
            ..Meaning::default()
        };
        let line = "import { Player } from \"player\";";
        assert_eq!(done("new Pl|", &player), format!("{line}\n\nnew Player|"));
        assert_eq!(
            done("// My game\n\nnew Pl|", &player),
            format!("// My game\n\n{line}\n\nnew Player|")
        );
        assert_eq!(
            done("import \"a\";\nimport b from \"b\";\n\nPl|", &player),
            format!("import \"a\";\nimport b from \"b\";\n{line}\n\nPlayer|")
        );
        assert_eq!(
            done("import { SPEED } from \"player\";\nPl|", &player),
            "import { SPEED, Player } from \"player\";\nPlayer|"
        );
        assert_eq!(
            done("import { SPEED } from 'player';\nPl|", &player),
            "import { SPEED, Player } from 'player';\nPlayer|"
        );
        assert_eq!(
            done("import 'a';\nPl|", &player),
            "import 'a';\nimport { Player } from 'player';\nPlayer|"
        );
    }

    #[test]
    fn a_path_is_known_from_other_words() {
        let at = |text: &str| path_before(text, text.len()).map(|it| text[it].to_owned());
        assert_eq!(at("import { a } from \"sce"), Some("sce".to_owned()));
        assert_eq!(at("let a = 1;\nimport \""), Some(String::new()));
        assert_eq!(at("import \"a\";"), None);
        assert_eq!(at("print(\"a"), None);
    }

    #[test]
    fn nothing_is_suggested_in_what_is_no_code() {
        let is = |text: &str| {
            let at = text.find('|').unwrap();
            let text = text.replace('|', "");
            is_code(&text, &parts(&text), at)
        };
        assert!(is("let a = b|"));
        assert!(is("a.|\n// more"));
        assert!(is("print(\"a\"|)"));
        assert!(!is("print(\"a|b\")"));
        assert!(!is("// a|"));
        assert!(!is("// a|b\nlet c"));
        assert!(!is("let a = 12|"));
        assert!(is("`${a|}`"));
    }

    #[test]
    fn the_parameters_of_a_function_are_found() {
        let of = |text: &str| -> Vec<String> {
            parameters(text).into_iter().map(|it| text[it].to_owned()).collect()
        };
        assert_eq!(
            of("walk(village, dx = f(1, 2), [a, b]): number"),
            ["village", "dx = f(1, 2)", "[a, b]"]
        );
        assert!(of("rest()").is_empty() && of("speed").is_empty());
    }

    #[test]
    fn one_checker_answers_again_and_again() {
        let mut checker = Checker::for_editing();
        let main = "import { Player } from \"player\";\nlet ada = new Player();\nada.";
        let texts = [("main.gs", main), ("player.gs", "export class Player { speed = 90; }")];
        let texts = texts.map(|(path, text)| (path.to_owned(), text.to_owned()));
        let mut question = Question {
            folder: std::env::temp_dir(),
            files: vec!["main.gs".to_owned(), "player.gs".to_owned(), "gone.gs".to_owned()],
            texts: BTreeMap::from(texts),
            path: "main.gs".to_owned(),
            at: main.len(),
            ask: Ask::Names,
        };
        for _ in 0..2 {
            let Answer::Names(names) = answer(&mut checker, &question) else { panic!() };
            assert_eq!(names[0].name, "speed");
        }
        (question.ask, question.at) = (Ask::Name, main.find("Player").unwrap());
        let Answer::Name(Some(found)) = answer(&mut checker, &question) else { panic!() };
        assert_eq!(found.at.unwrap().0, "player.gs");
        let open = "ada.jump(1, \nif (true) {}\nclass A { jump(high, far) {} }\nlet ada = new A();";
        question.texts.insert("main.gs".to_owned(), open.to_owned());
        (question.ask, question.at) = (Ask::Call, open.find('\n').unwrap());
        let Answer::Call(Some(found)) = answer(&mut checker, &question) else { panic!() };
        assert_eq!((found.0.written.as_str(), found.1), ("jump(high, far)", 1));
        question.texts.insert("main.gs".to_owned(), main.to_owned());
        question.ask = Ask::Whole;
        let Answer::Whole(all) = answer(&mut checker, &question) else { panic!() };
        assert_eq!(all[0].meaning.name, "ada");
    }
}
