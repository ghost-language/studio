//! Reads maps that were made with Tiled and exported as JSON.

use std::collections::BTreeMap;
use std::rc::Rc;

use rune_json::Value;

use super::model::{Cell, Content, MAP_ENDING, MOST_PARALLAX, Map, MapLayer, NO_TINT, Turn};
use super::object::{MOST_POINTS, MapObject, MapValue};
use super::shape::{MOST_CORNERS, TileShape};
use super::text::{is, list, whole, word};
use super::tiles::{Moving, TILES_ENDING, TileSet};
use crate::sprite::color;

/// Whether a text is such a map.
pub fn is_tiled(text: &str) -> bool {
    text.contains("\"tiledversion\"") && rune_json::parse_owned(text).is_ok()
}

struct Set {
    first: u32,
    path: String,
}

/// A map from Tiled as one of ours, and what is known of its sheets by their paths, which begin
/// where the map is. `read` answers the text of another file that it names.
pub fn from_tiled(
    text: &str,
    read: impl Fn(&str) -> Option<String>,
) -> Result<(Map, Vec<(String, TileSet)>), String> {
    let from = rune_json::parse_owned(text).map_err(|why| why.to_string())?;
    if word(&from, "orientation") != Some("orthogonal") {
        return Err("only orthogonal maps are supported".to_owned());
    }
    if is(&from, "infinite", false) {
        return Err("infinite maps aren't supported. In Tiled, turn off Infinite in the map's \
            properties"
            .to_owned());
    }
    let side = |name: &str| {
        whole(&from, name, 1..=super::MOST_TILES)
            .ok_or_else(|| format!("its `{name}` can't be right"))
    };
    let size = [side("width")?, side("height")?];
    let mut map = Map::new(size, [side("tilewidth")?, side("tileheight")?]);
    let (mut sets, mut known) = (Vec::new(), Vec::new());
    for it in list(&from, "tilesets") {
        let first = whole(it, "firstgid", 1..=i32::MAX).unwrap_or(1) as u32;
        let other = word(it, "source").map(|source| {
            let wrong = || {
                format!("it uses `{source}`, which can't be read. In Tiled, embed it in the map")
            };
            let set = read(source).and_then(|it| rune_json::parse_owned(&it).ok());
            Ok::<_, String>((set.ok_or_else(wrong)?, source))
        });
        let other = other.transpose()?;
        let folder = other.as_ref().and_then(|it| it.1.rsplit_once('/')).map_or("", |it| it.0);
        let (picture, set) = set_of(other.as_ref().map_or(it, |it| &it.0), folder)?;
        let path = with_ending(&picture, TILES_ENDING);
        sets.push(Set { first, path: path.clone() });
        if known.iter().all(|(it, _)| *it != path) {
            known.push((path, set));
        }
    }
    sets.sort_by_key(|it| it.first);
    let mut names = BTreeMap::new();
    name_objects(&from, &mut names);
    add_layers(&from, &mut map, &Known { sets, names }, true, 1.0)?;
    Ok((map, known))
}

/// What the layers speak of: the sheets, and the names of objects by their numbers.
struct Known {
    sets: Vec<Set>,
    names: BTreeMap<i64, String>,
}

fn name_objects(from: &Value, names: &mut BTreeMap<i64, String>) {
    for layer in list(from, "layers") {
        name_objects(layer, names);
        let named = |it: &Value| Some((it.get("id")?.as_i64()?, word(it, "name")?.to_owned()));
        names.extend(list(layer, "objects").iter().filter_map(named));
    }
}

/// The path of a file with another ending.
fn with_ending(path: &str, ending: &str) -> String {
    let name = path.rfind('/').map_or(0, |it| it + 1);
    let end = path[name..].rfind('.').map_or(path.len(), |it| name + it);
    format!("{}.{ending}", &path[..end])
}

/// The name that a map from Tiled gets as one of ours.
pub fn name_of(path: &str) -> String {
    with_ending(path, MAP_ENDING)
}

