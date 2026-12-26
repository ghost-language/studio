//! What can be done at once about something that is wrong in a program: the import that a name
//! needs, the name that was likely meant, and the `let` that is missing.

use std::ops::Range;

use ghost_lang::Checker;

use super::asking::{names_at, to_import};
use super::{Change, Meaning, Question, Sort, changed, difference, word_before};

/// How many names are offered for one that isn't known.
const MOST_NAMES: usize = 3;
/// How many names are looked for at once.
const MOST_MISSING: usize = 24;

/// Something that can be done about a problem.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fix {
    /// What it does, as it is called in a menu.
    pub title: String,
    /// What it changes, in order.
    pub changes: Vec<Change>,
}

/// The name that a place is in or just after.
fn name_at(text: &str, at: usize) -> Option<Range<usize>> {
    let is_name = |it: char| it.is_alphanumeric() || it == '_';
    let start = word_before(text, at);
    let end = at + text[at..].find(|it| !is_name(it)).unwrap_or(text.len() - at);
    text[start..end].starts_with(|it: char| it.is_alphabetic() || it == '_').then_some(start..end)
}

/// The files that would bring a name, each with the import for it. There are none if the name is
/// known already.
fn imports<'a>(known: &'a [Meaning], name: &str) -> Vec<&'a Meaning> {
    let same: Vec<&Meaning> = known.iter().filter(|it| it.name == name && !it.is_guess).collect();
    if same.iter().any(|it| it.import.is_none()) {
        return Vec::new();
    }
    same
}

/// The import that the name before a place is missing, when only one can be meant. A name is
/// never taken for one while it could still become another.
pub(super) fn import_before(
    checker: &mut Checker,
    question: &Question,
    text: &str,
) -> Option<String> {
    let at = question.at;
    let is_class = text[..at].ends_with('(');
    let end = text[..at].strip_suffix(['.', '('])?.len();
    let start = word_before(text, end);
    let (before, name) = (text[..start].trim_end(), &text[start..end]);
    if name.is_empty() || before.ends_with('.') || is_class && !before.ends_with("new") {
        return None;
    }
    let known = names_at(checker, question, text, end);
    let found = imports(&known, name);
    let [one] = found[..] else { return None };
    let is_it = match one.sort {
        Sort::Class => true,
        Sort::Function | Sort::Type | Sort::Word | Sort::File => false,
        _ => !is_class,
    };
    one.import.clone().filter(|_| is_it)
}

/// How many letters have to be written, taken out or changed to make one word another. Two that
/// have only changed places count once.
fn distance(one: &str, other: &str) -> usize {
    let (one, other): (Vec<char>, Vec<char>) = (one.chars().collect(), other.chars().collect());
    let mut rows = vec![(0..=other.len()).collect::<Vec<usize>>()];
    for (y, a) in one.iter().enumerate() {
        let mut row = vec![y + 1];
        for (x, b) in other.iter().enumerate() {
            let same = usize::from(!a.eq_ignore_ascii_case(b)) * 2 + usize::from(a != b);
            let least = (rows[y][x + 1] + 2).min(row[x] + 2).min(rows[y][x] + same.min(2));
            let is_turned = y > 0 && x > 0 && a == &other[x - 1] && b == &one[y - 1];
            row.push(if is_turned { least.min(rows[y - 1][x - 1] + 2) } else { least });
        }
        rows.push(row);
    }
    rows[one.len()][other.len()]
}

/// The names that are nearly the same, the nearest first.
fn alike<'a>(known: &'a [Meaning], name: &str) -> Vec<&'a str> {
    let most = (name.chars().count() * 2 / 3).clamp(2, 6);
    let mut found: Vec<(usize, &str)> = known
        .iter()
        .filter(|it| it.import.is_none() && !it.is_guess && it.sort != Sort::Word)
        .filter(|it| it.name != name && it.name.chars().count() > 1)
        .map(|it| (distance(name, &it.name), it.name.as_str()))
        .filter(|it| it.0 <= most)
        .collect();
    found.sort_by_key(|it| it.0);
    found.dedup_by_key(|it| it.1);
    // One that is much further away than the first was not meant.
    let least = found.first().map_or(0, |it| it.0);
    let near = found.into_iter().filter(|it| it.0 <= least + 1);
    near.take(MOST_NAMES).map(|it| it.1).collect()
}

