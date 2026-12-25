//! Finds the colours that a program is written with, and writes another in their place.

use std::ops::Range;
use std::sync::LazyLock;

use regex::Regex;

use super::Part;
use crate::sprite::{Rgba, color, hex};

/// How a colour is written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Form {
    /// `"#ff8800"`
    Text,
    /// `color.rgb(255, 136, 0)`, or with `rgba`.
    Rgb { has_a: bool },
    /// `color.hsl(32, 1, 0.5)`
    Hsl,
    /// `color.orange`
    Name,
}

/// A colour in a program.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Colored {
    /// Where it is, in bytes.
    pub range: Range<usize>,
    /// Which one it is.
    pub color: Rgba,
    form: Form,
}

static WRITTEN: LazyLock<Regex> = LazyLock::new(|| {
    let words = r##""(?<hex>#[0-9a-fA-F]{3,8})"|\bcolor\s*\.\s*(?:(?<call>rgba?|hsl)\(\s*(?<with>[0-9][0-9.,\s]*)\)|(?<name>[a-zA-Z]+)\b)"##;
    Regex::new(words).expect("it is a pattern")
});

/// Every colour in a program that is written out, in order. `parts` is what [`super::parts`]
/// says of it, and `named` which colours have a name.
pub fn colors(
    text: &str,
    parts: &[(Range<usize>, Part)],
    named: impl Fn(&str) -> Option<Rgba>,
) -> Vec<Colored> {
    let mut all = Vec::new();
    for found in WRITTEN.captures_iter(text) {
        let range = found.get(0).expect("all of it is always there").range();
        let part = parts.partition_point(|it| it.0.end <= range.start);
        let around = parts.get(part).filter(|it| it.0.start <= range.start);
        let (is_text, is_comment) = (
            around.is_some_and(|it| it.1 == Part::Text),
            around.is_some_and(|it| it.1 == Part::Comment),
        );
        let is_member = text[..range.start].trim_end().ends_with('.');
        let one = if let Some(it) = found.name("hex") {
            // Quotes in a longer text are none of the program's.
            let is_whole = around.is_some_and(|it| it.0 == range);
            color(it.as_str()).filter(|_| is_whole).map(|it| (it, Form::Text))
        } else if is_text || is_comment || is_member {
            None
        } else if let Some(it) = found.name("call") {
            called(it.as_str(), &found["with"])
        } else {
            named(&found["name"]).map(|it| (it, Form::Name))
        };
        all.extend(one.map(|(color, form)| Colored { range, color, form }));
    }
    all
}

/// The colour that a call makes, if only numbers are in it.
fn called(name: &str, with: &str) -> Option<(Rgba, Form)> {
    let numbers: Vec<f64> =
        with.split(',').map(|it| it.trim().parse().ok()).collect::<Option<_>>()?;
    let (&[a, b, c], alpha) = match &numbers[..] {
        [all @ .., alpha] if all.len() == 3 => (all.try_into().ok()?, Some(*alpha)),
        all => (all.try_into().ok()?, None),
    };
    let alpha = (alpha.unwrap_or(1.0).clamp(0.0, 1.0) * 255.0).round() as u8;
    if name == "hsl" {
        let [r, g, b] = from_hsl([a, b, c]);
        return Some(([r, g, b, alpha], Form::Hsl));
    }
    let part = |it: f64| it.clamp(0.0, 255.0) as u8;
    Some(([part(a), part(b), part(c), alpha], Form::Rgb { has_a: name == "rgba" }))
}

impl Colored {
    /// How another colour is written in its place, in the same way if there is one.
    pub fn written(&self, color: Rgba) -> String {
        let [r, g, b, a] = color;
        let alpha =
            if a == 255 { String::new() } else { format!(", {}", short(f64::from(a) / 255.0, 2)) };
        match self.form {
            Form::Text => format!("\"{}\"", hex(color)),
            Form::Name => format!("color.hex(\"{}\")", hex(color)),
            Form::Rgb { has_a } => {
                let name = if has_a { "rgba" } else { "rgb" };
                format!("color.{name}({r}, {g}, {b}{alpha})")
            }
            Form::Hsl => {
                let [h, s, l] = to_hsl([r, g, b]);
                format!("color.hsl({}, {}, {}{alpha})", short(h, 0), short(s, 2), short(l, 2))
            }
        }
    }
}

