//! What a game prints, with the colours it asks a terminal for, and with each report of Ghost's
//! taken apart, so that it can be drawn as well as Ghost draws it.

use std::collections::VecDeque;
use std::ops::Range;

/// The most lines and reports that are kept.
pub const MOST_LINES: usize = 5_000;
/// The most lines that one report can have.
const LONGEST_REPORT: usize = 400;

/// The colours that every terminal has, but for black and white, which are the paper's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hue {
    /// Red.
    Red,
    /// Green.
    Green,
    /// Yellow.
    Yellow,
    /// Blue.
    Blue,
    /// Purple.
    Purple,
    /// Cyan.
    Cyan,
}

/// How a piece of a line is to look.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Paint {
    /// Its colour, if it isn't that of the rest.
    pub hue: Option<Hue>,
    /// Whether the letters are bold.
    pub is_bold: bool,
    /// Whether it steps back.
    pub is_dim: bool,
    /// Whether the colour is behind the letters.
    pub is_filled: bool,
}

const fn hue(hue: Hue) -> Paint {
    Paint { hue: Some(hue), is_bold: false, is_dim: false, is_filled: false }
}

const DIM: Paint = Paint { hue: None, is_bold: false, is_dim: true, is_filled: false };
const ADVICE: Paint = Paint { is_bold: true, ..hue(Hue::Green) };
const CULPRIT: Paint = Paint { is_bold: true, ..hue(Hue::Red) };

/// Some words, and the pieces of them that look different.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Painted {
    /// All of the words.
    pub words: String,
    /// In order, and none that looks like the rest.
    pub parts: Vec<(Range<usize>, Paint)>,
}

impl Painted {
    /// Reads a line with the codes that a terminal understands.
    pub fn read(line: &str) -> Painted {
        let mut out = Painted::default();
        let mut paint = Paint::default();
        let mut letters = line.chars().peekable();
        while let Some(letter) = letters.next() {
            match letter {
                '\t' => out.push("    ", paint),
                '\u{1b}' if letters.next_if_eq(&'[').is_some() => {
                    let mut numbers = String::new();
                    // The code ends with the first letter.
                    for letter in letters.by_ref() {
                        match letter {
                            'm' => paint = painted_by(paint, &numbers),
                            '@'..='~' => {}
                            _ => {
                                numbers.push(letter);
                                continue;
                            }
                        }
                        break;
                    }
                }
                letter if letter.is_control() => {}
                letter => out.push(letter.encode_utf8(&mut [0; 4]), paint),
            }
        }
        out
    }

    fn push(&mut self, words: &str, paint: Paint) {
        let start = self.words.len();
        self.words.push_str(words);
        // A blank has nothing to paint, but for what is behind it.
        if words == " " && !paint.is_filled {
            return;
        }
        let end = self.words.len();
        match self.parts.last_mut() {
            // Ghost paints a sentence word by word.
            Some((range, last))
                if *last == paint && self.words[range.end..start].trim().is_empty() =>
            {
                range.end = end;
            }
            _ if paint == Paint::default() => {}
            _ => self.parts.push((start..end, paint)),
        }
    }

    /// Some of it.
    fn slice(&self, range: Range<usize>) -> Painted {
        let parts = self.parts.iter().filter_map(|(part, paint)| {
            let (start, end) = (part.start.max(range.start), part.end.min(range.end));
            (start < end).then(|| (start - range.start..end - range.start, *paint))
        });
        Painted { words: self.words[range.clone()].to_owned(), parts: parts.collect() }
    }

    fn trimmed(&self) -> Painted {
        let end = self.words.trim_end().len();
        let start = end - self.words[..end].trim_start().len();
        self.slice(start..end)
    }

    /// Goes on after it, as a sentence does on the next line.
    fn go_on(&mut self, more: &Painted) {
        if !self.words.is_empty() {
            self.words.push(' ');
        }
        let start = self.words.len();
        self.words.push_str(&more.words);
        self.parts.extend(
            more.parts.iter().map(|(at, paint)| (at.start + start..at.end + start, *paint)),
        );
    }

