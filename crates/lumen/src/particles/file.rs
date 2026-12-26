//! Reads and writes a `.particles`, which is JSON that a person can read. It has the settings by
//! the names that a game uses for them, and only those that are not as they are at first.

use super::settings::{MOST, Playback, Range, SHAPES, Settings, Stop, evenly, in_order, is_even};
use crate::color::from_hex;
use crate::json::{self, Value, number, object, quoted};
use crate::paint::Blend;

/// The version of the format that is written.
pub const VERSION: i64 = 1;

/// How a file is called that has particles in it.
pub const ENDING: &str = "particles";

/// Settings as the text of their file.
pub fn write(settings: &Settings) -> String {
    let usual = Settings::default();
    let mut parts =
        vec!["\"format\": \"lumen-particles\"".to_owned(), format!("\"version\": {VERSION}")];
    let mut put = |name: &str, is_usual: bool, value: String| {
        if !is_usual {
            parts.push(format!("\"{name}\": {value}"));
        }
    };
    let list = |all: &[f32]| {
        format!("[{}]", all.iter().map(|it| number(*it)).collect::<Vec<_>>().join(", "))
    };
    let range = |[from, to]: Range| if from == to { number(from) } else { list(&[from, to]) };
    let s = settings;
    for (name, text) in [("image", &s.image), ("animation", &s.animation)] {
        put(name, text.is_none(), quoted(text.as_deref().unwrap_or_default()));
    }
    put("playback", s.playback == usual.playback, quoted(name_of(&Playback::NAMES, s.playback)));
    put("shape", s.shape == usual.shape, quoted(name_of(&SHAPES, s.shape)));
    put("rate", s.rate == usual.rate, number(s.rate));
    put("burst", s.burst == usual.burst, s.burst.to_string());
    put("max", s.max == usual.max, s.max.to_string());
    put("lifetime", s.lifetime == usual.lifetime, range(s.lifetime));
    put("area", s.area == usual.area, list(&s.area));
    put("direction", s.direction == usual.direction, number(s.direction));
    put("spread", s.spread == usual.spread, number(s.spread));
    put("speed", s.speed == usual.speed, range(s.speed));
    put("gravity", s.gravity == usual.gravity, list(&s.gravity));
    put("drag", s.drag == usual.drag, number(s.drag));
    put("turbulence", s.turbulence == usual.turbulence, number(s.turbulence));
    let is_usual = s.turbulence_size == usual.turbulence_size;
    put("turbulenceSize", is_usual, number(s.turbulence_size));
    put("rotation", s.rotation == usual.rotation, range(s.rotation));
    put("spin", s.spin == usual.spin, range(s.spin));
    put("sizes", s.sizes == usual.sizes, stops(&s.sizes, |size| number(*size)));
    put("sizeVariation", s.size_variation == usual.size_variation, number(s.size_variation));
    put("colors", s.colors == usual.colors, stops(&s.colors, |color| quoted(&color.hex())));
    put("blendMode", s.blend == usual.blend, quoted(name_of(&Blend::NAMES, s.blend)));
    put("trail", s.trail == usual.trail, number(s.trail));
    put("trailWidth", s.trail_width == usual.trail_width, number(s.trail_width));
    let below = s.sub_emitter.as_deref();
    put("subEmitter", below.is_none(), quoted(below.unwrap_or_default()));
    object(&parts, 0) + "\n"
}

/// Only the values if they follow each other evenly, and otherwise each with its moment.
fn stops<T>(stops: &[Stop<T>], write: impl Fn(&T) -> String) -> String {
    let is_even = is_even(stops);
    let one = |stop: &Stop<T>| match is_even {
        true => write(&stop.value),
        false => format!("[{}, {}]", number(stop.at), write(&stop.value)),
    };
    format!("[{}]", stops.iter().map(one).collect::<Vec<_>>().join(", "))
}

