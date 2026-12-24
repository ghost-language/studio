//! What is known of the tiles in a picture, and its file.
//!
//! A `.tiles` is JSON beside the picture. Every map that uses the picture shares it, so a tile is
//! made solid once and not in each level.

use std::collections::{BTreeMap, BTreeSet};

use rune_json::Value;

use super::model::MapValue;
use super::patch::Sides;
use super::shape::TileShape;
use super::text::{self, entry, list, unknown, whole, word};
use crate::sprite::{Area, Lattice, Rgba, color, hex};

/// How the files of sheets end.
pub const TILES_ENDING: &str = "tiles";

const VERSION: i64 = 1;
const KNOWN: [&str; 13] = [
    "version",
    "picture",
    "width",
    "height",
    "margin",
    "spacing",
    "solid",
    "shapes",
    "platforms",
    "flags",
    "animations",
    "terrains",
    "values",
];

/// A tile that shows others, one after the other, such as water.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Moving {
    /// The tiles that are shown.
    pub frames: Vec<u32>,
    /// How long each is, in milliseconds.
    pub time: u32,
}

/// Tiles that belong together and have edges, such as those of a path.
#[derive(Clone, Debug, PartialEq)]
pub struct Terrain {
    /// What it is called.
    pub name: String,
    /// What it is marked with.
    pub color: Rgba,
    /// Its tiles, and on which sides each goes on.
    pub tiles: BTreeMap<u32, Sides>,
}

/// Something that tiles are or aren't, such as `ladder` or `water`, which a game asks for.
#[derive(Clone, Debug, PartialEq)]
pub struct Flag {
    /// What it is called.
    pub name: String,
    /// What it is marked with.
    pub color: Rgba,
    /// The tiles that have it.
    pub tiles: BTreeSet<u32>,
}

/// What is known of the tiles in a picture.
#[derive(Clone, Debug, PartialEq)]
pub struct TileSet {
    /// The path of the picture, from the folder of the file.
    pub picture: String,
    /// How large a tile is.
    pub tile: [i32; 2],
    /// How much is around all of them.
    pub margin: i32,
    /// How much is between two.
    pub spacing: i32,
    /// Those that are in the way.
    pub solid: BTreeSet<u32>,
    /// The corners of those that aren't in the way with all of the tile.
    pub shapes: BTreeMap<u32, Vec<[i32; 2]>>,
    /// Those that only hold what comes from above.
    pub platforms: BTreeSet<u32>,
    /// What else tiles are or aren't.
    pub flags: Vec<Flag>,
    /// Those that move.
    pub moving: BTreeMap<u32, Moving>,
    /// Those that find their own edges.
    pub terrains: Vec<Terrain>,
    /// What else is to be known of a tile.
    pub values: BTreeMap<u32, Vec<(String, MapValue)>>,
    /// What this version doesn't know of it, which stays in the file.
    pub rest: Vec<(String, Value)>,
}

impl TileSet {
    /// One for a picture of which nothing is known yet.
    pub fn new(picture: &str, tile: [i32; 2]) -> TileSet {
        TileSet {
            picture: picture.to_owned(),
            tile: tile.map(|it| it.clamp(1, 1024)),
            margin: 0,
            spacing: 0,
            solid: BTreeSet::new(),
            shapes: BTreeMap::new(),
            platforms: BTreeSet::new(),
            flags: Vec::new(),
            moving: BTreeMap::new(),
            terrains: Vec::new(),
            values: BTreeMap::new(),
            rest: Vec::new(),
        }
    }

    /// Where its tiles are in the picture.
    pub fn lattice(&self) -> Lattice {
        Lattice { tile: self.tile, margin: self.margin, spacing: self.spacing }
    }

    /// How many tiles a picture of a size has across and down.
    pub fn grid(&self, picture: [i32; 2]) -> [i32; 2] {
        self.lattice().count(picture)
    }

    /// Where a tile is in a picture with so many across.
    pub fn place(&self, tile: u32, columns: i32) -> Area {
        let (tile, columns) = (tile as i32, columns.max(1));
        self.lattice().area([tile % columns, tile / columns])
    }

    /// The terrain that a tile is of, and on which sides it goes on.
    pub fn terrain_of(&self, tile: u32) -> Option<(usize, Sides)> {
        let of = |(at, it): (usize, &Terrain)| Some((at, *it.tiles.get(&tile)?));
        self.terrains.iter().enumerate().find_map(of)
    }

