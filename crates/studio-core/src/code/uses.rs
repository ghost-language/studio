//! Every place in a game that uses a name, and writing another name in all of them.
//!
//! What a name means is asked of Ghost at each place where it is written, so two things that
//! are called the same are never taken for one. Where Ghost can't tell what something is a part
//! of, as in `function push(it) { it.speed = 1; }`, a use is one that only might be.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;
use std::path::Path;

use ghost_lang::names::Names;
use ghost_lang::scanner::Scanner;
use ghost_lang::source::Sources;
use ghost_lang::token::TokenKind;
use ghost_lang::{Checker, Meaning, Sort};

use super::looking::{Looked, matches};
use super::{Change, changed};

/// The programs of a game, by their paths.
pub type Programs = BTreeMap<String, String>;

/// A place, and the bytes in it.
type Place = (String, Range<usize>);

/// One place that uses a name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Use {
    /// The file.
    pub path: String,
    /// The name in it.
    pub range: Range<usize>,
    /// Whether it stands for a key and a variable at once, as in `{ size }`.
    is_short: bool,
}

/// Everything that is known of a name and where it is used.
#[derive(Clone, Debug, PartialEq)]
pub struct Uses {
    /// The name.
    pub name: String,
    /// What it is.
    pub sort: Sort,
    /// Where it is used, and where it is declared, in the order of the files.
    pub sure: Vec<Use>,
    /// Where something is used that has the same name, and might be the same.
    pub maybe: Vec<Use>,
    /// Why it can't get another name.
    pub why_not: Option<String>,
    targets: Targets,
}

/// What is meant.
#[derive(Clone, Debug, PartialEq)]
enum Targets {
    /// What is declared in these places: more than one if a class has its own of a method.
    Declared(BTreeSet<(String, usize)>),
    /// Another name that one file has for something that it imports.
    Alias(Place),
    /// Something that comes with Ghost or Lumen, and what it is a part of.
    Outside(String),
}

impl Uses {
    /// How many files it is used in, for sure.
    pub fn files(&self) -> usize {
        self.sure.iter().map(|it| &it.path).collect::<BTreeSet<_>>().len()
    }

    /// Every use with the line it is in, those that only might be one too.
    pub fn looked(&self, programs: &Programs) -> Looked {
        let mut places: BTreeMap<&str, Vec<(Range<usize>, bool)>> = BTreeMap::new();
        let maybe = self.maybe.iter().map(|it| (it, false));
        for (it, is_sure) in self.sure.iter().map(|it| (it, true)).chain(maybe) {
            places.entry(&it.path).or_default().push((it.range.clone(), is_sure));
        }
        let of_file = |(path, mut places): (&str, Vec<(Range<usize>, bool)>)| {
            places.sort_by_key(|it| it.0.start);
            let ranges = places.iter().map(|it| it.0.clone()).collect();
            let mut found = matches(&programs[path], ranges);
            found.iter_mut().zip(places).for_each(|(it, (_, is_sure))| it.is_sure = is_sure);
            (path.to_owned(), found)
        };
        Looked { files: places.into_iter().map(of_file).collect(), is_more: false }
    }
}

/// How a name is written.
#[derive(Clone, Debug)]
struct Written {
    range: Range<usize>,
    text: String,
    /// It follows a dot.
    is_part: bool,
    /// It is before a colon in braces, so it could be a key.
    is_key: bool,
    is_short: bool,
    /// The class that it is in, if it follows `super.`.
    super_in: Option<String>,
}

/// What a brace is of.
#[derive(Clone, Copy, PartialEq)]
enum Brace {
    /// Of a map, a pattern or a block.
    Plain,
    /// Of an import, a class or an enum, whose names stand for themselves.
    Names,
    /// Any other bracket.
    Other,
}

