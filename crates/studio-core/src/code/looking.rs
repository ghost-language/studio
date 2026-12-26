//! Looking for something in all the texts of a game.

use std::collections::BTreeMap;
use std::fs;
use std::ops::Range;
use std::path::Path;

use crate::code::Finder;
use crate::{File, Kind};

/// What is larger than this isn't a text that somebody has written.
const LARGEST: u64 = 2_000_000;
/// How much of a line is told before what was found, and after it.
const BEFORE: usize = 13;
const AFTER: usize = 160;

/// Something that was found in a file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Match {
    /// Where it is in the text.
    pub range: Range<usize>,
    /// The number of its line, from 1.
    pub line: usize,
    /// What is before it in the line.
    pub before: String,
    /// What was found, as far as it is in that line.
    pub words: String,
    /// What comes after it.
    pub after: String,
    /// Whether it is what was looked for. If not, it only might be.
    pub is_sure: bool,
}

/// What was found, by the paths of the files.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Looked {
    /// The files that it is in, in the order they were asked about.
    pub files: Vec<(String, Vec<Match>)>,
    /// Whether there is more of it.
    pub is_more: bool,
}

impl Looked {
    /// How many there are.
    pub fn count(&self) -> usize {
        self.files.iter().map(|it| it.1.len()).sum()
    }
}

/// Whether a file is one that is written by hand. Maps and tilesets have tools of their own, and
/// are full of numbers.
pub fn is_written(file: &File) -> bool {
    match file.kind {
        Kind::Code | Kind::Other => true,
        Kind::Data => !file.is_map() && !file.is_tiles() && !file.is_particles(),
        Kind::Picture | Kind::Sound => false,
    }
}

/// The text in a file, if there is one in it.
pub fn text_in(place: &Path) -> Option<String> {
    if fs::metadata(place).ok()?.len() > LARGEST {
        return None;
    }
    fs::read_to_string(place).ok().filter(|it| !it.contains('\0'))
}

/// Looks through files, by their paths in a folder. `texts` are those that say something else in
/// the editor than on the disk. It ends once it has found `most`.
pub fn look_through(
    folder: &Path,
    paths: &[String],
    texts: &BTreeMap<String, String>,
    finder: &Finder,
    most: usize,
) -> Looked {
    let mut looked = Looked::default();
    let mut left = most;
    for path in paths {
        let read;
        let text = match texts.get(path) {
            Some(text) => text,
            None => match text_in(&folder.join(path)) {
                Some(text) => {
                    read = text;
                    &read
                }
                None => continue,
            },
        };
        let mut found = finder.all(text, None);
        if found.len() > left {
            found.truncate(left);
            looked.is_more = true;
        }
        left -= found.len();
        if !found.is_empty() {
            looked.files.push((path.clone(), matches(text, found)));
        }
        if looked.is_more {
            break;
        }
    }
    looked
}

pub(super) fn matches(text: &str, found: Vec<Range<usize>>) -> Vec<Match> {
    let (mut line, mut counted) = (1, 0);
    let one = |range: Range<usize>| {
        line += text[counted..range.start].matches('\n').count();
        counted = range.start;
        let start = text[..range.start].rfind('\n').map_or(0, |at| at + 1);
        let end = text[range.start..].find('\n').map_or(text.len(), |at| range.start + at);
        let before = text[start..range.start].trim_start();
        let far = before.char_indices().rev().nth(BEFORE).map(|it| it.0);
        let before = match far {
            Some(at) => {
                // A word that is only half there is left out, if something is left then.
                let near = &before[at..];
                let word = near.find(' ').map(|it| &near[it + 1..]);
                format!("…{}", word.filter(|it| !it.trim().is_empty()).unwrap_or(near))
            }
            None => before.to_owned(),
        };
        let short = |it: &str| it.trim_end_matches('\r').chars().take(AFTER).collect::<String>();
        let stop = range.end.min(end);
        Match {
            line,
            before: before.replace('\t', " "),
            words: short(&text[range.start..stop]),
            after: short(&text[stop..end]).replace('\t', " "),
            range,
            is_sure: true,
        }
    };
    found.into_iter().map(one).collect()
}

/// A text with something else in the place of what was found: of all of it, or of one that is
/// told by its number. Answers how many that were as well.
pub fn replaced(
    text: &str,
    finder: &Finder,
    with: &str,
    only: Option<usize>,
) -> Option<(String, usize)> {
    let found = finder.all(text, None);
    let those: Vec<Range<usize>> = match only {
        Some(at) => vec![found.get(at)?.clone()],
        None => found,
    };
    let mut made = String::with_capacity(text.len());
    let mut at = 0;
    for range in &those {
        made += &text[at..range.start];
        made += &finder.instead(text, range, with);
        at = range.end;
    }
    made += &text[at..];
    (!those.is_empty()).then_some((made, those.len()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::code::Search;

    fn finder(words: &str) -> Finder {
        Search { words: words.to_owned(), ..Search::default() }.finder().unwrap().unwrap()
    }

    #[test]
    fn every_text_is_looked_through() {
        let folder = std::env::temp_dir().join(format!("lumen-looking-{}", std::process::id()));
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join("a.gs"), "let hero = 1;\n\tprint(hero);\n").unwrap();
        fs::write(folder.join("b.gs"), "nothing").unwrap();
        fs::write(folder.join("c.bin"), b"hero\0").unwrap();
        fs::write(folder.join("d.md"), "Old").unwrap();
        let paths = ["a.gs", "b.gs", "c.bin", "d.md", "gone.gs"].map(str::to_owned);
        // What is typed and not saved counts, and not what is on the disk.
        let long = format!("{} Hero", "word ".repeat(20));
        let texts = BTreeMap::from([("d.md".to_owned(), long)]);
        let looked = look_through(&folder, &paths, &texts, &finder("hero"), 100);
        let told = |it: &Match| format!("{}: {}[{}]{}", it.line, it.before, it.words, it.after);
        let told: Vec<_> = looked
            .files
            .iter()
            .map(|(path, all)| (path.as_str(), all.iter().map(told).collect::<Vec<_>>()))
            .collect();
        assert_eq!(
            told,
            [
                ("a.gs", vec!["1: let [hero] = 1;".to_owned(), "2: print([hero]);".to_owned()]),
                ("d.md", vec!["1: …word word  [Hero]".to_owned()]),
            ]
        );
        assert!(!looked.is_more);
        let few = look_through(&folder, &paths, &texts, &finder("hero"), 1);
        assert_eq!((few.count(), few.is_more), (1, true));
        fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn all_of_them_are_replaced_or_one() {
        let text = "a hero, a Hero\nhero";
        let with = |only| replaced(text, &finder("hero"), "slime", only);
        assert_eq!(with(None), Some(("a slime, a slime\nslime".to_owned(), 3)));
        assert_eq!(with(Some(1)), Some(("a hero, a slime\nhero".to_owned(), 1)));
        assert_eq!(with(Some(3)), None);
        assert_eq!(replaced("nobody", &finder("hero"), "slime", None), None);
    }

    #[test]
    fn what_has_a_tool_of_its_own_is_left_out() {
        let is = |path: &str| {
            let file = File { path: path.to_owned(), kind: Kind::of(path), size: 0, changed: None };
            is_written(&file)
        };
        assert!(["a.gs", "a.json", "README.md", "a.wgsl", "LICENSE"].iter().all(|it| is(it)));
        assert!(
            !["a.png", "a.map", "a.tiles", "a.particles", "a.song", "a.wav"]
                .iter()
                .any(|it| is(it))
        );
    }
}
