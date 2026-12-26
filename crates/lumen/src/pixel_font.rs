//! Fonts that are made of pixels, as the editor draws them.
//!
//! Lumen writes with them as with any other font: it makes a TrueType font of one first, which is
//! also what others can use.

pub mod file;
pub mod truetype;

use std::collections::BTreeMap;

use crate::glyphs::Face;

/// The widest a character can be.
pub const MOST_WIDE: u32 = 64;
/// The tallest a line can be, without what is between two.
pub const MOST_TALL: u32 = 64;
/// The farthest that characters can be moved apart or together.
pub const MOST_APART: i32 = 64;

/// The pixels of a character.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Glyph {
    /// How many there are across.
    pub width: u32,
    /// A number for each row from the top, whose lowest bit is the pixel at the left.
    pub rows: Vec<u64>,
}

impl Glyph {
    /// One without a pixel set.
    pub fn new(width: u32, height: u32) -> Glyph {
        Glyph { width: width.min(MOST_WIDE), rows: vec![0; height as usize] }
    }

    /// Reads rows in which `#` is a pixel. The first of them is as wide as all are.
    pub fn of(rows: &[&str]) -> Glyph {
        let bits = |row: &&str| {
            let set = row.chars().take(MOST_WIDE as usize).enumerate().filter(|it| it.1 == '#');
            set.fold(0, |bits, (at, _)| bits | 1 << at)
        };
        let width = rows.first().map_or(0, |row| row.chars().count() as u32);
        Glyph { width: width.min(MOST_WIDE), rows: rows.iter().map(bits).collect() }
    }

    /// Whether a pixel is set. Those outside are not.
    pub fn get(&self, [x, y]: [i32; 2]) -> bool {
        let row = usize::try_from(y).ok().and_then(|y| self.rows.get(y));
        (0..self.width as i32).contains(&x) && row.is_some_and(|row| row >> x & 1 == 1)
    }

    /// Sets a pixel or takes it out. There are none outside.
    pub fn set(&mut self, [x, y]: [i32; 2], is_on: bool) {
        let row = usize::try_from(y).ok().and_then(|y| self.rows.get_mut(y));
        if let Some(row) = row.filter(|_| (0..self.width as i32).contains(&x)) {
            *row = if is_on { *row | 1 << x } else { *row & !(1 << x) };
        }
    }

    /// Whether it has no pixel, as a space.
    pub fn is_blank(&self) -> bool {
        self.rows.iter().all(|row| *row == 0)
    }

    /// Changes how wide it is. What is outside then is gone.
    pub fn widen(&mut self, width: u32) {
        self.width = width.min(MOST_WIDE);
        let inside = if self.width >= 64 { u64::MAX } else { (1 << self.width) - 1 };
        self.rows.iter_mut().for_each(|row| *row &= inside);
    }

    /// The same pixels, each moved. What leaves at one side is gone.
    pub fn moved(&self, [right, down]: [i32; 2]) -> Glyph {
        self.from(|[x, y]| [x - right, y - down])
    }

    /// The same as seen in a mirror.
    pub fn flipped(&self, is_upside_down: bool) -> Glyph {
        let [wide, tall] = [self.width as i32, self.rows.len() as i32];
        self.from(|[x, y]| if is_upside_down { [x, tall - 1 - y] } else { [wide - 1 - x, y] })
    }

    /// The first column with a pixel, and the last one.
    pub fn span(&self) -> Option<[u32; 2]> {
        let all = self.rows.iter().fold(0, |all, row| all | row);
        (all != 0).then(|| [all.trailing_zeros(), 63 - all.leading_zeros()])
    }

    fn from(&self, place: impl Fn([i32; 2]) -> [i32; 2]) -> Glyph {
        let mut new = Glyph::new(self.width, self.rows.len() as u32);
        for y in 0..self.rows.len() as i32 {
            for x in 0..self.width as i32 {
                new.set([x, y], self.get(place([x, y])));
            }
        }
        new
    }
}

/// A font that is made of pixels.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PixelFont {
    /// What it is called.
    pub name: String,
    /// Who made it.
    pub author: String,
    /// How many rows are above the line that letters stand on.
    pub ascent: u32,
    /// How many are below it.
    pub descent: u32,
    /// How many pixels are between two characters.
    pub letter_spacing: i32,
    /// How many are between two lines.
    pub line_spacing: u32,
    /// Every character that it has.
    pub glyphs: BTreeMap<char, Glyph>,
    /// How much closer or further apart some characters are than others.
    pub kerning: BTreeMap<(char, char), i32>,
}

impl Default for PixelFont {
    fn default() -> PixelFont {
        PixelFont {
            name: "Untitled".to_owned(),
            author: String::new(),
            ascent: 7,
            descent: 2,
            letter_spacing: 1,
            line_spacing: 1,
            glyphs: BTreeMap::new(),
            kerning: BTreeMap::new(),
        }
    }
}

