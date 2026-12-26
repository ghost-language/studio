//! A font that is open. Its text is drawn as a game draws it.

use std::borrow::Cow;
use std::cell::RefCell;
use std::collections::HashMap;
use std::ops::Range;

use lumen::glyphs::{About, Face, Glyph};
use rune::{Key, KeyEvent, Pixels, TextEdit, Tx};

use crate::app::App;
use crate::files::Content;

/// What is written until somebody types something else.
pub const SAMPLE: &str = "The quick brown fox jumps over the lazy dog 0123456789";
/// The smallest and largest size that can be chosen.
pub const SIZES: [u32; 2] = [4, 256];
/// How large it is shown first, if it isn't made of pixels.
const USUAL: u32 = 32;
/// The sizes that are listed.
const LISTED: [u32; 6] = [12, 16, 20, 24, 32, 48];
/// How many pictures of texts are kept.
const MOST_DRAWN: usize = 2_000;
/// No text is drawn wider or taller than this.
const MOST_PIXELS: i32 = 4_096;

/// The parts that characters are listed in, with the first one of each and the last.
pub const BLOCKS: &[(&str, char, char)] = &[
    ("Basic Latin", ' ', '\u{7e}'),
    ("Latin-1 Supplement", '\u{a0}', '\u{ff}'),
    ("Latin Extended", '\u{100}', '\u{24f}'),
    ("Phonetic", '\u{250}', '\u{2ff}'),
    ("Combining Marks", '\u{300}', '\u{36f}'),
    ("Greek", '\u{370}', '\u{3ff}'),
    ("Cyrillic", '\u{400}', '\u{52f}'),
    ("Armenian", '\u{530}', '\u{58f}'),
    ("Hebrew", '\u{590}', '\u{5ff}'),
    ("Arabic", '\u{600}', '\u{6ff}'),
    ("Devanagari", '\u{900}', '\u{97f}'),
    ("Thai", '\u{e00}', '\u{e7f}'),
    ("Georgian", '\u{10a0}', '\u{10ff}'),
    ("Latin Extended Additional", '\u{1e00}', '\u{1eff}'),
    ("Greek Extended", '\u{1f00}', '\u{1fff}'),
    ("Punctuation", '\u{2000}', '\u{206f}'),
    ("Superscripts and Subscripts", '\u{2070}', '\u{209f}'),
    ("Currency Symbols", '\u{20a0}', '\u{20cf}'),
    ("Letterlike Symbols", '\u{2100}', '\u{214f}'),
    ("Number Forms", '\u{2150}', '\u{218f}'),
    ("Arrows", '\u{2190}', '\u{21ff}'),
    ("Mathematical Operators", '\u{2200}', '\u{22ff}'),
    ("Technical", '\u{2300}', '\u{23ff}'),
    ("Enclosed Alphanumerics", '\u{2460}', '\u{24ff}'),
    ("Box Drawing", '\u{2500}', '\u{257f}'),
    ("Block Elements", '\u{2580}', '\u{259f}'),
    ("Geometric Shapes", '\u{25a0}', '\u{25ff}'),
    ("Miscellaneous Symbols", '\u{2600}', '\u{26ff}'),
    ("Dingbats", '\u{2700}', '\u{27bf}'),
    ("CJK Punctuation", '\u{3000}', '\u{303f}'),
    ("Hiragana", '\u{3040}', '\u{309f}'),
    ("Katakana", '\u{30a0}', '\u{30ff}'),
    ("CJK Ideographs", '\u{3400}', '\u{9fff}'),
    ("Hangul", '\u{ac00}', '\u{d7af}'),
    ("Private Use", '\u{e000}', '\u{f8ff}'),
    ("Halfwidth and Fullwidth Forms", '\u{ff00}', '\u{ffef}'),
    ("Emoji", '\u{1f300}', '\u{1faff}'),
];

/// What is the same for every font: the text that they are tried with.
pub struct Specimen {
    pub typed: TextEdit,
}

impl Default for Specimen {
    fn default() -> Specimen {
        Specimen { typed: TextEdit::new("") }
    }
}

impl Specimen {
    /// What is written.
    pub fn words(&self) -> &str {
        if self.typed.text.is_empty() { SAMPLE } else { &self.typed.text }
    }
}