fn set_of(from: &Value, folder: &str) -> Result<(String, TileSet), String> {
    let picture = word(from, "image").ok_or(
        "tilesets made from a collection of images aren't \
        supported",
    )?;
    let picture =
        if folder.is_empty() { picture.to_owned() } else { format!("{folder}/{picture}") };
    let side = |name: &str| whole(from, name, 1..=1024).unwrap_or(16);
    // The file of the sheet is beside the picture.
    let name = picture.rsplit_once('/').map_or(&*picture, |it| it.1);
    let mut set = TileSet::new(name, [side("tilewidth"), side("tileheight")]);
    set.margin = whole(from, "margin", 0..=1024).unwrap_or(0);
    set.spacing = whole(from, "spacing", 0..=1024).unwrap_or(0);
    for it in list(from, "tiles") {
        let Some(tile) = whole(it, "id", 0..=i32::MAX).map(|it| it as u32) else { continue };
        if let Some(first) = it.get("objectgroup").and_then(|it| list(it, "objects").first()) {
            set.set_shape(tile, Some(&shape_of(first, set.tile)));
        }
        let frame = |it: &Value| whole(it, "tileid", 0..=i32::MAX).map(|it| it as u32);
        let frames: Vec<u32> = list(it, "animation").iter().filter_map(frame).collect();
        if !frames.is_empty() {
            let time = whole(&list(it, "animation")[0], "duration", 1..=i32::MAX);
            set.moving.insert(tile, Moving { frames, time: time.unwrap_or(100) as u32 });
        }
        let values = values(it, &BTreeMap::new());
        if !values.is_empty() {
            set.values.insert(tile, values);
        }
    }
    Ok((picture, set))
}

/// What is in the way of a tile, of which ours have a single part.
fn shape_of(from: &Value, tile: [i32; 2]) -> TileShape {
    let number = |of: &Value, name: &str| of.get(name).and_then(Value::as_f64).unwrap_or(0.0);
    let [x, y] = ["x", "y"].map(|it| number(from, it));
    let [w, h] = ["width", "height"].map(|it| number(from, it));
    let mut corners: Vec<[f64; 2]> = vec![[x, y], [x + w, y], [x + w, y + h], [x, y + h]];
    let polygon = list(from, "polygon");
    if polygon.len() > 2 {
        corners = polygon.iter().map(|it| [x + number(it, "x"), y + number(it, "y")]).collect();
    } else if w <= 0.0 || h <= 0.0 {
        return TileShape::default();
    }
    let on_it = |it: [f64; 2]| [0, 1].map(|side| (it[side].round() as i32).clamp(0, tile[side]));
    let mut shape = TileShape {
        corners: corners.into_iter().map(on_it).take(MOST_CORNERS).collect(),
        is_platform: false,
    };
    if shape.corners == TileShape::default().outline(tile) {
        shape.corners.clear();
    }
    shape
}

fn values(from: &Value, names: &BTreeMap<i64, String>) -> Vec<(String, MapValue)> {
    let value = |it: &Value| {
        let value = it.get("value")?;
        let is_link = word(it, "type") == Some("object");
        let link = value.as_i64().filter(|_| is_link).and_then(|it| names.get(&it));
        let value = link.cloned().map(MapValue::Object).or_else(|| MapValue::of(value))?;
        Some((word(it, "name")?.to_owned(), value))
    };
    list(from, "properties").iter().filter_map(value).collect()
}

fn add_layers(
    from: &Value,
    map: &mut Map,
    known: &Known,
    is_visible: bool,
    opacity: f64,
) -> Result<(), String> {
    for it in list(from, "layers") {
        let name = word(it, "name").unwrap_or("Layer");
        let is_visible = is_visible && is(it, "visible", true);
        let opacity = opacity * it.get("opacity").and_then(Value::as_f64).unwrap_or(1.0);
        let mut layers = match word(it, "type") {
            Some("group") => {
                add_layers(it, map, known, is_visible, opacity)?;
                continue;
            }
            Some("tilelayer") => tile_layers(it, name, map, &known.sets)?,
            Some("objectgroup") => vec![objects(it, name, &known.names)],
            // There is nothing like a picture as a layer.
            _ => continue,
        };
        for layer in &mut layers {
            layer.name = map.free_name(name);
            layer.is_visible = is_visible;
            layer.is_locked = is(it, "locked", false);
            layer.opacity = (opacity.clamp(0.0, 1.0) * 255.0).round() as u8;
            layer.tint = word(it, "tintcolor").and_then(color).unwrap_or(NO_TINT);
            layer.parallax = ["parallaxx", "parallaxy"].map(|side| {
                let part = it.get(side).and_then(Value::as_f64).unwrap_or(1.0);
                ((part * 100.0).round() as i32).clamp(0, MOST_PARALLAX)
            });
            map.layers.push(layer.clone());
        }
    }
    Ok(())
}

