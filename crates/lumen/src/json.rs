//! Reads JSON and writes it, for the files that the editor makes.

pub use rune_json::Value;
use std::fmt::Write;

/// Reads a text.
pub fn read(text: &[u8]) -> Result<Value, String> {
    let text = std::str::from_utf8(text).map_err(|_| "it is not text")?;
    rune_json::parse_owned(text).map_err(|why| why.to_string())
}

/// What a list in an object has, and nothing if there is none with that name.
pub fn list<'a>(of: &'a Value, name: &str) -> &'a [Value] {
    of.get(name).and_then(Value::as_array).unwrap_or_default()
}

/// A whole number in an object.
pub fn whole(of: &Value, name: &str) -> Option<i64> {
    of.get(name).and_then(Value::as_i64)
}

/// A text in an object.
pub fn text<'a>(of: &'a Value, name: &str) -> Option<&'a str> {
    of.get(name).and_then(Value::as_str)
}

// Writing

/// A number with as many digits as it needs.
pub fn number(value: f32) -> String {
    let short = format!("{value:.4}");
    let short = short.trim_end_matches('0').trim_end_matches('.');
    if short == "-0" { "0".to_owned() } else { short.to_owned() }
}

/// A text with its quotes.
pub fn quoted(text: &str) -> String {
    let mut out = String::from("\"");
    for letter in text.chars() {
        match letter {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            letter if letter < ' ' => _ = write!(out, "\\u{:04x}", letter as u32),
            letter => out.push(letter),
        }
    }
    out + "\""
}

/// An object or a list over several lines, or on one if it is short.
pub fn block(open: char, parts: &[String], close: char, deep: usize) -> String {
    let long: usize = parts.iter().map(|part| part.len() + 2).sum();
    if parts.is_empty() {
        format!("{open}{close}")
    } else if long < 90 && !parts.iter().any(|part| part.contains('\n')) {
        let space = if open == '{' { " " } else { "" };
        format!("{open}{space}{}{space}{close}", parts.join(", "))
    } else {
        let space = "  ".repeat(deep + 1);
        let parts: Vec<_> = parts.iter().map(|part| format!("{space}{part}")).collect();
        format!("{open}\n{}\n{}{close}", parts.join(",\n"), "  ".repeat(deep))
    }
}

/// An object that always has a line for each part.
pub fn object(parts: &[String], deep: usize) -> String {
    let space = "  ".repeat(deep + 1);
    format!("{{\n{space}{}\n{}}}", parts.join(&format!(",\n{space}")), "  ".repeat(deep))
}