/// How a text is drawn.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct How {
    pub size: u32,
    /// How wide it can be until it goes on in another line, or 0 if it never does.
    pub limit: u32,
    pub color: [u8; 4],
}

/// A text as it was drawn.
#[derive(Clone)]
pub struct Drawn {
    pub pixels: Pixels,
    pub size: [f32; 2],
}

/// How a character sits in its line.
#[derive(Clone, Debug, PartialEq)]
pub struct Shape {
    pub glyph: Glyph,
    pub ascent: i32,
    pub height: i32,
}

/// A font that is open.
pub struct FontView {
    face: RefCell<Face>,
    pub about: About,
    pub characters: Vec<char>,
    /// The parts that they are in, with where each begins and ends.
    pub parts: Vec<(&'static str, Range<usize>)>,
    /// The size that a pixel font is made for.
    pub pixel: Option<u32>,
    pub size: u32,
    pub is_smooth: bool,
    pub chosen: Option<char>,
    /// How many are in a row, once they were seen.
    pub columns: std::cell::Cell<usize>,
    drawn: RefCell<HashMap<(String, bool, How), Option<Drawn>>>,
}

impl FontView {
    /// Reads a font.
    pub fn read(data: Vec<u8>) -> Result<FontView, String> {
        Ok(FontView::of(Face::new(Cow::Owned(data), USUAL as f32)?))
    }

    pub fn of(face: Face) -> FontView {
        let (about, characters, pixel) = (face.about(), face.characters(), face.pixel_size());
        FontView {
            face: RefCell::new(face),
            about,
            parts: parts(&characters),
            pixel,
            size: pixel.map_or(USUAL, |it| it * 2),
            is_smooth: pixel.is_none(),
            chosen: characters.iter().copied().find(|it| *it == 'A').or(characters.get(1).copied()),
            characters,
            columns: std::cell::Cell::new(1),
            drawn: RefCell::default(),
        }
    }

    /// Goes on as it was, once its file has changed.
    pub fn follow(&mut self, old: &FontView) {
        (self.size, self.chosen) = (old.size, old.chosen);
        if self.pixel == old.pixel {
            self.is_smooth = old.is_smooth;
        }
    }

    /// The sizes that are listed: those that keep a pixel font sharp, or the usual ones.
    pub fn sizes(&self) -> Vec<u32> {
        match self.pixel {
            Some(size) => (1..=4).map(|it| it * size).collect(),
            None => LISTED.to_vec(),
        }
    }

    /// Changes the size by a step. A pixel font goes from one that is sharp to the next.
    pub fn step(&mut self, is_up: bool) {
        let step = self.pixel.unwrap_or(1);
        let size = if is_up {
            (self.size / step + 1) * step
        } else {
            (self.size.saturating_sub(1) / step).max(1) * step
        };
        self.size = size.clamp(SIZES[0], SIZES[1]);
    }

    /// How large a character is in the list.
    pub fn small(&self) -> u32 {
        self.pixel.map_or(24, |it| (40 / it).clamp(1, 3) * it)
    }

    /// A character at a size, with where it is.
    pub fn shape(&self, character: char, size: u32) -> Shape {
        let mut face = self.face.borrow_mut();
        face.resize(size as f32);
        let glyph = face.glyph(character, self.is_smooth);
        Shape { glyph, ascent: face.ascent, height: face.height }
    }

    /// What makes it in a program.
    pub fn code(&self, path: &str) -> String {
        format!("new Font(\"{path}\", {})", self.size)
    }

    /// Draws a text as a game does. There is nothing to be seen of one without any pixels.
    pub fn draw(&self, words: &str, how: How) -> Option<Drawn> {
        let key = (words.to_owned(), self.is_smooth, how);
        if let Some(drawn) = self.drawn.borrow().get(&key) {
            return drawn.clone();
        }
        let mut face = self.face.borrow_mut();
        face.resize(how.size as f32);
        let drawn = draw(&face, words, self.is_smooth, how);
        let mut all = self.drawn.borrow_mut();
        if all.len() >= MOST_DRAWN {
            all.clear();
        }
        all.insert(key, drawn.clone());
        drawn
    }