/// A number with so many places at most.
fn short(number: f64, places: usize) -> String {
    let words = format!("{number:.places$}");
    if places == 0 {
        return words;
    }
    words.trim_end_matches('0').trim_end_matches('.').to_owned()
}

/// Red, green and blue of a hue in degrees, and how strong and light it is.
fn from_hsl([hue, saturation, lightness]: [f64; 3]) -> [u8; 3] {
    let reach = saturation * lightness.min(1.0 - lightness);
    [0.0, 8.0, 4.0].map(|turn| {
        let at = (turn + hue / 30.0).rem_euclid(12.0);
        let part = lightness - reach * (at - 3.0).min(9.0 - at).clamp(-1.0, 1.0);
        (part.clamp(0.0, 1.0) * 255.0).round() as u8
    })
}

fn to_hsl(color: [u8; 3]) -> [f64; 3] {
    let [r, g, b] = color.map(|it| f64::from(it) / 255.0);
    let (high, low) = (r.max(g).max(b), r.min(g).min(b));
    let (lightness, reach) = ((high + low) / 2.0, high - low);
    if reach == 0.0 {
        return [0.0, 0.0, lightness];
    }
    let hue = if high == r {
        (g - b) / reach
    } else if high == g {
        (b - r) / reach + 2.0
    } else {
        (r - g) / reach + 4.0
    };
    let saturation = reach / (1.0 - (2.0 * lightness - 1.0).abs());
    [(hue * 60.0).rem_euclid(360.0), saturation, lightness]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all(text: &str) -> Vec<(&str, Rgba)> {
        let named = |it: &str| (it == "red").then_some([224, 60, 60, 255]);
        let found = colors(text, &super::super::parts(text), named);
        found.into_iter().map(|it| (&text[it.range], it.color)).collect()
    }

    #[test]
    fn every_way_to_write_one_is_found() {
        let text = "let a = color.hex(\"#f80\");\nlet b = [\"#ff880080\", color.rgb(1, 2, 3)];\n\
                    color.rgba( 9,8,7 , 0.5 ); color.hsl(120, 1, 0.5); color.red.withAlpha(1);\n";
        assert_eq!(
            all(text),
            [
                ("\"#f80\"", [255, 136, 0, 255]),
                ("\"#ff880080\"", [255, 136, 0, 128]),
                ("color.rgb(1, 2, 3)", [1, 2, 3, 255]),
                ("color.rgba( 9,8,7 , 0.5 )", [9, 8, 7, 128]),
                ("color.hsl(120, 1, 0.5)", [0, 255, 0, 255]),
                ("color.red", [224, 60, 60, 255]),
            ]
        );
    }

    #[test]
    fn what_only_looks_like_one_is_left_alone() {
        let text = "// color.red\nlet a = \"color.red\";\nthis.color.red; color.redder;\n\
                    color.rgb(1, 2, x); color.rgb(1, 2); \"#12345\"; `<a b=\"#fff\">`;\n";
        assert_eq!(all(text), []);
    }

    #[test]
    fn another_is_written_in_the_same_way() {
        let written = |text: &str, color| {
            let named = |it: &str| (it == "red").then_some([224, 60, 60, 255]);
            colors(text, &super::super::parts(text), named)[0].written(color)
        };
        assert_eq!(written("\"#f80\"", [1, 2, 3, 255]), "\"#010203\"");
        assert_eq!(written("\"#f80\"", [1, 2, 3, 4]), "\"#01020304\"");
        assert_eq!(written("color.red", [1, 2, 3, 255]), "color.hex(\"#010203\")");
        assert_eq!(written("color.rgb(1,1,1)", [1, 2, 3, 255]), "color.rgb(1, 2, 3)");
        assert_eq!(written("color.rgba(1,1,1)", [1, 2, 3, 128]), "color.rgba(1, 2, 3, 0.5)");
        assert_eq!(written("color.hsl(1,1,1)", [0, 0, 255, 255]), "color.hsl(240, 1, 0.5)");
    }

    #[test]
    fn hues_go_back_and_forth() {
        for color in [[255, 136, 0], [12, 200, 199], [90, 90, 90], [250, 3, 120], [0, 0, 0]] {
            assert_eq!(from_hsl(to_hsl(color)), color);
        }
    }
}