    /// The first piece, if there is nothing but blanks before it.
    fn first(&self) -> Option<(Range<usize>, Paint)> {
        let (range, paint) = self.parts.first()?;
        self.words[..range.start].trim().is_empty().then(|| (range.clone(), *paint))
    }

    /// Whether all of it that is to be seen looks so.
    fn is_all(&self, paint: Paint) -> bool {
        let mut at = 0;
        !self.is_blank()
            && self.parts.iter().all(|(range, it)| {
                let is_blank = self.words[at..range.start].trim().is_empty();
                at = range.end;
                is_blank && *it == paint
            })
            && self.words[at..].trim().is_empty()
    }

    fn is_blank(&self) -> bool {
        self.words.trim().is_empty()
    }
}

fn painted_by(mut paint: Paint, numbers: &str) -> Paint {
    let mut numbers = numbers.split([';', ':']).map(|it| it.parse().unwrap_or(0));
    while let Some(number) = numbers.next() {
        match number {
            0 => paint = Paint::default(),
            1 => paint.is_bold = true,
            2 => paint.is_dim = true,
            7 => paint.is_filled = true,
            22 => (paint.is_bold, paint.is_dim) = (false, false),
            27 => paint.is_filled = false,
            // Any other colour is said with more numbers. It is left out.
            38 | 48 => {
                let more = if numbers.next() == Some(5) { 1 } else { 3 };
                numbers.by_ref().take(more).for_each(drop);
            }
            30..=39 | 90..=97 => {
                paint.hue = match number % 10 {
                    1 => Some(Hue::Red),
                    2 => Some(Hue::Green),
                    3 => Some(Hue::Yellow),
                    4 => Some(Hue::Blue),
                    5 => Some(Hue::Purple),
                    6 => Some(Hue::Cyan),
                    _ => None,
                }
            }
            _ => {}
        }
    }
    paint
}

/// A line that a game printed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Said {
    /// The line, without what ends it.
    pub line: Painted,
    /// Whether it was printed as an error.
    pub is_error: bool,
}

impl Said {
    /// Reads a line.
    pub fn read(line: &str, is_error: bool) -> Said {
        Said { line: Painted::read(line), is_error }
    }
}

/// A place in a program that a line speaks of.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Place {
    /// Where it stands in the line.
    pub words: Range<usize>,
    /// The file, with `/` between the parts of its path.
    pub path: String,
    /// The line of that file, from 1.
    pub line: usize,
}

/// Finds a place in a line of a plain report, such as ` --> scenes/boss.gs:12:5`.
pub fn place_in(line: &str) -> Option<Place> {
    let end = line.find(".gs:")? + 3;
    // What says where a call was made has more before it than an arrow.
    let before = [" --> ", " at "].iter().filter_map(|it| Some(line[..end].rfind(it)? + it.len()));
    place_at(line, before.max()?)
}

/// Reads the place that starts there.
fn place_at(line: &str, start: usize) -> Option<Place> {
    let end = start + line[start..].find(".gs:")? + 3;
    let numbers = &line[end + 1..];
    let length =
        numbers.find(|it: char| !it.is_ascii_digit() && it != ':').unwrap_or(numbers.len());
    let line_number = numbers[..length].split(':').next()?.parse().ok().filter(|&at| at > 0)?;
    Some(Place {
        words: start..end + 1 + numbers[..length].trim_end_matches(':').len(),
        path: line[start..end].replace('\\', "/"),
        line: line_number,
    })
}

/// A report of something that went wrong, as Ghost draws it for a terminal.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Report {
    /// What sort of failure it is.
    pub badge: String,
    /// What happened, in a sentence.
    pub message: Painted,
    /// What it says after that, in order.
    pub parts: Vec<Part>,
}