impl PixelFont {
    /// How many rows a character has. At this size each of its pixels is one on the canvas.
    pub fn height(&self) -> u32 {
        self.ascent + self.descent
    }

    /// Changes how many rows are above the line and below it. What stood on the line still does.
    pub fn resize(&mut self, ascent: u32, descent: u32) {
        let ascent = ascent.clamp(1, MOST_TALL);
        let descent = descent.min(MOST_TALL - ascent);
        let down = ascent as i32 - self.ascent as i32;
        for glyph in self.glyphs.values_mut() {
            let row = |y: i32| usize::try_from(y - down).ok().and_then(|y| glyph.rows.get(y));
            let rows = (0..(ascent + descent) as i32).map(|y| row(y).copied().unwrap_or(0));
            glyph.rows = rows.collect();
        }
        (self.ascent, self.descent) = (ascent, descent);
    }

    /// Draws the characters of another font at a size.
    pub fn of_face(
        face: &Face,
        name: String,
        characters: impl IntoIterator<Item = char>,
    ) -> PixelFont {
        let ascent = (face.ascent.max(1) as u32).min(MOST_TALL);
        let descent = (-face.descent).clamp(0, (MOST_TALL - ascent) as i32) as u32;
        let mut font = PixelFont {
            name,
            author: face.about().designer,
            ascent,
            descent,
            letter_spacing: 0,
            line_spacing: (face.line_height - face.height).max(0) as u32,
            ..PixelFont::default()
        };
        for it in characters {
            let drawn = face.glyph(it, false);
            let mut glyph = Glyph::new(drawn.advance.max(0) as u32, font.height());
            for (y, row) in drawn.coverage.chunks(drawn.width.max(1) as usize).enumerate() {
                for (x, _) in row.iter().enumerate().filter(|it| *it.1 > 0) {
                    let y = font.ascent as i32 - drawn.top + y as i32;
                    glyph.set([drawn.left + x as i32, y], true);
                }
            }
            font.glyphs.insert(it, glyph);
        }
        // What is empty at the right of every character is between them.
        let is_apart = |it: &Glyph| it.span().is_none_or(|[_, last]| last + 1 < it.width);
        if font.glyphs.values().all(|it| it.width > 0 && is_apart(it)) && !font.glyphs.is_empty() {
            font.letter_spacing = 1;
            font.glyphs.values_mut().for_each(|it| it.widen(it.width - 1));
        }
        font
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pixels_are_set_and_moved() {
        let mut glyph = Glyph::of(&["#..", ".#.", ".##"]);
        assert!(
            glyph.get([0, 0]) && glyph.get([2, 2]) && !glyph.get([3, 2]) && !glyph.get([0, -1])
        );
        assert_eq!(glyph.span(), Some([0, 2]));
        assert_eq!(glyph.moved([1, 0]), Glyph::of(&[".#.", "..#", "..#"]));
        assert_eq!(glyph.moved([0, -1]), Glyph::of(&[".#.", ".##", "..."]));
        assert_eq!(glyph.flipped(false), Glyph::of(&["..#", ".#.", "##."]));
        assert_eq!(glyph.flipped(true), Glyph::of(&[".##", ".#.", "#.."]));
        glyph.set([9, 9], true);
        glyph.widen(2);
        assert_eq!(glyph, Glyph::of(&["#.", ".#", ".#"]));
        glyph.widen(3);
        assert_eq!(glyph, Glyph::of(&["#..", ".#.", ".#."]), "what is cut off is gone");
        let mut wide = Glyph::new(64, 1);
        wide.set([63, 0], true);
        wide.widen(64);
        assert!(wide.get([63, 0]));
    }

    #[test]
    fn letters_stay_on_their_line() {
        let mut font = PixelFont { ascent: 2, descent: 1, ..PixelFont::default() };
        font.glyphs.insert('a', Glyph::of(&["#", "#", "."]));
        font.resize(3, 0);
        assert_eq!(font.glyphs[&'a'], Glyph::of(&[".", "#", "#"]));
        font.resize(1, 2);
        assert_eq!(font.glyphs[&'a'], Glyph::of(&["#", ".", "."]));
        font.resize(0, 900);
        assert_eq!((font.ascent, font.descent), (1, 63));
    }

    #[test]
    fn another_font_becomes_one_of_pixels() {
        let size = crate::text::SILVER_SIZE;
        let face = Face::new(crate::text::SILVER.into(), size as f32).unwrap();
        let font = PixelFont::of_face(&face, "Mine".to_owned(), "Aj ".chars());
        assert_eq!(font.height() as i32, face.height);
        assert_eq!((font.glyphs.len(), font.letter_spacing), (3, 1));
        let again =
            Face::new(file::write(&font).into_bytes().into(), font.height() as f32).unwrap();
        for it in "Aj ".chars() {
            assert_eq!(again.glyph(it, true), face.glyph(it, false), "{it}");
        }
        assert_eq!([again.ascent, again.descent], [face.ascent, face.descent]);
    }
}