    /// The tile that is shown for another after some time.
    pub fn shown(&self, tile: u32, milliseconds: u64) -> u32 {
        let Some(moving) = self.moving.get(&tile).filter(|it| !it.frames.is_empty()) else {
            return tile;
        };
        let at = milliseconds / u64::from(moving.time.max(1));
        moving.frames[(at % moving.frames.len() as u64) as usize]
    }

    // Its file.

    /// The text of its file.
    pub fn write(&self) -> String {
        let mut all = vec![
            entry("version", VERSION),
            entry("picture", self.picture.as_str()),
            entry("width", self.tile[0]),
            entry("height", self.tile[1]),
        ];
        for (name, it) in [("margin", self.margin), ("spacing", self.spacing)] {
            all.extend((it > 0).then(|| entry(name, it)));
        }
        if !self.solid.is_empty() {
            all.push(entry("solid", numbers(self.solid.iter())));
        }
        if !self.shapes.is_empty() {
            let shapes = self.shapes.iter().map(|(tile, corners)| {
                let shape = TileShape { corners: corners.clone(), is_platform: false };
                entry(&tile.to_string(), shape.written())
            });
            all.push(entry("shapes", shapes.collect::<Vec<_>>()));
        }
        if !self.platforms.is_empty() {
            all.push(entry("platforms", numbers(self.platforms.iter())));
        }
        if !self.flags.is_empty() {
            let flags = self.flags.iter().map(|it| {
                Value::from(vec![
                    entry("name", it.name.as_str()),
                    entry("color", hex(it.color)),
                    entry("tiles", numbers(it.tiles.iter())),
                ])
            });
            all.push(entry("flags", flags.collect::<Vec<_>>()));
        }
        if !self.moving.is_empty() {
            let moving = self.moving.iter().map(|(tile, it)| {
                Value::from(vec![
                    entry("tile", *tile),
                    entry("frames", numbers(it.frames.iter())),
                    entry("time", it.time),
                ])
            });
            all.push(entry("animations", moving.collect::<Vec<_>>()));
        }
        if !self.terrains.is_empty() {
            let terrains = self.terrains.iter().map(|it| {
                let tiles =
                    it.tiles.iter().map(|(tile, sides)| entry(&tile.to_string(), sides.name()));
                Value::from(vec![
                    entry("name", it.name.as_str()),
                    entry("color", hex(it.color)),
                    entry("tiles", tiles.collect::<Vec<_>>()),
                ])
            });
            all.push(entry("terrains", terrains.collect::<Vec<_>>()));
        }
        if !self.values.is_empty() {
            let values = self.values.iter().map(|(tile, values)| {
                let values = values.iter().map(|(name, it)| (name.clone(), it.json()));
                entry(&tile.to_string(), values.collect::<Vec<_>>())
            });
            all.push(entry("values", values.collect::<Vec<_>>()));
        }
        all.extend(self.rest.iter().cloned());
        text::write(&all.into())
    }

    /// Reads a file.
    pub fn read(text: &str) -> Result<TileSet, String> {
        let from = text::read(text, VERSION)?;
        let side = |name: &str| {
            whole(&from, name, 1..=1024).ok_or_else(|| format!("its `{name}` can't be right"))
        };
        let picture = word(&from, "picture").ok_or("it doesn't say which picture it is for")?;
        let mut set = TileSet::new(picture, [side("width")?, side("height")?]);
        set.margin = whole(&from, "margin", 0..=1024).unwrap_or(0);
        set.spacing = whole(&from, "spacing", 0..=1024).unwrap_or(0);
        set.solid = tiles(list(&from, "solid")).collect();
        set.platforms = tiles(list(&from, "platforms")).collect();
        for it in list(&from, "flags") {
            set.flags.push(Flag {
                name: word(it, "name").unwrap_or("flag").to_owned(),
                color: word(it, "color").and_then(color).unwrap_or([128, 128, 128, 255]),
                tiles: tiles(list(it, "tiles")).collect(),
            });
        }
        for it in list(&from, "animations") {
            let frames: Vec<u32> = tiles(list(it, "frames")).collect();
            let time = whole(it, "time", 1..=i32::MAX).unwrap_or(100) as u32;
            if let Some(tile) = it.get("tile").and_then(tile_of).filter(|_| !frames.is_empty()) {
                set.moving.insert(tile, Moving { frames, time });
            }
        }
        let named = |of: Option<&Value>| -> Vec<(u32, Value)> {
            let fields = of.and_then(Value::as_object).unwrap_or_default().iter();
            fields.filter_map(|(name, it)| Some((name.parse().ok()?, it.clone()))).collect()
        };
        for (tile, it) in named(from.get("shapes")) {
            if let Some(corners) = it.as_str().and_then(TileShape::corners_in) {
                set.shapes.insert(tile, corners);
            }
        }
        for it in list(&from, "terrains") {
            let tiles = named(it.get("tiles")).into_iter();
            set.terrains.push(Terrain {
                name: word(it, "name").unwrap_or("Terrain").to_owned(),
                color: word(it, "color").and_then(color).unwrap_or([128, 128, 128, 255]),
                tiles: tiles
                    .map(|(tile, it)| (tile, Sides::named(it.as_str().unwrap_or_default())))
                    .collect(),
            });
        }
        for (tile, it) in named(from.get("values")) {
            let values = it.as_object().unwrap_or_default().iter();
            let values = values.filter_map(|(name, it)| Some((name.clone(), MapValue::of(it)?)));
            set.values.insert(tile, values.collect());
        }
        set.rest = unknown(&from, &KNOWN);
        Ok(set)
    }
}