impl Report {
    /// The report as it is under the line that it is about: without code that says no more than
    /// the line itself. What the values were does, and so do lines from somewhere else.
    pub fn under_its_line(&self) -> Report {
        let says_more = |it: &CodeRow| match it {
            CodeRow::Marks(marks) => marks.words.chars().any(char::is_alphanumeric),
            CodeRow::Line { .. } => false,
            CodeRow::Gap => true,
        };
        let is_needed = |it: &&Part| match it {
            Part::Code { rows, .. } => rows.iter().any(says_more),
            _ => true,
        };
        let parts = self.parts.iter().filter(is_needed).cloned().collect();
        Report { parts, ..self.clone() }
    }
}

/// A part of a report.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Part {
    /// Some code, and the place it is from.
    Code {
        /// Where the first line is, or what is wrong in it.
        place: Option<Place>,
        /// The lines, and what is between them.
        rows: Vec<CodeRow>,
    },
    /// What would put it right, after a word or none, and the code to write.
    Advice {
        /// `Try`, `Help` or nothing.
        word: String,
        /// The sentence.
        words: Painted,
        /// What to write.
        fix: Option<String>,
    },
    /// The calls that led to it, the last one first.
    Calls(Vec<Call>),
    /// The file that the mistakes after it are in.
    File(String),
    /// One of many mistakes, with where it is.
    Mistake {
        /// Where it is.
        place: Option<Place>,
        /// The line and the column.
        at: String,
        /// What is wrong.
        words: Painted,
        /// What would help.
        more: Painted,
    },
    /// Anything else that it says.
    Words(Painted),
}

/// A row of the code in a report.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CodeRow {
    /// A line of the program.
    Line {
        /// Its number, from 1.
        number: usize,
        /// Whether it is the one that failed.
        is_culprit: bool,
        /// The line.
        code: Painted,
    },
    /// Marks under the line before.
    Marks(Painted),
    /// Some lines are left out here.
    Gap,
}

/// A call that was in flight.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Call {
    /// What was called.
    pub words: Painted,
    /// Where from.
    pub place: Option<Place>,
}

impl Report {
    /// Whether a line is the first of a report.
    fn starts_with(line: &Painted) -> bool {
        line.first().is_some_and(|(range, paint)| paint.is_filled && range.start == 0)
    }

    pub(crate) fn read(lines: &[Painted]) -> Report {
        let mut report = Report::default();
        // What is between two empty lines belongs together.
        for (at, lines) in lines.split(Painted::is_blank).enumerate() {
            match (at, lines) {
                (_, []) => {}
                (0, [first, more @ ..]) => {
                    let (badge, _) = first.first().unwrap_or_default();
                    report.badge = first.words[badge.clone()].trim().to_owned();
                    report.message = first.slice(badge.end..first.words.len()).trimmed();
                    more.iter().for_each(|line| report.message.go_on(&line.trimmed()));
                }
                _ => report.read_part(lines),
            }
        }
        report
    }