/// Everything that can be done about the name at the place of a question. `wrong` says where
/// anything is wrong in the same file.
pub(super) fn fixes(
    checker: &mut Checker,
    question: &Question,
    text: &str,
    wrong: &[usize],
) -> Vec<Fix> {
    let Some(range) = name_at(text, question.at) else { return Vec::new() };
    let name = &text[range.clone()];
    let known = names_at(checker, question, text, range.end);
    if known.iter().any(|it| it.name == name && it.import.is_none() && !it.is_guess) {
        return Vec::new();
    }
    let is_member = text[..range.start].trim_end().ends_with('.');
    let mut fixes = Vec::new();
    if !is_member {
        for import in imports(&known, name).iter().filter_map(|it| it.import.as_deref()) {
            let from = import.split('"').nth(1).unwrap_or_default();
            let title = format!("Add import from \"{from}\"");
            fixes.push(Fix { title, changes: vec![to_import(text, import)] });
        }
        if !fixes.is_empty() {
            fixes.extend(missing(checker, question, text, wrong));
        }
    }
    for it in alike(&known, name) {
        let title = format!("Change spelling to \"{it}\"");
        let change = Change { range: range.clone(), text: it.to_owned() };
        fixes.push(Fix { title, changes: vec![change] });
    }
    let line = text[..range.start].rfind('\n').map_or(0, |it| it + 1);
    let after = text[range.end..].trim_start_matches([' ', '\t']);
    let is_set = after.starts_with('=') && !after.starts_with("==") && !after.starts_with("=>");
    if is_set && text[line..range.start].trim().is_empty() {
        let title = format!("Declare \"{name}\" with let");
        let change = Change { range: range.start..range.start, text: "let ".to_owned() };
        fixes.push(Fix { title, changes: vec![change] });
    }
    fixes
}