fn numbers<'a>(of: impl Iterator<Item = &'a u32>) -> Vec<Value> {
    of.map(|it| Value::from(*it)).collect()
}

fn tile_of(value: &Value) -> Option<u32> {
    value.as_i64().and_then(|it| u32::try_from(it).ok())
}

fn tiles(from: &[Value]) -> impl Iterator<Item = u32> {
    from.iter().filter_map(tile_of)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_has_everything() {
        let mut set = TileSet::new("town.png", [16, 16]);
        (set.margin, set.spacing) = (1, 2);
        set.solid.extend([3, 4, 9]);
        set.shapes.insert(4, vec![[0, 8], [16, 8], [16, 16]]);
        set.platforms.insert(9);
        let wet = [5, 6].into_iter().collect();
        set.flags.push(Flag { name: "wet".to_owned(), color: [35, 121, 234, 255], tiles: wet });
        set.moving.insert(7, Moving { frames: vec![7, 8], time: 150 });
        set.values.insert(3, vec![("kind".to_owned(), MapValue::Text("wall".to_owned()))]);
        let tiles = [(20, Sides::ALL), (21, Sides::named("n ne e"))].into_iter().collect();
        let color = [47, 167, 90, 255];
        set.terrains.push(Terrain { name: "path".to_owned(), color, tiles });
        let text = set.write();
        assert_eq!(TileSet::read(&text).unwrap(), set);
        assert!(text.contains("\"solid\": [3, 4, 9],\n"), "{text}");
        assert!(text.contains("\"shapes\": { \"4\": \"0,8 16,8 16,16\" },\n"), "{text}");
        assert!(text.contains("\"21\": \"n ne e\""), "{text}");
        let more = text.replacen("\"solid\"", "\"weather\": 1, \"solid\"", 1);
        assert!(TileSet::read(&more).unwrap().write().contains("\"weather\": 1"));
        assert_eq!(
            TileSet::read("{ \"version\": 1 }").unwrap_err(),
            "it doesn't say which picture it is for"
        );
    }

    #[test]
    fn tiles_are_found_between_their_gaps() {
        let mut set = TileSet::new("a.png", [16, 8]);
        assert_eq!(set.grid([64, 32]), [4, 4]);
        assert_eq!(set.place(5, 4), Area::new(16, 8, 16, 8));
        (set.margin, set.spacing) = (2, 1);
        assert_eq!(set.grid([2 + 16 + 1 + 16 + 2, 12]), [2, 1]);
        assert_eq!(set.place(3, 2), Area::new(19, 11, 16, 8));
        assert_eq!(set.grid([3, 3]), [0, 0]);
    }

    #[test]
    fn what_moves_shows_its_frames() {
        let mut set = TileSet::new("a.png", [8, 8]);
        set.moving.insert(1, Moving { frames: vec![1, 5, 6], time: 100 });
        assert_eq!([0, 99, 100, 250, 300].map(|at| set.shown(1, at)), [1, 1, 5, 6, 1]);
        assert_eq!(set.shown(2, 500), 2);
    }
}