/// Every name in a program, whatever it means.
fn names_in(program: &str) -> Vec<Written> {
    use TokenKind::*;
    let mut sources = Sources::default();
    let source = sources.add("", program);
    let skipped = program.len() - sources.text(source).len();
    let mut names = Names::default();
    let mut scanner = Scanner::new(&sources, source, &mut names);
    let mut tokens = Vec::new();
    loop {
        let token = scanner.token();
        if token.kind == EndOfFile {
            break;
        }
        let range = token.span.start as usize + skipped..token.span.end as usize + skipped;
        tokens.push((token.kind, range));
    }
    let (mut braces, mut found) = (Vec::new(), Vec::new());
    // Whether the next brace holds plain names.
    let mut is_names = false;
    let mut class = None;
    for (at, (kind, range)) in tokens.iter().enumerate() {
        let before = at.checked_sub(1).map(|it| tokens[it].0);
        let after = tokens.get(at + 1).map(|it| it.0);
        match kind {
            Import | Export | Class | Trait => is_names = true,
            Semicolon | Function | Let | Const => is_names = false,
            LeftBrace => {
                let brace = if is_names { Brace::Names } else { Brace::Plain };
                braces.push(brace);
                is_names = false;
            }
            LeftParen | LeftBracket => braces.push(Brace::Other),
            RightBrace | RightParen | RightBracket => drop(braces.pop()),
            Name => {
                let text = &program[range.clone()];
                if matches!(text, "enum" | "interface") && after == Some(Name) {
                    is_names = true;
                    continue;
                }
                if before == Some(Class) {
                    class = Some(text.to_owned());
                }
                let is_super = at.checked_sub(2).is_some_and(|it| tokens[it].0 == Super);
                let begins = matches!(before, Some(LeftBrace | Comma));
                let is_in = begins && braces.last() == Some(&Brace::Plain);
                found.push(Written {
                    range: range.clone(),
                    text: text.to_owned(),
                    is_part: matches!(before, Some(Dot | QuestionDot)),
                    is_key: is_in && after == Some(Colon),
                    is_short: is_in && matches!(after, Some(Comma | RightBrace | Equal)),
                    super_in: class.clone().filter(|_| is_super && before == Some(Dot)),
                });
            }
            _ => {}
        }
    }
    found
}

/// Which classes each class extends, uses or implements, by their names.
fn parents(programs: &Programs) -> BTreeMap<String, BTreeSet<String>> {
    let mut all: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for text in programs.values() {
        let mut class = None;
        let mut takes = false;
        for word in words_of(text) {
            match word.as_str() {
                "class" | "trait" | "interface" => (class, takes) = (None, true),
                "extends" | "implements" | "use" => takes = class.is_some(),
                "{" | ";" => takes = false,
                "," => {}
                name if takes => match &class {
                    None => (class, takes) = (Some(name.to_owned()), false),
                    Some(class) => drop(all.entry(class.clone()).or_default().insert(word)),
                },
                _ => {}
            }
        }
    }
    all
}

/// The names of a program, with the words and marks that say how classes are related.
fn words_of(program: &str) -> Vec<String> {
    let mut sources = Sources::default();
    let source = sources.add("", program);
    let skipped = program.len() - sources.text(source).len();
    let mut names = Names::default();
    let mut scanner = Scanner::new(&sources, source, &mut names);
    let mut words = Vec::new();
    loop {
        let token = scanner.token();
        if token.kind == TokenKind::EndOfFile {
            return words;
        }
        let range = token.span.start as usize + skipped..token.span.end as usize + skipped;
        if !matches!(token.kind, TokenKind::String | TokenKind::TemplateText) {
            words.push(program[range].to_owned());
        }
    }
}

/// Whether one class is somewhere above another.
fn is_above(parents: &BTreeMap<String, BTreeSet<String>>, above: &str, below: &str) -> bool {
    let (mut left, mut seen) = (vec![below], BTreeSet::new());
    while let Some(class) = left.pop() {
        for parent in parents.get(class).into_iter().flatten() {
            if parent == above {
                return true;
            }
            if seen.insert(parent) {
                left.push(parent);
            }
        }
    }
    false
}

fn is_member(sort: Sort) -> bool {
    matches!(sort, Sort::Field | Sort::Method | Sort::Case)
}

/// What Ghost says of the name at a place.
fn about(checker: &mut Checker, programs: &Programs, path: &str, at: usize) -> Option<Meaning> {
    programs.iter().for_each(|(other, text)| checker.lend_text(other, text));
    for other in programs.keys().filter(|it| *it != path) {
        // It isn't read from the disk, so this can't fail.
        _ = checker.add_file(other);
    }
    checker.about(path, programs.get(path)?, at)
}

/// The same, for a name that was found. A key of a map is declared where it is.
fn about_written(
    checker: &mut Checker,
    programs: &Programs,
    path: &str,
    it: &Written,
) -> Option<Meaning> {
    let meaning = about(checker, programs, path, it.range.start);
    if !it.is_key {
        return meaning;
    }
    let is_own = |it: &Meaning, range: &Range<usize>| {
        it.at.as_ref().is_some_and(|at| at.0 == path && at.1.start == range.start)
    };
    // Ghost takes it for a variable with that name.
    meaning.filter(|meaning| is_own(meaning, &it.range)).or_else(|| {
        Some(Meaning {
            name: it.text.clone(),
            sort: Sort::Field,
            at: Some((path.to_owned(), it.range.clone())),
            ..Meaning::default()
        })
    })
}