/// What brings every name that is missing, if there are several and each can be only one.
fn missing(checker: &mut Checker, question: &Question, text: &str, wrong: &[usize]) -> Option<Fix> {
    let mut names: Vec<Range<usize>> = Vec::new();
    for range in wrong.iter().filter_map(|at| name_at(text, *at)) {
        let is_member = text[..range.start].trim_end().ends_with('.');
        let is_new = names.iter().all(|it| text[it.clone()] != text[range.clone()]);
        if is_new && !is_member && names.len() < MOST_MISSING {
            names.push(range);
        }
    }
    let mut new = text.to_owned();
    let mut count = 0;
    for range in names {
        let known = names_at(checker, question, text, range.end);
        if let [one] = imports(&known, &text[range])[..]
            && let Some(import) = &one.import
        {
            new = changed(&new, &[to_import(&new, import)]);
            count += 1;
        }
    }
    let title = "Add all missing imports".to_owned();
    (count > 1).then(|| Fix { title, changes: difference(text, &new).into_iter().collect() })
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;
    use crate::code::{Answer, Ask, answer, check};

    const BOSS: &str = "export class Boss { hp = 3; hit() {} }\nexport let level = { size: 1 };\n";

    fn question(text: &str, at: usize, ask: Ask) -> Question {
        let texts = [("main.gs", text), ("boss.gs", BOSS)];
        let texts = texts.map(|(path, text)| (path.to_owned(), text.to_owned()));
        Question {
            folder: std::env::temp_dir(),
            files: vec!["main.gs".to_owned(), "boss.gs".to_owned()],
            texts: BTreeMap::from(texts),
            path: "main.gs".to_owned(),
            at,
            ask,
        }
    }

    /// Every fix for what Ghost says is wrong at a word, with the program after it.
    fn fixed(text: &str, word: &str) -> Vec<(String, String)> {
        let at = text.find(word).unwrap();
        let mut asked = question(text, at, Ask::Fixes(Vec::new()));
        let found = check(&asked.folder, &asked.files, &asked.texts, |_| {});
        let wrong: Vec<usize> = found["main.gs"].iter().map(|it| it.range.start).collect();
        assert!(wrong.contains(&at), "nothing is wrong with `{word}`: {found:?}");
        asked.ask = Ask::Fixes(wrong);
        let Answer::Fixes(fixes) = answer(&mut Checker::for_editing(), &asked) else { panic!() };
        fixes.into_iter().map(|it| (it.title, changed(text, &it.changes))).collect()
    }

    #[test]
    fn a_name_that_is_missing_gets_its_import() {
        let text = "let a = math.floor(1.5);\n";
        let whole = format!("import \"ghost:math\";\n\n{text}");
        assert_eq!(fixed(text, "math"), [("Add import from \"ghost:math\"".to_owned(), whole)]);
        let text = "import \"ghost:math\";\n\nlet a = new Boss();\nlet b = random.random();\n";
        let found = fixed(text, "Boss");
        assert_eq!(found[0].0, "Add import from \"boss\"");
        assert_eq!(found[1].0, "Add all missing imports");
        let top = "import \"ghost:math\";\nimport { Boss } from \"boss\";\n";
        assert!(found[0].1.starts_with(&format!("{top}\nlet")), "{}", found[0].1);
        assert!(
            found[1].1.starts_with(&format!("{top}import \"ghost:random\";\n\nlet a = new")),
            "{}",
            found[1].1
        );
    }

    #[test]
    fn a_name_that_is_written_wrong_is_put_right() {
        let text = "class Player {\n  speed = 9;\n  run() { return this.sped; }\n}\n\
                    let player = new Player();\nconsole.log(plaeyr.speed);\n";
        let (title, new) = &fixed(text, "sped;")[0];
        assert_eq!(title, "Change spelling to \"speed\"");
        assert!(new.contains("this.speed;"));
        assert_eq!(fixed(text, "plaeyr")[0].0, "Change spelling to \"player\"");
    }

    #[test]
    fn a_variable_that_is_not_declared_gets_its_let() {
        let text = "let one = 1;\nscore = 3;\nconsole.log(one);\n";
        let found = fixed(text, "score");
        let it = found.iter().find(|it| it.0 == "Declare \"score\" with let").unwrap();
        assert!(it.1.contains("\nlet score = 3;"));
    }

    #[test]
    fn an_import_is_only_added_when_it_is_certain() {
        let import = |text: &str| {
            let asked = question(text, text.len(), Ask::Import);
            match answer(&mut Checker::for_editing(), &asked) {
                Answer::Import(it) => it,
                _ => panic!(),
            }
        };
        assert_eq!(import("math.").as_deref(), Some("import \"ghost:math\";"));
        let boss = Some("import { Boss } from \"boss\";".to_owned());
        assert_eq!(import("let a = new Boss("), boss);
        assert_eq!(import("level.").as_deref(), Some("import { level } from \"boss\";"));
        assert_eq!(import("let math = 1;\nmath."), None, "it is something else here");
        assert_eq!(import("import \"ghost:math\";\nmath."), None);
        assert_eq!(import("Boss("), None, "it could be a method that is being written");
        assert_eq!(import("a.math."), None);
        assert_eq!(import("nothing."), None);
    }

    #[test]
    fn how_far_words_are_from_each_other() {
        assert_eq!(distance("speed", "speed"), 0);
        assert_eq!(distance("Speed", "speed"), 1);
        assert_eq!(distance("sped", "speed"), 2);
        assert_eq!(distance("plaeyr", "player"), 2);
    }
}