    /// Chooses the character so many further.
    pub fn go(&mut self, by: isize) {
        let at = self.characters.iter().position(|it| Some(*it) == self.chosen).unwrap_or(0);
        let last = self.characters.len().saturating_sub(1);
        self.chosen = self.characters.get(at.saturating_add_signed(by).min(last)).copied();
    }
}

/// Scrolls the list of characters to the row that has one of them. `at` is where it is in a list
/// with these parts.
pub fn show_row(app: &App, parts: &[Range<usize>], columns: usize, at: usize, tx: &mut Tx) {
    if let Some(part) = parts.iter().find(|it| it.contains(&at)) {
        let columns = columns.max(1);
        let from = part.start + (at - part.start) / columns * columns;
        tx.scroll_into_view_in(app.tabs.scope(), format!("characters from {from}"));
    }
}

/// Which characters are in which part. Those that are in none come last.
pub fn parts(all: &[char]) -> Vec<(&'static str, Range<usize>)> {
    let name = |it: char| {
        BLOCKS
            .iter()
            .find(|(_, first, last)| (*first..=*last).contains(&it))
            .map_or("Other", |it| it.0)
    };
    let mut parts: Vec<(&str, Range<usize>)> = Vec::new();
    for (at, it) in all.iter().enumerate() {
        let name = name(*it);
        match parts.last_mut() {
            Some((last, range)) if *last == name => range.end = at + 1,
            _ => parts.push((name, at..at + 1)),
        }
    }
    parts
}

/// A text in lines that are no wider than they can be, each with its characters and where
/// they begin.
fn lay_out(face: &Face, words: &str, limit: i32) -> Vec<Vec<(char, i32)>> {
    let mut lines = Vec::new();
    for words in words.lines() {
        let (mut line, mut right): (Vec<(char, i32)>, i32) = (Vec::new(), 0);
        let mut last = None;
        for word in words.split_inclusive(' ') {
            let place = |line: &mut Vec<(char, i32)>, right: &mut i32, last: &mut Option<char>| {
                for it in word.chars() {
                    if let Some(last) = *last {
                        *right += face.kerning(last, it).round() as i32;
                    }
                    line.push((it, *right));
                    *right += face.advance(it).round() as i32;
                    *last = Some(it);
                }
            };
            let before = (line.len(), right, last);
            place(&mut line, &mut right, &mut last);
            let ends = word.ends_with(' ').then(|| line.last().map_or(right, |it| it.1));
            if limit > 0 && before.0 > 0 && ends.unwrap_or(right) > limit {
                line.truncate(before.0);
                lines.push(std::mem::take(&mut line));
                (right, last) = (0, None);
                place(&mut line, &mut right, &mut last);
            }
        }
        lines.push(line);
    }
    lines
}

fn draw(face: &Face, words: &str, is_smooth: bool, how: How) -> Option<Drawn> {
    let lines = lay_out(face, words, how.limit as i32);
    let mut glyphs: Vec<(Glyph, [i32; 2])> = Vec::new();
    let mut known: HashMap<char, Glyph> = HashMap::new();
    for (row, line) in lines.iter().enumerate() {
        let base = face.ascent + row as i32 * face.line_height;
        for (it, right) in line {
            let glyph = known.entry(*it).or_insert_with(|| face.glyph(*it, is_smooth));
            glyphs.push((glyph.clone(), [right + glyph.left, base - glyph.top]));
        }
    }
    // Some letters reach over the line, or begin before it.
    let mut area = [0, 0, 0, face.height + (lines.len() as i32 - 1).max(0) * face.line_height];
    for (glyph, [x, y]) in glyphs.iter().filter(|it| it.0.width > 0) {
        area = [
            area[0].min(*x),
            area[1].min(*y),
            area[2].max(x + glyph.width),
            area[3].max(y + glyph.height),
        ];
    }
    let [left, top, right, bottom] = area;
    let [wide, tall] = [(right - left).min(MOST_PIXELS), (bottom - top).min(MOST_PIXELS)];
    if wide <= 0 || tall <= 0 {
        return None;
    }
    let [r, g, b, a] = how.color;
    let mut bytes = [r, g, b, 0].repeat((wide * tall) as usize);
    for (glyph, [x, y]) in glyphs.iter().filter(|it| it.0.width > 0) {
        for (row, line) in glyph.coverage.chunks(glyph.width as usize).enumerate() {
            let y = y - top + row as i32;
            for (at, much) in line.iter().enumerate().filter(|it| *it.1 > 0) {
                let x = x - left + at as i32;
                if x < wide && y < tall {
                    let pixel = &mut bytes[((y * wide + x) * 4 + 3) as usize];
                    *pixel = (*pixel).max((u16::from(*much) * u16::from(a) / 255) as u8);
                }
            }
        }
    }
    let pixels = Pixels::from_rgba(wide as u32, tall as u32, bytes);
    Some(Drawn { pixels, size: [wide as f32, tall as f32] })
}

impl App {
    /// The font that is open.
    pub fn font(&self) -> Option<&FontView> {
        match &self.opened()?.content {
            Content::Font(font) => Some(font),
            _ => None,
        }
    }