    fn read_part(&mut self, lines: &[Painted]) {
        let mut lines = lines.iter().peekable();
        // The file that a list of mistakes speaks of.
        let mut file = None;
        while let Some(line) = lines.next() {
            let first = line.trimmed();
            let words = &*first.words;
            if let Some(row) = code_row(line) {
                match self.parts.last_mut() {
                    Some(Part::Code { rows, .. }) => rows.push(row),
                    _ => self.parts.push(Part::Code { place: None, rows: vec![row] }),
                }
            } else if first.is_all(DIM)
                && let Some(place) = place_at(words, 0)
                && place.words.end == words.len()
            {
                self.parts.push(Part::Code { place: Some(place), rows: Vec::new() });
            } else if first.is_all(DIM) && words.ends_with(".gs") {
                file = Some(words.to_owned());
                self.parts.push(Part::File(words.to_owned()));
            } else if let Some(after) = words.strip_prefix('●') {
                let after = first.words.len() - after.trim_start().len();
                let end = words[after..].find(' ').map_or(words.len(), |at| after + at);
                let mut it = first.slice(end..words.len()).trimmed();
                let mut more = Painted::default();
                while let Some(next) = lines.next_if(|it| !it.words.trim().starts_with('●')) {
                    let next = next.trimmed();
                    let is_help = next.first().is_some_and(|(_, paint)| paint.is_dim);
                    if is_help { &mut more } else { &mut it }.go_on(&next);
                }
                let at = words[after..end].to_owned();
                let place = file.as_ref().and_then(|file| place_at(&format!("{file}:{at}"), 0));
                self.parts.push(Part::Mistake { place, at, words: it, more });
            } else if let Some((range, ADVICE)) = first.first() {
                self.parts.push(advice(&first, range, &mut lines));
            } else if words.starts_with("called from") {
                let more = first.slice("called from".len()..words.len()).trimmed();
                let mut calls: Vec<Call> =
                    (!more.is_blank()).then(|| call(&more)).into_iter().collect();
                calls.extend(lines.by_ref().map(|line| call(&line.trimmed())));
                self.parts.push(Part::Calls(calls));
            } else if let Some(Part::Words(words)) = self.parts.last_mut() {
                words.go_on(&first);
            } else {
                self.parts.push(Part::Words(first));
            }
        }
    }
}

fn code_row(line: &Painted) -> Option<CodeRow> {
    if line.words.trim() == "⋮" {
        return Some(CodeRow::Gap);
    }
    let rule = line.words.find('│')?;
    let is_dim = |(range, paint): &&(Range<usize>, Paint)| range.contains(&rule) && *paint == DIM;
    line.parts.iter().find(is_dim)?;
    let before = line.words[..rule].trim();
    // There are three blanks before the code, but not on an empty line.
    let from = (rule + '│'.len_utf8() + 3).min(line.words.len());
    let code = line.slice(from..line.words.len());
    if before.is_empty() {
        return Some(CodeRow::Marks(code));
    }
    let number = before.parse().ok()?;
    Some(CodeRow::Line { number, is_culprit: line.first()?.1 == CULPRIT, code })
}

fn advice<'a>(
    first: &Painted,
    word: Range<usize>,
    lines: &mut std::iter::Peekable<impl Iterator<Item = &'a Painted>>,
) -> Part {
    let is_word = ["Try", "Help"].contains(&&first.words[word.clone()]);
    let start = if is_word { word.end } else { 0 };
    let mut words = first.slice(start..first.words.len()).trimmed();
    let mut fix = None;
    for line in lines {
        let line = line.trimmed();
        if line.is_all(hue(Hue::Green)) {
            fix = Some(line.words);
        } else {
            words.go_on(&line);
        }
    }
    let word = if is_word { first.words[word].to_owned() } else { String::new() };
    Part::Advice { word, words, fix }
}

fn call(line: &Painted) -> Call {
    let last = line.parts.last().filter(|(_, paint)| *paint == DIM);
    let place = last.and_then(|(range, _)| {
        let place = place_at(&line.words, range.start)?;
        (place.words.end == line.words.len()).then_some(place)
    });
    let end = place.as_ref().map_or(line.words.len(), |place| place.words.start);
    Call { words: line.slice(0..end).trimmed(), place }
}

/// Something that was printed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Item {
    /// A line that is no part of a report.
    Line(Said),
    /// A report of Ghost's.
    Report {
        /// What it says.
        report: Report,
        /// It as it was printed.
        lines: Vec<Painted>,
    },
    /// Something that is not from the game.
    Note(Note),
}

/// What the editor says of a game that runs, and what somebody asks it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Note {
    /// What sort of note it is.
    pub kind: NoteKind,
    /// What it says.
    pub words: String,
    /// The place that it begins with, if it is about one.
    pub place: Option<Place>,
}