/// A layer for each sheet that one from Tiled uses, as ours have a single one.
fn tile_layers(from: &Value, name: &str, map: &Map, sets: &[Set]) -> Result<Vec<MapLayer>, String> {
    let data = from.get("data").and_then(Value::as_array).ok_or_else(|| {
        format!(
            "the layer `{name}` is compressed. In Tiled, set the map's Tile Layer Format to \
            CSV"
        )
    })?;
    let width = map.size[0] as usize;
    let mut found: BTreeMap<usize, Vec<Vec<Cell>>> = BTreeMap::new();
    for (at, it) in data.iter().enumerate() {
        let Some(number) = it.as_i64().and_then(|it| u32::try_from(it).ok()) else { continue };
        let tile = number & 0x0fff_ffff;
        let set = sets.iter().rposition(|it| it.first <= tile).filter(|_| tile > 0);
        let Some(set) = set else { continue };
        let [h, v, d] = [31, 30, 29].map(|bit| number >> bit & 1 == 1);
        // Tiled changes across and down first, and mirrors then.
        let turn = if d { Turn { x: v, y: !h, z: true } } else { Turn { x: h, y: v, z: false } };
        let rows = found
            .entry(set)
            .or_insert_with(|| vec![vec![Cell::EMPTY; width]; map.size[1] as usize]);
        if let Some(row) = rows.get_mut(at / width) {
            row[at % width] = Cell::new(tile - sets[set].first).turned(turn);
        }
    }
    let first = sets.first().map_or("", |it| &it.path);
    if found.is_empty() {
        return Ok(vec![map.tile_layer(name, first)]);
    }
    let layer = |(set, all): (usize, Vec<Vec<Cell>>)| {
        let mut layer = map.tile_layer(name, &sets[set].path);
        if let Content::Tiles { rows, .. } = &mut layer.content {
            *rows = Rc::new(all.into_iter().map(Rc::new).collect());
        }
        layer
    };
    Ok(found.into_iter().map(layer).collect())
}

fn objects(from: &Value, name: &str, names: &BTreeMap<i64, String>) -> MapLayer {
    let mut layer = Map::object_layer(name);
    if let Some(objects) = layer.objects_mut() {
        for it in list(from, "objects") {
            let number = |of: &Value, name: &str| {
                of.get(name).and_then(Value::as_f64).unwrap_or(0.0).round() as i32
            };
            let mut object = MapObject {
                name: word(it, "name").unwrap_or_default().to_owned(),
                kind: word(it, "class").or(word(it, "type")).unwrap_or_default().to_owned(),
                at: [number(it, "x"), number(it, "y")],
                size: [number(it, "width"), number(it, "height")],
                values: values(it, names),
                ..MapObject::default()
            };
            // One that is a tile stands on its place, and doesn't hang from it.
            if it.get("gid").is_some() {
                object.at[1] -= object.size[1];
            }
            let [closed, open] = ["polygon", "polyline"].map(|name| list(it, name));
            let corners = closed.iter().chain(open).take(MOST_POINTS);
            let corners = corners.map(|it| ["x", "y"].map(|name| number(it, name)));
            let corners: Vec<_> =
                corners.map(|[x, y]| [object.at[0] + x, object.at[1] + y]).collect();
            if !corners.is_empty() {
                object.set_outline(&corners);
            }
            // A line that isn't closed is only the box around it here.
            if closed.len() < 3 {
                object.corners.clear();
            }
            objects.push(object);
        }
    }
    layer
}

#[cfg(test)]
mod tests {
    use super::*;