/// Finds every use of the name at a place. It says why, if there is none that could be found.
pub fn uses(
    checker: &mut Checker,
    programs: &Programs,
    path: &str,
    at: usize,
) -> Result<Uses, String> {
    const NOTHING: &str = "there is no symbol here to rename";
    let all: Vec<(&String, Vec<Written>)> =
        programs.iter().map(|(path, text)| (path, names_in(text))).collect();
    let here = all.iter().find(|it| it.0 == path).map_or(&[][..], |it| &it.1);
    let here = here.iter().find(|it| it.range.start <= at && at <= it.range.end).ok_or(NOTHING)?;
    let name = here.text.clone();
    let meaning = about_written(checker, programs, path, here).filter(|it| !it.is_guess);
    let mut meaning = meaning.ok_or(NOTHING)?;
    let declared = meaning.at.clone().filter(|(file, _)| programs.contains_key(file));
    let mut why_not = None;
    let mut targets = match declared {
        None => {
            let of = if meaning.of.is_empty() { "Ghost".to_owned() } else { meaning.of.clone() };
            why_not = Some(format!("`{name}` is a part of {of}"));
            Targets::Outside(of)
        }
        Some((file, range)) if programs[&file].get(range.clone()) != Some(&name) => {
            Targets::Alias((file, range))
        }
        Some((file, range)) => Targets::Declared([(file, range.start)].into()),
    };
    // `{ size }` is asked about as the variable, and `it.size` can lead to the same place.
    if here.is_short && is_member(meaning.sort) && !here.is_part {
        meaning.sort = Sort::Variable;
    }
    if name == "constructor" && meaning.sort == Sort::Method {
        why_not = Some("a constructor can't be renamed".to_owned());
    }
    // Only what follows a dot, and what is declared, can be one of these.
    let is_member = is_member(meaning.sort);
    let mut found: Vec<(&String, &Written, Option<Meaning>)> = Vec::new();
    for (file, names) in &all {
        if matches!(targets, Targets::Alias(_)) && *file != path {
            continue;
        }
        for it in names.iter().filter(|it| it.text == name) {
            found.push((file, it, about_written(checker, programs, file, it)));
        }
    }
    let mut classes = BTreeSet::from([meaning.of.clone()]);
    if is_member && let Targets::Declared(places) = &mut targets {
        // The same method in a class above or below is the same to whoever calls it.
        let parents = parents(programs);
        loop {
            let before = places.len();
            for (_, _, it) in &found {
                let Some(it) = it.as_ref().filter(|it| self::is_member(it.sort)) else { continue };
                let is_related = |class: &String| {
                    is_above(&parents, class, &it.of) || is_above(&parents, &it.of, class)
                };
                if let Some((file, range)) = &it.at
                    && !it.of.is_empty()
                    && classes.iter().any(is_related)
                {
                    places.insert((file.clone(), range.start));
                    classes.insert(it.of.clone());
                }
            }
            if places.len() == before {
                break;
            }
        }
    }
    let (mut sure, mut maybe) = (Vec::new(), Vec::new());
    for (file, written, it) in found {
        let place =
            || Use { path: file.clone(), range: written.range.clone(), is_short: written.is_short };
        match it {
            Some(it) if !it.is_guess => {
                // A variable that is put in a map under its own name can be asked about as both.
                let is_own =
                    written.is_short && is_member && targets.has_place(file, written.range.start);
                if targets.is(&it) || is_own {
                    sure.push(place());
                }
            }
            // Ghost has no answer after `super`.
            _ if is_member && written.super_in.as_ref().is_some_and(|it| classes.contains(it)) => {
                sure.push(place());
            }
            _ if is_member && (written.is_part || written.is_key) => maybe.push(place()),
            _ => {}
        }
    }
    if let Targets::Alias(_) = &targets {
        // Without `as`, a file is called what its path ends with.
        let text = &programs[path];
        let is_named = sure.iter().any(|it| {
            let before = text[..it.range.start].trim_end();
            before.ends_with(" as") || before.ends_with("import")
        });
        if !is_named {
            why_not = Some(format!("`{name}` is named after its file. Rename the file instead"));
        }
    }
    Ok(Uses { name, sort: meaning.sort, sure, maybe, why_not, targets })
}