/// The sorts of notes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoteKind {
    /// The game goes on with what was changed.
    Good,
    /// Something is not as it could be.
    Careful,
    /// A line that was typed for the game to run.
    Typed,
    /// What came of it.
    Answer,
}

/// Everything a game has printed, but for what was too long ago.
#[derive(Default)]
pub struct Output {
    items: VecDeque<Item>,
    /// How many were there before the first.
    gone: usize,
    /// Which report the next line of an error goes on with.
    open: Option<usize>,
}

impl Output {
    /// Forgets all of it.
    pub fn clear(&mut self) {
        self.gone += self.items.len();
        self.items.clear();
        self.open = None;
    }

    /// Whether there is nothing.
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// How many lines and reports there are.
    pub fn len(&self) -> usize {
        self.items.len()
    }

    /// One of them, with a number that no other has.
    pub fn get(&self, at: usize) -> Option<(usize, &Item)> {
        Some((self.gone + at, self.items.get(at)?))
    }

    /// Whether a report is the last thing in it.
    pub fn ends_with_report(&self) -> bool {
        matches!(self.items.back(), Some(Item::Report { .. }))
    }

    /// All of them, in order.
    pub fn iter(&self) -> impl Iterator<Item = &Item> {
        self.items.iter()
    }

    /// Adds what was printed, and gives the number of the first report that began or
    /// went on in it.
    pub fn add(&mut self, lines: impl IntoIterator<Item = Said>) -> Option<usize> {
        let mut first = None;
        let mut changed = Vec::new();
        for said in lines {
            if said.is_error && Report::starts_with(&said.line) {
                // The empty line before a report is its margin on a terminal.
                if matches!(self.items.back(), Some(Item::Line(it)) if it.is_error && it.line.is_blank())
                {
                    self.items.pop_back();
                }
                let at = self.gone + self.items.len();
                self.items
                    .push_back(Item::Report { report: Report::default(), lines: vec![said.line] });
                self.open = Some(at);
                changed.push(at);
                first = first.or(Some(at));
                continue;
            }
            if said.is_error
                && let Some(at) = self.open
                && let Some(Item::Report { lines, .. }) =
                    at.checked_sub(self.gone).and_then(|at| self.items.get_mut(at))
                && lines.len() < LONGEST_REPORT
                && (said.line.is_blank() || said.line.words.starts_with("  "))
            {
                lines.push(said.line);
                if changed.last() != Some(&at) {
                    changed.push(at);
                }
                first = first.or(Some(at));
                continue;
            }
            if said.is_error {
                self.open = None;
            }
            self.items.push_back(Item::Line(said));
        }
        for at in changed {
            if let Some(Item::Report { report, lines }) =
                at.checked_sub(self.gone).and_then(|at| self.items.get_mut(at))
            {
                *report = Report::read(lines);
            }
        }
        while self.items.len() > MOST_LINES {
            self.items.pop_front();
            self.gone += 1;
        }
        first
    }

    /// Adds a note. What the game prints after it doesn't go on with a report before it.
    pub fn note(&mut self, kind: NoteKind, words: impl Into<String>) {
        let words = words.into();
        let is_said = matches!(kind, NoteKind::Good | NoteKind::Careful);
        let place = is_said.then(|| place_at(&words, 0)).flatten();
        self.items.push_back(Item::Note(Note { kind, words, place }));
    }

    /// All of it as text.
    pub fn text(&self) -> String {
        self.items.iter().map(Item::text).collect()
    }
}

