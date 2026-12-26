//! Reads and writes a `.font`, which is JSON with a picture of every character in it: a row for
//! each row of pixels, in which `#` is one that is set.

use super::{Glyph, MOST_APART, MOST_TALL, MOST_WIDE, PixelFont};
use crate::json::{self, Value, quoted};

/// The version of the format that is written.
pub const VERSION: i64 = 1;

/// How a file is called that has such a font in it.
pub const ENDING: &str = "font";

/// Whether the bytes of a file are such a font, and no TrueType.
pub fn is_one(bytes: &[u8]) -> bool {
    bytes.trim_ascii_start().starts_with(b"{")
}

/// A font as the text of its file.
pub fn write(font: &PixelFont) -> String {
    let mut parts = vec![
        "\"format\": \"lumen-font\"".to_owned(),
        format!("\"version\": {VERSION}"),
        format!("\"name\": {}", quoted(&font.name)),
    ];
    if !font.author.is_empty() {
        parts.push(format!("\"author\": {}", quoted(&font.author)));
    }
    for (name, number) in [
        ("ascent", i64::from(font.ascent)),
        ("descent", i64::from(font.descent)),
        ("letterSpacing", i64::from(font.letter_spacing)),
        ("lineSpacing", i64::from(font.line_spacing)),
    ] {
        parts.push(format!("\"{name}\": {number}"));
    }
    if !font.kerning.is_empty() {
        let pairs = font.kerning.iter();
        let pairs = pairs.map(|((a, b), by)| format!("{}: {by}", quoted(&format!("{a}{b}"))));
        parts.push(format!("\"kerning\": {}", json::object(&pairs.collect::<Vec<_>>(), 1)));
    }
    let glyphs = font.glyphs.iter().map(|(it, glyph)| {
        let row = |row: &u64| {
            let pixel = |x| if row >> x & 1 == 1 { '#' } else { '.' };
            format!("      \"{}\"", (0..glyph.width).map(pixel).collect::<String>())
        };
        let rows: Vec<String> = glyph.rows.iter().map(row).collect();
        format!("{}: [\n{}\n    ]", quoted(&it.to_string()), rows.join(",\n"))
    });
    let glyphs: Vec<String> = glyphs.collect();
    if !glyphs.is_empty() {
        parts.push(format!("\"characters\": {}", json::object(&glyphs, 1)));
    }
    json::object(&parts, 0) + "\n"
}

/// Reads the text of a file. A character whose picture is wrong is left out.
pub fn read(text: &[u8]) -> Result<PixelFont, String> {
    let of = json::read(text)?;
    if json::text(&of, "format") != Some("lumen-font") {
        return Err("it has no font of Lumen in it".to_owned());
    }
    if json::whole(&of, "version").is_none_or(|version| version > VERSION) {
        return Err("it was made with a newer version of Lumen".to_owned());
    }
    let usual = PixelFont::default();
    let whole = |name: &str, or: i32, least: i32, most: i32| {
        let it = json::whole(&of, name).and_then(|it| i32::try_from(it).ok());
        it.unwrap_or(or).clamp(least, most)
    };
    let ascent = whole("ascent", usual.ascent as i32, 1, MOST_TALL as i32) as u32;
    let below = (MOST_TALL - ascent) as i32;
    let word = |name: &str| json::text(&of, name).unwrap_or_default().to_owned();
    let mut font = PixelFont {
        name: word("name"),
        author: word("author"),
        ascent,
        descent: whole("descent", usual.descent as i32, 0, below) as u32,
        letter_spacing: whole("letterSpacing", usual.letter_spacing, -MOST_APART, MOST_APART),
        line_spacing: whole("lineSpacing", usual.line_spacing as i32, 0, MOST_APART) as u32,
        ..usual
    };
    let characters = of.get("characters").and_then(Value::as_object).into_iter().flatten();
    for (name, rows) in characters {
        let mut letters = name.chars();
        let (Some(it), None, Some(rows)) = (letters.next(), letters.next(), rows.as_array()) else {
            continue;
        };
        let rows: Option<Vec<&str>> = rows.iter().map(Value::as_str).collect();
        let Some(mut glyph) = rows.map(|rows| Glyph::of(&rows)) else { continue };
        glyph.rows.resize(font.height() as usize, 0);
        glyph.widen(glyph.width.min(MOST_WIDE));
        font.glyphs.insert(it, glyph);
    }
    let kerning = of.get("kerning").and_then(Value::as_object).into_iter().flatten();
    for (pair, by) in kerning {
        let mut letters = pair.chars();
        let by = by.as_i64().and_then(|it| i32::try_from(it).ok());
        if let (Some(a), Some(b), Some(by)) = (letters.next(), letters.next(), by) {
            font.kerning.insert((a, b), by.clamp(-MOST_APART, MOST_APART));
        }
    }
    Ok(font)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_has_a_picture_of_each_character() {
        let mut font = PixelFont { ascent: 2, descent: 1, ..PixelFont::default() };
        font.name = "Tiny \"one\"".to_owned();
        font.author = "Ada".to_owned();
        font.glyphs.insert('"', Glyph::of(&["#.#", "...", "..."]));
        font.glyphs.insert('é', Glyph::of(&[".#", "##", ".."]));
        font.kerning.insert(('é', '"'), -1);
        let text = write(&font);
        assert_eq!(read(text.as_bytes()).unwrap(), font);
        assert!(
            text.contains("    \"é\": [\n      \".#\",\n      \"##\",\n      \"..\"\n    ]\n"),
            "{text}"
        );
        assert!(is_one(text.as_bytes()) && !is_one(crate::text::SILVER));
        let empty = PixelFont::default();
        assert_eq!(read(write(&empty).as_bytes()).unwrap(), empty);
    }

    #[test]
    fn what_is_wrong_is_left_out() {
        let read = |text: &str| read(text.as_bytes());
        assert!(read("{}").is_err() && read("no").is_err());
        assert!(read(r#"{"format": "lumen-font", "version": 9}"#).is_err());
        let font = read(
            r###"{"format": "lumen-font", "version": 1, "ascent": 900, "descent": -4,
                "kerning": {"a": 1, "ab": "x", "ac": 900},
                "characters": {"ab": ["#"], "c": 4, "d": ["##", "#"], "e": [1], "f": []}}"###,
        );
        let font = font.unwrap();
        assert_eq!((font.ascent, font.descent), (64, 0));
        assert_eq!(font.kerning.into_iter().collect::<Vec<_>>(), [(('a', 'c'), 64)]);
        assert_eq!(font.glyphs.keys().collect::<String>(), "df");
        assert_eq!((font.glyphs[&'d'].width, font.glyphs[&'d'].rows.len()), (2, 64));
        assert!(!font.glyphs[&'d'].get([1, 1]));
    }
}