impl Targets {
    fn has_place(&self, file: &str, at: usize) -> bool {
        matches!(self, Targets::Declared(all) if all.contains(&(file.to_owned(), at)))
    }

    fn is(&self, meaning: &Meaning) -> bool {
        match (self, &meaning.at) {
            (Targets::Declared(_), Some((file, range))) => self.has_place(file, range.start),
            (Targets::Alias(place), Some(at)) => place == at,
            (Targets::Outside(of), None) => {
                *of == meaning.of || meaning.of.is_empty() && of == "Ghost"
            }
            _ => false,
        }
    }
}

/// Why something can't be called that, whatever else there is.
pub fn why_no_name(name: &str) -> Option<String> {
    let is_name = |it: &[Written]| matches!(it, [one] if one.range == (0..name.len()));
    if name.is_empty() {
        return Some("enter a name".to_owned());
    }
    let begins = name.starts_with(|it: char| it.is_alphabetic() || it == '_');
    if !begins || !name.chars().all(|it| it.is_alphanumeric() || it == '_') {
        return Some(
            "a name can only contain letters, digits and `_`, and can't start with a digit"
                .to_owned(),
        );
    }
    (!is_name(&names_in(name))).then(|| format!("`{name}` is a reserved word"))
}

/// What each file says once something has another name, or why it can't get that. `with_maybe`
/// renames what only might be the same as well, and `prepare` adds what programs can import.
pub fn renamed(
    checker: &mut Checker,
    programs: &Programs,
    uses: &Uses,
    name: &str,
    with_maybe: bool,
    prepare: impl Fn(&mut Checker),
) -> Result<Programs, String> {
    if let Some(why) = uses.why_not.clone().or_else(|| why_no_name(name)) {
        return Err(why);
    }
    if name == uses.name {
        return Ok(Programs::new());
    }
    let mut changes: BTreeMap<&str, Vec<Change>> = BTreeMap::new();
    // Where each use is afterwards, and whether that is sure.
    let mut after: BTreeMap<&str, Vec<(usize, bool)>> = BTreeMap::new();
    let maybe = uses.maybe.iter().filter(|_| with_maybe).map(|it| (it, false));
    let mut all: Vec<(&Use, bool)> = uses.sure.iter().map(|it| (it, true)).chain(maybe).collect();
    all.sort_by_key(|it| (&it.0.path, it.0.range.start));
    let is_member = is_member(uses.sort);
    for (it, is_sure) in all {
        let old = &uses.name;
        let (text, skipped) = match (it.is_short, is_member) {
            (false, _) => (name.to_owned(), 0),
            (true, true) => (format!("{name}: {old}"), 0),
            (true, false) => (format!("{old}: {name}"), old.len() + 2),
        };
        let changes = changes.entry(&it.path).or_default();
        let moved = |it: &Change| it.text.len() as isize - it.range.len() as isize;
        let by: isize = changes.iter().map(moved).sum();
        let at = it.range.start.saturating_add_signed(by) + skipped;
        after.entry(&it.path).or_default().push((at, is_sure));
        changes.push(Change { range: it.range.clone(), text });
    }
    let made: Programs = changes
        .iter()
        .map(|(path, changes)| ((*path).to_owned(), changed(&programs[*path], changes)))
        .collect();
    let mut whole = programs.clone();
    whole.extend(made.clone());
    // Every use has to mean the same as before, and nothing else may mean it by now.
    let taken = |path: &str, at: usize| {
        let line = whole[path][..at].matches('\n').count() + 1;
        format!("`{name}` already exists at line {line} of `{path}`")
    };
    let targets = moved_targets(uses, &changes);
    for (path, text) in &whole {
        let places = after.get(path.as_str()).map_or(&[][..], |it| it);
        for it in names_in(text).iter().filter(|it| it.text == name) {
            let own = places.iter().find(|place| place.0 == it.range.start);
            if own.is_some_and(|it| !it.1) {
                continue;
            }
            let meaning = about_written(checker, &whole, path, it).filter(|it| !it.is_guess);
            let is_it = meaning.is_some_and(|it| targets.is(&it));
            // The key of a map that is short for a variable is asked about as that.
            let is_known = !it.is_short && it.super_in.is_none() || own.is_none();
            if is_known && is_it != own.is_some() {
                return Err(taken(path, it.range.start));
            }
        }
    }
    // Two things in one place can't be called the same, whether or not anything uses them.
    let faults = |programs: &Programs| {
        let found = super::check(Path::new(""), &[], programs, &prepare);
        found.into_iter().flat_map(|it| it.1).map(|it| it.said).collect::<Vec<String>>()
    };
    let mut before = faults(programs);
    for fault in faults(&whole) {
        match before.iter().position(|it| *it == fault || *it == fault.replace(name, &uses.name)) {
            Some(at) => drop(before.swap_remove(at)),
            None => return Err(fault),
        }
    }
    Ok(made)
}

