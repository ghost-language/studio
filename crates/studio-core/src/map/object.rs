//! What is on a map that isn't a tile: points, boxes and polygons, and what is known of them.

use rune_json::Value;

use super::model::Map;
use super::shape::{corners_in, written};
use super::text::{entry, unknown, word};
use crate::sprite::Area;

const KNOWN_OF_OBJECT: [&str; 8] =
    ["name", "kind", "x", "y", "width", "height", "corners", "values"];
/// The most corners of a polygon on a map.
pub const MOST_POINTS: usize = 64;

type Fields = Vec<(String, Value)>;

/// Something that an object is said to have.
#[derive(Clone, Debug, PartialEq)]
pub enum MapValue {
    /// `true` or `false`
    Is(bool),
    /// A number.
    Number(f64),
    /// A text.
    Text(String),
    /// Another object of the map, by its name.
    Object(String),
}

impl MapValue {
    /// What somebody has typed: a number if it is one, `true` or `false`, and else a text.
    pub fn typed(text: &str) -> MapValue {
        match text.trim() {
            "true" => MapValue::Is(true),
            "false" => MapValue::Is(false),
            it => match it.parse::<f64>() {
                Ok(number) if number.is_finite() => MapValue::Number(number),
                _ => MapValue::Text(text.to_owned()),
            },
        }
    }

    /// As it is typed.
    pub fn text(&self) -> String {
        match self {
            MapValue::Is(is) => is.to_string(),
            MapValue::Number(number) => number.to_string(),
            MapValue::Text(text) | MapValue::Object(text) => text.clone(),
        }
    }

    pub(super) fn json(&self) -> Value {
        match self {
            MapValue::Is(is) => (*is).into(),
            MapValue::Number(number) => number_json(*number),
            MapValue::Text(text) => text.as_str().into(),
            MapValue::Object(name) => vec![entry("object", name.as_str())].into(),
        }
    }

    pub(super) fn of(value: &Value) -> Option<MapValue> {
        value
            .as_bool()
            .map(MapValue::Is)
            .or_else(|| value.as_f64().map(MapValue::Number))
            .or_else(|| value.as_str().map(|it| MapValue::Text(it.to_owned())))
            .or_else(|| word(value, "object").map(|it| MapValue::Object(it.to_owned())))
    }
}

/// A whole number without a point.
fn number_json(number: f64) -> Value {
    if number.fract() == 0.0 && number.abs() < 1e15 {
        (number as i64).into()
    } else {
        number.into()
    }
}

/// A point, a box or a polygon on a map, for something that isn't a tile: where a player starts,
/// or where a door leads.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MapObject {
    /// What this one is called.
    pub name: String,
    /// What it is, such as `door`.
    pub kind: String,
    /// Where it is, in pixels.
    pub at: [i32; 2],
    /// How large it is, and nothing for a point.
    pub size: [i32; 2],
    /// The corners of a polygon, from where it is. Without any it is a box or a point.
    pub corners: Vec<[i32; 2]>,
    /// What else is to be known of it.
    pub values: Vec<(String, MapValue)>,
    /// What this version doesn't know of it, which stays in the file.
    pub rest: Vec<(String, Value)>,
}

impl MapObject {
    /// Whether it is a point.
    pub fn is_point(&self) -> bool {
        self.size == [0, 0]
    }

    /// The box that it is.
    pub fn area(&self) -> Area {
        Area { x: self.at[0], y: self.at[1], w: self.size[0], h: self.size[1] }
    }

    /// Its corners on the map: those of the polygon, or of the box.
    pub fn outline(&self) -> Vec<[i32; 2]> {
        let ([x, y], [w, h]) = (self.at, self.size);
        if self.corners.is_empty() {
            return vec![[x, y], [x + w, y], [x + w, y + h], [x, y + h]];
        }
        self.corners.iter().map(|it| [x + it[0], y + it[1]]).collect()
    }

    /// Whether a place is in it.
    pub fn has(&self, [x, y]: [f32; 2]) -> bool {
        let corners = self.outline();
        let next = corners.iter().cycle().skip(1);
        // A line to the right goes over its edge an odd number of times.
        let is_over = |(a, b): &(&[i32; 2], &[i32; 2])| {
            let ([ax, ay], [bx, by]) = (a.map(|it| it as f32), b.map(|it| it as f32));
            (ay > y) != (by > y) && x < ax + (y - ay) / (by - ay) * (bx - ax)
        };
        corners.iter().zip(next).filter(is_over).count() % 2 == 1
    }

    /// Has it be a polygon with corners that are given as places on the map.
    pub fn set_outline(&mut self, corners: &[[i32; 2]]) {
        let end = |side: usize, is_first: bool| {
            let all = corners.iter().map(|it| it[side]);
            if is_first { all.min() } else { all.max() }.unwrap_or(0)
        };
        self.at = [0, 1].map(|side| end(side, true));
        self.size = [0, 1].map(|side| (end(side, false) - self.at[side]).max(1));
        self.corners = corners.iter().map(|it| [0, 1].map(|at| it[at] - self.at[at])).collect();
    }