    /// The same, to change how it is shown.
    pub fn font_mut(&mut self) -> Option<&mut FontView> {
        match &mut self.tabs.shown_mut()?.opened.content {
            Content::Font(font) => Some(font),
            _ => None,
        }
    }
}

/// The keys of the page: the arrows go through the characters, and two others change the size.
pub fn on_key(app: &mut App, key: &KeyEvent, tx: &mut Tx) -> bool {
    let Some(font) = app.font_mut() else { return false };
    let across = font.columns.get() as isize;
    match &key.key {
        Key::Left => font.go(-1),
        Key::Right => font.go(1),
        Key::Up => font.go(-across),
        Key::Down => font.go(across),
        Key::Text(it) if it == "-" => font.step(false),
        Key::Text(it) if it == "+" || it == "=" => font.step(true),
        _ => return false,
    }
    if let Some(font) = app.font()
        && let Some(at) = font.characters.iter().position(|it| Some(*it) == font.chosen)
    {
        let parts: Vec<_> = font.parts.iter().map(|it| it.1.clone()).collect();
        show_row(app, &parts, font.columns.get(), at, tx);
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn silver() -> FontView {
        FontView::read(lumen::text::SILVER.to_vec()).unwrap()
    }

    #[test]
    fn a_pixel_font_is_shown_at_sizes_that_keep_it_sharp() {
        let mut font = silver();
        assert_eq!((font.pixel, font.size, font.is_smooth), (Some(19), 38, false));
        assert_eq!(font.sizes(), [19, 38, 57, 76]);
        font.step(true);
        assert_eq!(font.size, 57);
        font.size = 40;
        font.step(false);
        assert_eq!(font.size, 38);
        (0..5).for_each(|_| font.step(false));
        assert_eq!(font.size, 19);
        assert_eq!(font.code("fonts/a.ttf"), "new Font(\"fonts/a.ttf\", 19)");
    }

    #[test]
    fn a_text_goes_on_in_another_line_where_there_is_no_room() {
        let font = silver();
        let mut face = font.face.borrow_mut();
        face.resize(19.0);
        let words = |limit| -> Vec<String> {
            let lines = lay_out(&face, "one two three\n\nfour", limit);
            lines.iter().map(|it| it.iter().map(|it| it.0).collect()).collect()
        };
        assert_eq!(words(0), ["one two three", "", "four"]);
        let wide: f32 = "one two".chars().map(|it| face.advance(it).round()).sum();
        assert_eq!(words(wide as i32), ["one two ", "three", "", "four"]);
        assert_eq!(words(1), ["one ", "two ", "three", "", "four"]);
    }

    #[test]
    fn characters_are_listed_in_parts() {
        let all: Vec<char> = "AZaéあア\u{10fffd}".chars().collect();
        let names = parts(&all);
        assert_eq!(names[0], ("Basic Latin", 0..3));
        let names: Vec<_> = names.iter().map(|it| it.0).collect();
        assert_eq!(names, ["Basic Latin", "Latin-1 Supplement", "Hiragana", "Katakana", "Other"]);
        let mut font = silver();
        assert_eq!(font.chosen, Some('A'));
        font.go(2);
        assert_eq!(font.chosen, Some('C'));
        font.go(-1000);
        assert_eq!(font.chosen, Some(' '));
    }

    #[test]
    fn what_is_drawn_is_drawn_once() {
        let font = silver();
        let how = How { size: 19, limit: 0, color: [255, 0, 0, 255] };
        let drawn = font.draw("Ay", how).unwrap();
        assert_eq!(drawn.size[1], font.shape('A', 19).height as f32);
        assert!(font.draw("Ay", how).is_some());
        assert_eq!(font.drawn.borrow().len(), 1);
        assert!(font.draw("", How { limit: 9, ..how }).is_none());
    }
}