    const TOWN: &str = r##"{ "tiledversion": "1.10", "orientation": "orthogonal", "infinite": false,
        "width": 3, "height": 1, "tilewidth": 16, "tileheight": 16,
        "tilesets": [
            { "firstgid": 1, "image": "../art/town.png", "tilewidth": 16, "tileheight": 16,
              "tiles": [
                { "id": 5, "objectgroup": { "objects": [{ "x": 0, "y": 8, "width": 16, "height": 8.2 }] } },
                { "id": 6, "objectgroup": { "objects": [{ "x": 0, "y": 16,
                  "polygon": [{ "x": 0, "y": 0 }, { "x": 16, "y": -16 }, { "x": 16, "y": 0 }] }] } },
                { "id": 2, "objectgroup": { "objects": [{ "x": 0 }] } },
                { "id": 4, "animation": [{ "tileid": 4, "duration": 90 }, { "tileid": 5, "duration": 90 }],
                  "properties": [{ "name": "wet", "type": "bool", "value": true }] } ] },
            { "firstgid": 101, "source": "sets/inn.tsj" } ],
        "layers": [
            { "type": "tilelayer", "name": "ground", "opacity": 0.5, "parallaxx": 0.25, "tintcolor": "#ff8800", "data": [3, 2147483652, 102] },
            { "type": "group", "visible": false, "layers": [
                { "type": "objectgroup", "name": "things", "objects": [
                    { "id": 7, "name": "inn", "type": "door", "x": 16.2, "y": 0, "width": 16, "height": 24,
                      "properties": [{ "name": "to", "value": "inn.map" }] },
                    { "name": "a", "x": 10, "y": 10, "polygon": [{ "x": 0, "y": 0 }, { "x": 5, "y": -3 }, { "x": 5, "y": 0 }],
                      "properties": [{ "name": "leads", "type": "object", "value": 7 }] } ] } ] } ] }"##;

    fn read(name: &str) -> Option<String> {
        let set = r#"{ "image": "inn.png", "tilewidth": 16, "tileheight": 16, "margin": 1 }"#;
        (name == "sets/inn.tsj").then(|| set.to_owned())
    }

    #[test]
    fn a_map_from_tiled_becomes_one_of_ours() {
        let (map, sets) = from_tiled(TOWN, read).unwrap();
        let names: Vec<_> = map.layers.iter().map(|it| (&*it.name, it.tiles())).collect();
        let expected = [
            ("ground", Some("../art/town.tiles")),
            ("ground 2", Some("sets/inn.tiles")),
            ("things", None),
        ];
        assert_eq!(names, expected);
        assert_eq!(map.layers[0].cell([0, 0]), Cell::new(2));
        let mirrored = Turn { x: true, ..Turn::default() };
        assert_eq!(map.layers[0].cell([1, 0]), Cell::new(3).turned(mirrored));
        assert_eq!(map.layers[1].cell([2, 0]), Cell::new(1));
        assert_eq!((map.layers[0].opacity, map.layers[2].is_visible), (128, false));
        let door = &map.layers[2].objects()[0];
        assert_eq!((door.at, &*door.kind, door.values.len()), ([16, 0], "door", 1));
        let field = &map.layers[2].objects()[1];
        assert_eq!(field.outline(), [[10, 10], [15, 7], [15, 10]]);
        assert_eq!(field.values, [("leads".to_owned(), MapValue::Object("inn".to_owned()))]);
        assert_eq!(map.layers[0].tint, [255, 136, 0, 255]);
        assert_eq!((map.layers[0].parallax, map.layers[2].parallax), ([25, 100], [100, 100]));
        assert_eq!(sets[0].1.picture, "town.png");
        assert_eq!(sets[0].1.shapes[&5], [[0, 8], [16, 8], [16, 16], [0, 16]]);
        assert_eq!(sets[0].1.shapes[&6], [[0, 16], [16, 0], [16, 16]]);
        assert!(sets[0].1.solid.contains(&2) && sets[0].1.moving.contains_key(&4));
        assert_eq!(sets[1].1.margin, 1);
        assert_eq!(name_of("maps.old/town.json"), "maps.old/town.map");
    }

    #[test]
    fn turned_tiles_are_turned_the_same_way() {
        // As Tiled says it: across and down change first, then left and right, then up and down.
        for number in 0..8_u32 {
            let [h, v, d] = [2, 1, 0].map(|bit| number >> bit & 1 == 1);
            let data = format!("[{}, 0, 0]", number << 29 | 1);
            let text = TOWN.replace("[3, 2147483652, 102]", &data);
            let turn = from_tiled(&text, read).unwrap().0.layers[0].cell([0, 0]).turn();
            for [x, y] in [[0, 0], [1, 0], [0, 1], [1, 1]] {
                let (tx, ty) = (if h { 1 - x } else { x }, if v { 1 - y } else { y });
                let seen = if d { [ty, tx] } else { [tx, ty] };
                assert_eq!(turn.source([x, y], [2, 2]), seen, "{number}");
            }
        }
    }

    #[test]
    fn it_says_what_to_do_in_tiled() {
        let why = |from: &str, to: &str| from_tiled(&TOWN.replace(from, to), read).unwrap_err();
        assert!(why("\"infinite\": false", "\"infinite\": true").starts_with("infinite maps"));
        assert_eq!(
            why("[3, 2147483652, 102]", "\"eJw=\""),
            "the layer `ground` is compressed. In Tiled, set the map's Tile Layer Format to CSV"
        );
        assert!(why("inn.tsj", "inn.tsx").contains("embed it in the map"));
        assert!(is_tiled(TOWN) && !is_tiled("{}"));
    }
}