impl Item {
    /// It as text.
    pub fn text(&self) -> String {
        match self {
            Item::Line(said) => format!("{}\n", said.line.words),
            Item::Note(note) if note.kind == NoteKind::Typed => format!("> {}\n", note.words),
            Item::Note(note) => format!("{}\n", note.words),
            Item::Report { lines, .. } => {
                let text: String =
                    lines.iter().map(|line| format!("{}\n", line.words.trim_end())).collect();
                format!("{}\n", text.trim_end())
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What the real Ghost draws, with `^` for the code that begins a colour.
    fn read(text: &str) -> Report {
        let mut output = Output::default();
        output.add(text.replace('^', "\u{1b}[").lines().map(|line| Said::read(line, true)));
        match output.get(0) {
            Some((_, Item::Report { report, .. })) if output.len() == 1 => report.clone(),
            _ => panic!("{} items", output.len()),
        }
    }

    const MISFIT: &str = "
^1;7;31m TYPE ERROR ^0m  ^1mCan't^0m ^1madd^0m ^1ma^0m ^1mnumber^0m

  ^2mmain.gs:4^0m
  ^2m3^0m ^2m│^0m   ^35mlet^0m subtotal;
  ^1;31m4^0m ^2m│^0m   ^35mreturn^0m subtotal ^35m+^0m label^2m;^0m
    ^2m│^0m          ^34m───┬────^0m   ^33m──┬──^0m
    ^2m│^0m             ^34m╰^0m ^34mnumber  24^0m

  ^1;32mTry^0m  put it in a template
       ^32mreturn `${subtotal}`;^0m

  ^2mcalled from^0m
    each()    ^2mmain.gs:6^0m
    ^33m╰ the same call 9 more times^0m

";

    #[test]
    fn takes_a_report_apart() {
        let report = read(MISFIT);
        assert_eq!((&*report.badge, &*report.message.words), ("TYPE ERROR", "Can't add a number"));
        assert_eq!(report.message.parts.len(), 1);
        let [code, advice, calls] = &report.parts[..] else { panic!("{:?}", report.parts) };
        let Part::Code { place: Some(place), rows } = code else { panic!("{code:?}") };
        assert_eq!((&*place.path, place.line), ("main.gs", 4));
        assert_eq!(rows.len(), 4);
        let CodeRow::Line { number: 4, is_culprit: true, code } = &rows[1] else { panic!() };
        assert_eq!(code.words, "return subtotal + label;");
        assert_eq!(code.parts[0], (0..6, hue(Hue::Purple)));
        let CodeRow::Marks(marks) = &rows[2] else { panic!() };
        assert_eq!(marks.words, "       ───┬────   ──┬──");
        let Part::Advice { word, words, fix } = advice else { panic!("{advice:?}") };
        assert_eq!((&**word, &*words.words), ("Try", "put it in a template"));
        assert_eq!(fix.as_deref(), Some("return `${subtotal}`;"));
        let Part::Calls(calls) = calls else { panic!("{calls:?}") };
        assert_eq!(calls[0].words.words, "each()");
        assert_eq!(calls[0].place.as_ref().unwrap().line, 6);
        assert_eq!(
            (&*calls[1].words.words, &calls[1].place),
            ("╰ the same call 9 more times", &None)
        );
    }

    #[test]
    fn takes_apart_what_is_less_usual() {
        let report = read(
            "^1;7;31m NAME ERROR ^0m  ^1mThere is no^0m\n              ^1;31mhelth^0m ^1mhere^0m\n\n  \
             ^36mplayer^0m ^33mwas made here^0m\n  ^2m1^0m ^2m│^0m   ^35mlet^0m\n  ^2m⋮^0m\n\n  \
             ^1;32mDid you mean^0m ^36mhealth^0m^1;32m?^0m^2m  made on line 1^0m\n\n  \
             ^2mcalled from^0m  hurt()  ^2mmain.gs:3^0m\n",
        );
        assert_eq!(report.message.words, "There is no helth here");
        let [origin, code, advice, calls] = &report.parts[..] else { panic!("{:?}", report.parts) };
        assert!(matches!(origin, Part::Words(it) if it.words == "player was made here"));
        assert!(
            matches!(code, Part::Code { place: None, rows } if rows.len() == 2 && rows[1] == CodeRow::Gap)
        );
        let Part::Advice { word, words, fix: None } = advice else { panic!("{advice:?}") };
        assert_eq!((&**word, &*words.words), ("", "Did you mean health?  made on line 1"));
        assert!(matches!(calls, Part::Calls(it) if it.len() == 1 && it[0].place.is_some()));
    }

    #[test]
    fn takes_a_list_of_mistakes_apart() {
        let report = read(
            "^1;7;31m 2 PROBLEMS ^0m  ^2mnone of this has run^0m\n\n  ^2mscenes/boss.gs^0m\n   \
             ^1;31m●^0m ^2m 1:9^0m  ^36m;^0m can't start\n         an expression\n   \
             ^1;31m●^0m ^2m2:12^0m  Expected a name\n         ^2mwrite one^0m\n",
        );
        let [
            Part::File(file),
            Part::Mistake { place: Some(place), at, words, .. },
            Part::Mistake { more, .. },
        ] = &report.parts[..]
        else {
            panic!("{:?}", report.parts)
        };
        assert_eq!((&*place.path, place.line, &**at), ("scenes/boss.gs", 1, "1:9"));
        assert_eq!(file, "scenes/boss.gs");
        assert_eq!((&*words.words, &*more.words), ("; can't start an expression", "write one"));
    }

    #[test]
    fn a_report_is_one_thing_among_the_lines() {
        let mut output = Output::default();
        let said = |line: &str, is_error| Said::read(&line.replace('^', "\u{1b}["), is_error);
        let first = output.add([
            said("hello", false),
            said("", true),
            said("^1;7;31m ERROR ^0m  ^1mno^0m", true),
            said("", true),
            // The two are written by two threads, so that one can be in the other.
            said("bye", false),
            said("  ^2mmain.gs:4^0m", true),
            said("after", true),
            said("  more", true),
        ]);
        assert_eq!(first, Some(1));
        assert_eq!(output.len(), 5);
        assert_eq!(output.text(), "hello\n ERROR   no\n\n  main.gs:4\nbye\nafter\n  more\n");
        output.clear();
        assert_eq!(output.add([said("  on", true)]), None);
        assert_eq!(output.get(0).unwrap().0, 5);
    }

    #[test]
    fn keeps_only_the_last_lines() {
        let mut output = Output::default();
        output.add((0..MOST_LINES + 7).map(|at| Said::read(&at.to_string(), false)));
        assert_eq!((output.len(), output.get(0).unwrap().0), (MOST_LINES, 7));
    }

    #[test]
    fn reads_the_colours_that_a_game_prints() {
        let line = Painted::read("a\tb\u{1b}[31mred\u{1b}[0m \u{1b}[38;5;31;1mx\u{1b}[2K\u{7}y");
        assert_eq!(line.words, "a    bred xy");
        let bold = Paint { is_bold: true, ..Paint::default() };
        assert_eq!(line.parts, [(6..9, hue(Hue::Red)), (10..12, bold)]);
    }

    #[test]
    fn finds_the_places_that_a_plain_report_speaks_of() {
        let place =
            |line: &str| place_in(line).map(|it| (line[it.words].to_owned(), it.path, it.line));
        let expected = |words: &str, path: &str, line| Some((words.into(), path.into(), line));
        assert_eq!(place(" --> main.gs:5:12"), expected("main.gs:5:12", "main.gs", 5));
        assert_eq!(
            place("  = in go(), called at my scenes/boss.gs:9:1"),
            expected("my scenes/boss.gs:9:1", "my scenes/boss.gs", 9)
        );
        assert_eq!(place(r" --> a\b.gs:7"), expected(r"a\b.gs:7", "a/b.gs", 7));
        assert_eq!(place("1 | import \"./boss.gs:2\""), None);
        assert_eq!(place(" --> main.gs:x"), None);
        assert_eq!(place("score: 12"), None);
    }
}