fn read_stops<T>(value: &Value, read: impl Fn(&Value) -> Option<T>) -> Option<Vec<Stop<T>>> {
    let Some(list) = value.as_array() else { return Some(evenly([read(value)?])) };
    if !list.iter().any(|it| it.as_array().is_some()) {
        return Some(evenly(list.iter().map(read).collect::<Option<Vec<_>>>()?));
    }
    let stop = |it: &Value| match it.as_array()? {
        [at, value] => Some(Stop { at: float(at)?, value: read(value)? }),
        _ => None,
    };
    Some(in_order(list.iter().map(stop).collect::<Option<Vec<_>>>()?))
}

/// What one of a few things is called.
pub fn name_of<T: PartialEq>(names: &[(&'static str, T)], it: T) -> &'static str {
    names.iter().find(|(_, known)| *known == it).map_or("", |(name, _)| name)
}

fn float(value: &Value) -> Option<f32> {
    value.as_f64().map(|it| it as f32).filter(|it| it.is_finite())
}

fn numbers(value: &Value) -> Option<Vec<f32>> {
    match value.as_array() {
        Some(list) => list.iter().map(float).collect(),
        None => Some(vec![float(value)?]),
    }
}

/// Reads the text of a file. A setting that is wrong stays as it is at first.
pub fn read(text: &[u8]) -> Result<Settings, String> {
    let of = json::read(text)?;
    if json::text(&of, "format") != Some("lumen-particles") {
        return Err("it has no particles of Lumen in it".to_owned());
    }
    if json::whole(&of, "version").is_none_or(|version| version > VERSION) {
        return Err("it was made with a newer version of Lumen".to_owned());
    }
    let usual = Settings::default();
    let one = |name: &str, or: f32, least: f32| {
        of.get(name).and_then(float).filter(|it| *it >= least).unwrap_or(or)
    };
    let count = |name: &str, or: usize| {
        json::whole(&of, name).and_then(|it| usize::try_from(it).ok()).unwrap_or(or).min(MOST)
    };
    let several = |name: &str| of.get(name).and_then(numbers);
    let range = |name: &str, or: Range, least: f32| match several(name).as_deref() {
        Some([one]) if *one >= least => [*one; 2],
        Some([from, to]) if from.min(*to) >= least => [from.min(*to), from.max(*to)],
        _ => or,
    };
    let pair = |name: &str, or: [f32; 2]| match several(name).as_deref() {
        Some([x, y]) => [*x, *y],
        _ => or,
    };
    fn choice<T: Copy>(of: &Value, name: &str, names: &[(&str, T)], or: T) -> T {
        let word = json::text(of, name);
        names.iter().find(|(known, _)| Some(*known) == word).map_or(or, |(_, it)| *it)
    }
    let word = |name: &str| json::text(&of, name).filter(|it| !it.is_empty()).map(str::to_owned);
    let color = |value: &Value| from_hex(value.as_str()?);
    let colors = of.get("colors").and_then(|it| read_stops(it, color));
    let size = |value: &Value| float(value).filter(|size| *size >= 0.0);
    let sizes = of.get("sizes").and_then(|it| read_stops(it, size));
    const ANY: f32 = f32::MIN;
    Ok(Settings {
        image: word("image"),
        animation: word("animation"),
        playback: choice(&of, "playback", &Playback::NAMES, usual.playback),
        shape: choice(&of, "shape", &SHAPES, usual.shape),
        rate: one("rate", usual.rate, 0.0),
        burst: count("burst", usual.burst),
        max: count("max", usual.max),
        lifetime: range("lifetime", usual.lifetime, 0.0),
        area: pair("area", usual.area),
        direction: one("direction", usual.direction, ANY),
        spread: one("spread", usual.spread, ANY),
        speed: range("speed", usual.speed, ANY),
        gravity: pair("gravity", usual.gravity),
        drag: one("drag", usual.drag, 0.0),
        turbulence: one("turbulence", usual.turbulence, 0.0),
        turbulence_size: one("turbulenceSize", usual.turbulence_size, 1.0),
        rotation: range("rotation", usual.rotation, ANY),
        spin: range("spin", usual.spin, ANY),
        sizes: sizes.unwrap_or(usual.sizes),
        size_variation: one("sizeVariation", usual.size_variation, 0.0).min(1.0),
        colors: colors.filter(|it| !it.is_empty()).unwrap_or(usual.colors),
        blend: choice(&of, "blendMode", &Blend::NAMES, usual.blend),
        trail: one("trail", usual.trail, 0.0),
        trail_width: one("trailWidth", usual.trail_width, 0.0),
        sub_emitter: word("subEmitter"),
    })
}

#[cfg(test)]
mod tests {
    use super::super::settings::ALL;
    use super::*;
    use crate::canvas::Shape;
    use crate::color::Color;

    fn all() -> Settings {
        Settings {
            image: Some("art/\"spark\".sprite".to_owned()),
            animation: Some("burn".to_owned()),
            playback: Playback::Lifetime,
            shape: Shape::Glow,
            rate: 12.5,
            burst: 7,
            max: 300,
            lifetime: [0.25, 2.0],
            area: [10.0, 0.0],
            direction: 1.25,
            spread: 0.5,
            speed: [40.0, 40.0],
            gravity: [0.0, -98.1],
            drag: 0.75,
            turbulence: 40.0,
            turbulence_size: 80.0,
            rotation: [-1.0, 1.0],
            spin: [2.0; 2],
            sizes: evenly([4.0, 12.0, 0.0]),
            size_variation: 0.4,
            colors: vec![
                Stop { at: 0.0, value: Color::rgb(255, 136, 0) },
                Stop { at: 0.25, value: Color::BLACK.clear() },
            ],
            blend: Blend::Add,
            trail: 0.3,
            trail_width: 0.5,
            sub_emitter: Some("sparks.particles".to_owned()),
        }
    }

    #[test]
    fn what_is_written_is_read_again() {
        assert!(write(&all()).contains("\"sizes\": [4, 12, 0]"));
        assert!(write(&all()).contains("[[0, \"#ff8800ff\"], [0.25, \"#00000000\"]]"));
        for settings in [Settings::default(), all()] {
            assert_eq!(read(write(&settings).as_bytes()), Ok(settings));
        }
        assert_eq!(
            write(&Settings { rate: 20.0, ..Settings::default() }),
            "{\n  \"format\": \"lumen-particles\",\n  \"version\": 1,\n  \"rate\": 20\n}\n"
        );
    }

    #[test]
    fn every_setting_is_in_the_file_and_goes_over() {
        let text = write(&all());
        let mut taken = Settings::default();
        for (name, take) in ALL {
            assert!(text.contains(&format!("\"{name}\": ")), "{name}");
            let before = taken.clone();
            take(&mut taken, &all());
            assert_ne!(taken, before, "{name}");
        }
        assert_eq!(taken, all());
    }

    #[test]
    fn what_is_wrong_is_as_at_first() {
        let start = "{ \"format\": \"lumen-particles\", \"version\": 1, ";
        let usual = Settings::default();
        for wrong in [
            "\"rate\": -1",
            "\"rate\": \"many\"",
            "\"lifetime\": [1, 2, 3]",
            "\"lifetime\": -1",
            "\"sizes\": [1, -1]",
            "\"colors\": [\"red\"]",
            "\"colors\": []",
            "\"colors\": [[0, \"#fff\"], \"#000\"]",
            "\"blendMode\": \"xor\"",
            "\"max\": -5",
            "\"trail\": -1",
            "\"turbulenceSize\": 0",
        ] {
            assert_eq!(read(format!("{start}{wrong} }}").as_bytes()), Ok(usual.clone()), "{wrong}");
        }
        let sizes = read(format!("{start}\"sizes\": [[2, 1], [0.5, 4]] }}").as_bytes());
        let sizes = sizes.unwrap().sizes;
        assert_eq!(sizes, [Stop { at: 0.5, value: 4.0 }, Stop { at: 1.0, value: 1.0 }]);
        let turned = read(format!("{start}\"speed\": [9, 3] }}").as_bytes()).unwrap();
        assert_eq!(turned.speed, [3.0, 9.0]);
        assert_eq!(read(b"{}").unwrap_err(), "it has no particles of Lumen in it");
        let newer = write(&usual).replace("\"version\": 1", "\"version\": 2");
        assert_eq!(
            read(newer.as_bytes()).unwrap_err(),
            "it was made with a newer version of Lumen"
        );
    }
}