/// Where what is meant is declared after some changes.
fn moved_targets(uses: &Uses, changes: &BTreeMap<&str, Vec<Change>>) -> Targets {
    let is_member = is_member(uses.sort);
    let moved = |file: &str, at: usize| {
        let changes = changes.get(file).map_or(&[][..], |it| it);
        let before = changes.iter().filter(|it| it.range.start < at);
        let by: isize = before.map(|it| it.text.len() as isize - it.range.len() as isize).sum();
        // `{ size }` becomes `{ size: other }`, where the variable is the second.
        let is_at = |it: &&Use| it.path == file && it.range.start == at && it.is_short;
        let is_short = !is_member && uses.sure.iter().any(|it| is_at(&it));
        let skipped = if is_short { uses.name.len() + 2 } else { 0 };
        at.saturating_add_signed(by) + skipped
    };
    match &uses.targets {
        Targets::Declared(all) => {
            let all = all.iter().map(|(file, at)| (file.clone(), moved(file, *at)));
            Targets::Declared(all.collect())
        }
        Targets::Alias((file, range)) => {
            let start = moved(file, range.start);
            Targets::Alias((file.clone(), start..start + range.len()))
        }
        Targets::Outside(of) => Targets::Outside(of.clone()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PLAYER: &str = "export const SPEED = 90;
export class Player {
  speed = SPEED;
  constructor(size) { this.speed = size; }
  walk(d) { this.speed += d; return this.walk(1); }
}
";
    const MAIN: &str = "import { Player, SPEED as FAST } from \"player\";
let size = 3;
let point = { size: 1, x: 2 };
let { x, size: other } = point;
let short = { x };
function grow(size, by = size) { let x = size + by; return x; }
let ada = new Player(size);
ada.speed = 3;
ada?.walk(x);
for (let thing in [ada]) { thing.speed += FAST; thing.walk(1); }
let text = `${x} ${size}`;
function push(it) { it.speed = 1; it.walk(2); }
class Fast extends Player { walk(d) { super.walk(d); this.speed = 2; } }
class Other { speed = 1; walk() {} }
new Other().walk();
new Fast().walk(point.size);
";

    fn programs(main: &str) -> Programs {
        let all = [("main.gs", main), ("player.gs", PLAYER)];
        all.map(|(path, text)| (path.to_owned(), text.to_owned())).into()
    }

    /// Renames what is at the `|`-th place that has these words in `main.gs`, and answers both files.
    fn rename(main: &str, at: &str, name: &str, with_maybe: bool) -> Result<[String; 2], String> {
        let mut checker = Checker::for_editing();
        let place = at.find('|').unwrap();
        let place = main.find(&at.replace('|', "")).unwrap() + place;
        let mut all = programs(main);
        let found = uses(&mut checker, &all, "main.gs", place)?;
        let made = renamed(&mut checker, &all, &found, name, with_maybe, |_| {})?;
        all.extend(made);
        Ok([all["main.gs"].clone(), all["player.gs"].clone()])
    }

    fn lines(text: &str, before: &str) -> Vec<String> {
        let both = text.lines().zip(before.lines());
        both.filter(|it| it.0 != it.1).map(|it| it.0.to_owned()).collect()
    }

    #[test]
    fn a_variable_is_told_from_others_with_its_name() {
        let [main, player] = rename(MAIN, "let |size", "width", true).unwrap();
        assert_eq!(player, PLAYER);
        assert_eq!(
            lines(&main, MAIN),
            ["let width = 3;", "let ada = new Player(width);", "let text = `${x} ${width}`;"]
        );
        let [main, _] = rename(MAIN, "grow(|size", "width", true).unwrap();
        let line = "function grow(width, by = width) { let x = width + by; return x; }";
        assert_eq!(lines(&main, MAIN), [line]);
    }

    #[test]
    fn two_things_in_one_place_are_never_called_the_same() {
        let two = "class A { size = 1; walk() { return this.size; } }\nlet b = 1;\nlet c = 2;\n";
        for (at, name) in [("|size", "walk"), ("let |c", "b"), ("|walk", "size")] {
            let why = rename(two, at, name, false).unwrap_err();
            assert!(why.starts_with(&format!("{name} is already declared")), "{why}");
        }
    }

    #[test]
    fn the_first_field_of_a_class_is_no_key() {
        let main = "class Camera {\n  x = 0;\n  y: number;\n  move() { this.x = this.y; }\n}\n";
        let [main, _] = rename(main, "|x = 0", "left", false).unwrap();
        assert!(main.contains("  left = 0;") && main.contains("this.left = this.y"), "{main}");
        let main = "class Box { size: number; grow() { this.size += 1; } }\nlet size = 1;\n";
        let [main, _] = rename(main, "{ |size", "side", false).unwrap();
        let line = "class Box { side: number; grow() { this.side += 1; } }\nlet size = 1;\n";
        assert_eq!(main, line);
    }

    #[test]
    fn what_is_short_for_a_key_and_a_variable_keeps_the_other() {
        let [main, _] = rename(MAIN, "{ |x, size", "left", true).unwrap();
        assert_eq!(
            lines(&main, MAIN),
            [
                "let { x: left, size: other } = point;",
                "let short = { x: left };",
                "ada?.walk(left);",
                "let text = `${left} ${size}`;",
            ]
        );
    }

    #[test]
    fn a_member_is_renamed_in_every_file_and_in_what_extends_its_class() {
        let [main, player] = rename(MAIN, "ada?.|walk", "go", false).unwrap();
        assert_eq!(
            lines(&main, MAIN),
            [
                "ada?.go(x);",
                "for (let thing in [ada]) { thing.speed += FAST; thing.go(1); }",
                "class Fast extends Player { go(d) { super.go(d); this.speed = 2; } }",
                "new Fast().go(point.size);",
            ]
        );
        assert_eq!(lines(&player, PLAYER), ["  go(d) { this.speed += d; return this.go(1); }"]);
        let [main, _] = rename(MAIN, "ada?.|walk", "go", true).unwrap();
        assert!(main.contains("it.speed = 1; it.go(2);"));
        assert!(main.contains("class Other { speed = 1; walk() {} }"));
    }

    #[test]
    fn an_import_can_have_a_name_of_its_own() {
        let [main, player] = rename(MAIN, "as |FAST", "QUICK", true).unwrap();
        assert_eq!(player, PLAYER);
        assert!(main.contains("SPEED as QUICK }") && main.contains("+= QUICK;"));
        let [main, player] = rename(MAIN, "|SPEED as", "PACE", true).unwrap();
        assert!(main.contains("PACE as FAST }") && main.contains("+= FAST;"));
        assert!(player.contains("const PACE = 90;") && player.contains("speed = PACE;"));
        let [main, player] = rename(MAIN, "new |Player(", "Hero", true).unwrap();
        assert!(main.contains("import { Hero,") && main.contains("extends Hero {"));
        assert!(player.contains("export class Hero {"));
    }

    #[test]
    fn a_name_that_means_something_else_is_refused() {
        let why = |at: &str, name: &str| rename(MAIN, at, name, true).unwrap_err();
        assert_eq!(why("let |size", "x"), "`x` already exists at line 5 of `main.gs`");
        assert!(why("ada.|speed", "walk").contains("already"));
        assert_eq!(why("let |size", "class"), "`class` is a reserved word");
        assert_eq!(
            why("let |size", "2x"),
            "a name can only contain letters, digits and `_`, and can't start with a digit"
        );
        assert_eq!(why("let |size", ""), "enter a name");
        let own = "class A { constructor() {} }\nimport \"ghost:math\";\nmath.floor(1.5);\n// it\n";
        let why = |at: &str| rename(own, at, "other", true).unwrap_err();
        assert_eq!(why("|constructor"), "a constructor can't be renamed");
        assert!(why("math.|floor").starts_with("`floor` is a part of "));
        assert_eq!(why("// |it"), "there is no symbol here to rename");
    }

    #[test]
    fn a_variable_that_would_hide_another_is_refused() {
        let main = "let a = 1;\nfunction f(b) { return a + b; }\n";
        let why = rename(main, "let |a", "b", true).unwrap_err();
        assert!(why.starts_with("`b` already exists"), "{why}");
        let why = rename(main, "f(|b", "a", true).unwrap_err();
        assert!(why.starts_with("`a` already exists"), "{why}");
    }
}