    /// Makes it another size. A polygon is stretched.
    pub fn resize(&mut self, size: [i32; 2]) {
        let part = |it: i32, side: usize| {
            (f64::from(it) * f64::from(size[side]) / f64::from(self.size[side].max(1))).round()
        };
        for it in &mut self.corners {
            *it = [0, 1].map(|side| part(it[side], side) as i32);
        }
        self.size = size;
        if self.is_point() {
            self.corners.clear();
        }
    }

    pub(super) fn write(&self) -> Value {
        let mut all = vec![entry("name", self.name.as_str()), entry("kind", self.kind.as_str())];
        all.extend([entry("x", self.at[0]), entry("y", self.at[1])]);
        if !self.is_point() {
            all.extend([entry("width", self.size[0]), entry("height", self.size[1])]);
        }
        if !self.corners.is_empty() {
            all.push(entry("corners", written(&self.corners)));
        }
        if !self.values.is_empty() {
            let values = self.values.iter().map(|(name, it)| (name.clone(), it.json()));
            all.push(entry("values", values.collect::<Fields>()));
        }
        all.extend(self.rest.iter().cloned());
        Value::from(all)
    }

    pub(super) fn read(from: &Value) -> MapObject {
        let number = |name: &str| {
            let it = from.get(name).and_then(Value::as_f64).unwrap_or(0.0);
            it.round().clamp(-1e6, 1e6) as i32
        };
        let values = from.get("values").and_then(Value::as_object).unwrap_or_default().iter();
        MapObject {
            name: word(from, "name").unwrap_or_default().to_owned(),
            kind: word(from, "kind").unwrap_or_default().to_owned(),
            at: [number("x"), number("y")],
            size: [number("width").max(0), number("height").max(0)],
            corners: word(from, "corners").and_then(corners_in).unwrap_or_default(),
            values: values
                .filter_map(|(name, it)| Some((name.clone(), MapValue::of(it)?)))
                .collect(),
            rest: unknown(from, &KNOWN_OF_OBJECT),
        }
    }
}

impl Map {
    /// The first object of a name.
    pub fn object_named(&self, name: &str) -> Option<&MapObject> {
        let mut all = self.layers.iter().flat_map(|it| it.objects());
        all.find(|it| !name.is_empty() && it.name == name)
    }

    /// Gives an object another name. What leads to it still does.
    pub fn rename_object(&mut self, layer: usize, object: usize, name: &str) {
        let objects = self.layers.get_mut(layer).and_then(|it| it.objects_mut());
        let Some(it) = objects.and_then(|it| it.get_mut(object)) else { return };
        let was = std::mem::replace(&mut it.name, name.to_owned());
        if was.is_empty() || name.is_empty() || self.object_named(&was).is_some() {
            return;
        }
        let link = MapValue::Object(was);
        for layer in &mut self.layers {
            let has_link = |it: &MapObject| it.values.iter().any(|it| it.1 == link);
            if !layer.objects().iter().any(has_link) {
                continue;
            }
            for it in layer.objects_mut().into_iter().flatten().flat_map(|it| &mut it.values) {
                if it.1 == link {
                    it.1 = MapValue::Object(name.to_owned());
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_polygon_keeps_its_shape() {
        let mut lake = MapObject::default();
        lake.set_outline(&[[10, 10], [30, 10], [10, 30]]);
        assert_eq!((lake.at, lake.size), ([10, 10], [20, 20]));
        assert!(lake.has([12.0, 12.0]) && !lake.has([28.0, 28.0]) && !lake.has([5.0, 12.0]));
        lake.resize([40, 10]);
        assert_eq!(lake.outline(), [[10, 10], [50, 10], [10, 20]]);
        assert_eq!(MapObject::read(&lake.write()), lake);
        lake.resize([0, 0]);
        assert!(lake.is_point() && lake.corners.is_empty());
    }

    #[test]
    fn a_link_follows_the_name_of_an_object() {
        let mut map = Map::new([4, 4], [16, 16]);
        let mut layer = Map::object_layer("things");
        let named = |name: &str| MapObject { name: name.to_owned(), ..MapObject::default() };
        let mut switch = named("switch");
        let link = MapValue::Object("gate".to_owned());
        switch.values.push(("opens".to_owned(), link.clone()));
        assert_eq!(MapObject::read(&switch.write()), switch);
        layer.objects_mut().unwrap().extend([switch, named("gate"), named("gate")]);
        map.layers.push(layer);
        let opens = |map: &Map| map.layers[0].objects()[0].values[0].1.clone();
        // There is still one that has the name.
        map.rename_object(0, 2, "door");
        assert_eq!(opens(&map), link);
        map.rename_object(0, 1, "portal");
        assert_eq!(opens(&map), MapValue::Object("portal".to_owned()));
        assert_eq!(map.object_named("portal").map(|it| it.name.as_str()), Some("portal"));
        assert!(map.object_named("").is_none());
    }
}
