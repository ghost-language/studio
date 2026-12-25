//! How the files of maps are written: as JSON that somebody can read, with what is short on a
//! line of its own.

use rune_json::Value;

/// A list or an object that is no longer than this is written on one line.
const WIDE: usize = 96;

/// A value as text, with an end of line after it.
pub fn write(value: &Value) -> String {
    let mut out = String::new();
    put(value, 0, 0, &mut out);
    out.push('\n');
    out
}

/// The same on one line, or `None` if that is too long.
fn short(value: &Value) -> Option<String> {
    let text = match value {
        Value::Array(items) => {
            let items = items.iter().map(short).collect::<Option<Vec<_>>>()?;
            format!("[{}]", items.join(", "))
        }
        Value::Object(fields) if fields.is_empty() => "{}".to_owned(),
        Value::Object(fields) => {
            let field = |(name, value): &(String, Value)| {
                Some(format!("{}: {}", plain(&name.as_str().into()), short(value)?))
            };
            let fields = fields.iter().map(field).collect::<Option<Vec<_>>>()?;
            format!("{{ {} }}", fields.join(", "))
        }
        _ => return Some(plain(value)),
    };
    (text.len() <= WIDE).then_some(text)
}

fn plain(value: &Value) -> String {
    value.to_string()
}

fn put(value: &Value, deep: usize, before: usize, out: &mut String) {
    if let Some(text) = short(value).filter(|it| it.len() + before + deep * 2 <= WIDE) {
        out.push_str(&text);
        return;
    }
    let inside = "  ".repeat(deep + 1);
    let mut first = true;
    let mut next = |out: &mut String| {
        out.push_str(if std::mem::take(&mut first) { "\n" } else { ",\n" });
        out.push_str(&inside);
    };
    let end = match value {
        Value::Array(items) => {
            out.push('[');
            for item in items {
                next(out);
                put(item, deep + 1, 0, out);
            }
            ']'
        }
        Value::Object(fields) => {
            out.push('{');
            for (name, value) in fields {
                next(out);
                let name = format!("{}: ", plain(&name.as_str().into()));
                out.push_str(&name);
                put(value, deep + 1, name.len(), out);
            }
            '}'
        }
        _ => return out.push_str(&plain(value)),
    };
    out.push('\n');
    out.push_str(&"  ".repeat(deep));
    out.push(end);
}

// Reading.

/// What a list in an object has, and nothing if there is none with that name.
pub fn list<'a>(of: &'a Value, name: &str) -> &'a [Value] {
    of.get(name).and_then(Value::as_array).unwrap_or_default()
}

/// A text in an object.
pub fn word<'a>(of: &'a Value, name: &str) -> Option<&'a str> {
    of.get(name).and_then(Value::as_str)
}

/// A whole number in an object that is within what makes sense for it.
pub fn whole(of: &Value, name: &str, range: std::ops::RangeInclusive<i32>) -> Option<i32> {
    let it = of.get(name).and_then(Value::as_i64).and_then(|it| i32::try_from(it).ok());
    it.filter(|it| range.contains(it))
}

/// Something that is so or not.
pub fn is(of: &Value, name: &str, usual: bool) -> bool {
    of.get(name).and_then(Value::as_bool).unwrap_or(usual)
}

/// A name with a value, for an object.
pub fn entry(name: &str, value: impl Into<Value>) -> (String, Value) {
    (name.to_owned(), value.into())
}

/// The fields of an object that this version doesn't know, which stay in the file.
pub fn unknown(of: &Value, known: &[&str]) -> Vec<(String, Value)> {
    let fields = of.as_object().unwrap_or_default().iter();
    fields.filter(|it| !known.contains(&it.0.as_str())).cloned().collect()
}

/// Reads a file, and looks at its version.
pub fn read(text: &str, newest: i64) -> Result<Value, String> {
    let value = rune_json::parse_owned(text).map_err(|why| why.to_string())?;
    match value.get("version").and_then(Value::as_i64) {
        Some(version) if (1..=newest).contains(&version) => Ok(value),
        Some(_) => {
            Err("it was made with a newer Lumen Studio, and this one could lose something of it"
                .to_owned())
        }
        None => Err("it doesn't say its version".to_owned()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_short_stays_on_a_line() {
        let long = "x".repeat(60);
        let text = format!(
            "{{\"a\": [1, 2.5, true], \"b\": {{\"c\": \"d\\n\", \"e\": {{}}}}, \"rows\": [\"{long}\", \
             \"{long}\"], \"none\": null}}"
        );
        let value = rune_json::parse_owned(&text).unwrap();
        let written = write(&value);
        let expected = format!(
            "{{\n  \"a\": [1, 2.5, true],\n  \"b\": {{ \"c\": \"d\\n\", \"e\": {{}} }},\n  \
             \"rows\": [\n    \"{long}\",\n    \"{long}\"\n  ],\n  \"none\": null\n}}\n"
        );
        assert_eq!(written, expected);
        assert_eq!(rune_json::parse_owned(&written).unwrap(), value);
    }
}
