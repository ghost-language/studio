//! What a map is made of, and its file.
//!
//! A `.map` is JSON. A layer of tiles has one sheet, and each of its rows is a text with a number
//! for every tile, so a map can be read as it lies there, and a small change to it is a small
//! change to its file.

use std::rc::Rc;

use rune_json::Value;

use super::text::{self, entry, is, list, unknown, whole, word};
use crate::sprite::Area;

/// How the files of maps end.
pub const MAP_ENDING: &str = "map";
/// The most tiles on a side of a map.
pub const MOST_TILES: i32 = 2000;

const VERSION: i64 = 1;
const KNOWN: [&str; 6] = ["version", "width", "height", "tileWidth", "tileHeight", "layers"];
const KNOWN_OF_LAYER: [&str; 9] =
    ["name", "kind", "tiles", "visible", "locked", "opacity", "collision", "rows", "objects"];
const KNOWN_OF_OBJECT: [&str; 7] = ["name", "kind", "x", "y", "width", "height", "values"];

type Fields = Vec<(String, Value)>;

/// How a tile is turned: mirrored first, and then turned to the right.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Turn {
    /// Whether left and right have changed places.
    pub x: bool,
    /// Whether top and bottom have.
    pub y: bool,
    /// Whether it is turned to the right by a quarter after that.
    pub z: bool,
}

impl Turn {
    /// Mirrored from left to right, as it is seen.
    pub fn across(self) -> Turn {
        if self.z { Turn { y: !self.y, ..self } } else { Turn { x: !self.x, ..self } }
    }

    /// Mirrored from top to bottom, as it is seen.
    pub fn down(self) -> Turn {
        if self.z { Turn { x: !self.x, ..self } } else { Turn { y: !self.y, ..self } }
    }

    /// Turned to the right by a quarter.
    pub fn right(self) -> Turn {
        if self.z { Turn { x: !self.x, y: !self.y, z: false } } else { Turn { z: true, ..self } }
    }

    /// Which pixel of a tile is seen at a place on it, when it is turned.
    pub fn source(self, [x, y]: [i32; 2], [w, h]: [i32; 2]) -> [i32; 2] {
        let [x, y] = if self.z { [y * w / h.max(1), h - 1 - x * h / w.max(1)] } else { [x, y] };
        [if self.x { w - 1 - x } else { x }, if self.y { h - 1 - y } else { y }]
    }
}

/// A place on a layer: a tile of its sheet, or nothing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Cell(u32);

const X: u32 = 1 << 31;
const Y: u32 = 1 << 30;
const Z: u32 = 1 << 29;

impl Cell {
    /// Nothing.
    pub const EMPTY: Cell = Cell(0);

    /// A tile, by its number in the sheet. They count from 0, row by row.
    pub fn new(tile: u32) -> Cell {
        Cell((tile + 1).min(Z - 1))
    }

    /// The same tile, turned.
    pub fn turned(self, turn: Turn) -> Cell {
        if self.is_empty() {
            return self;
        }
        let flag = |is: bool, flag: u32| if is { flag } else { 0 };
        Cell(self.0 & (Z - 1) | flag(turn.x, X) | flag(turn.y, Y) | flag(turn.z, Z))
    }

    /// Whether nothing is there.
    pub fn is_empty(self) -> bool {
        self.0 == 0
    }

    /// Its tile.
    pub fn tile(self) -> Option<u32> {
        (self.0 & (Z - 1)).checked_sub(1)
    }

    /// How it is turned.
    pub fn turn(self) -> Turn {
        Turn { x: self.0 & X > 0, y: self.0 & Y > 0, z: self.0 & Z > 0 }
    }

    /// As it is written: `12`, `12x` if it is mirrored, or `.` for nothing.
    fn written(self) -> String {
        let Some(tile) = self.tile() else { return ".".to_owned() };
        let turn = self.turn();
        let sign = |is: bool, sign: &'static str| if is { sign } else { "" };
        format!("{tile}{}{}{}", sign(turn.x, "x"), sign(turn.y, "y"), sign(turn.z, "z"))
    }

    fn read(from: &str) -> Option<Cell> {
        if from == "." {
            return Some(Cell::EMPTY);
        }
        let number = from.trim_end_matches(['x', 'y', 'z']);
        let signs = &from[number.len()..];
        let turn = Turn { x: signs.contains('x'), y: signs.contains('y'), z: signs.contains('z') };
        Some(Cell::new(number.parse().ok()?).turned(turn))
    }
}

/// Tiles that are put down together.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stamp {
    /// How many there are across.
    pub w: i32,
    /// How many there are down.
    pub h: i32,
    /// Row by row.
    pub cells: Vec<Cell>,
}

impl Stamp {
    /// One of a single tile.
    pub fn one(cell: Cell) -> Stamp {
        Stamp { w: 1, h: 1, cells: vec![cell] }
    }

    /// The cell at a place, over and over again past its edges.
    pub fn at(&self, [x, y]: [i32; 2]) -> Cell {
        let (x, y) = (x.rem_euclid(self.w.max(1)), y.rem_euclid(self.h.max(1)));
        self.cells.get((y * self.w + x) as usize).copied().unwrap_or_default()
    }

    /// Whether there is nothing in it to put down.
    pub fn is_empty(&self) -> bool {
        self.cells.iter().all(|it| it.is_empty())
    }

    /// Mirrored from left to right.
    pub fn across(&self) -> Stamp {
        self.made(self.w, self.h, |[x, y]| {
            let cell = self.at([self.w - 1 - x, y]);
            cell.turned(cell.turn().across())
        })
    }

    /// Mirrored from top to bottom.
    pub fn down(&self) -> Stamp {
        self.made(self.w, self.h, |[x, y]| {
            let cell = self.at([x, self.h - 1 - y]);
            cell.turned(cell.turn().down())
        })
    }

    /// Turned to the right by a quarter.
    pub fn right(&self) -> Stamp {
        self.made(self.h, self.w, |[x, y]| {
            let cell = self.at([y, self.h - 1 - x]);
            cell.turned(cell.turn().right())
        })
    }

    fn made(&self, w: i32, h: i32, cell: impl Fn([i32; 2]) -> Cell) -> Stamp {
        Stamp { w, h, cells: Area::new(0, 0, w, h).pixels().map(cell).collect() }
    }
}

/// What a layer says about where a player can go.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Collision {
    /// The tiles say it that are solid in their sheet.
    #[default]
    Tiles,
    /// Every tile on it is in the way.
    All,
    /// None is, as with flowers.
    Nothing,
    /// Where it has a tile the way is free, whatever is under it, as with a bridge.
    Open,
}

impl Collision {
    /// Every one, in the order they are listed.
    pub const ALL: [Collision; 4] =
        [Collision::Tiles, Collision::All, Collision::Nothing, Collision::Open];

    /// What it is called, for somebody to read.
    pub fn title(self) -> &'static str {
        match self {
            Collision::Tiles => "Its solid tiles",
            Collision::All => "Every tile",
            Collision::Nothing => "Nothing",
            Collision::Open => "Opens the way",
        }
    }

    /// What it is called in a file.
    pub fn name(self) -> &'static str {
        match self {
            Collision::Tiles => "tiles",
            Collision::All => "all",
            Collision::Nothing => "nothing",
            Collision::Open => "open",
        }
    }
}

/// Something that an object is said to have.
#[derive(Clone, Debug, PartialEq)]
pub enum MapValue {
    /// `true` or `false`
    Is(bool),
    /// A number.
    Number(f64),
    /// A text.
    Text(String),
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
            MapValue::Text(text) => text.clone(),
        }
    }

    pub(super) fn json(&self) -> Value {
        match self {
            MapValue::Is(is) => (*is).into(),
            MapValue::Number(number) => number_json(*number),
            MapValue::Text(text) => text.as_str().into(),
        }
    }

    pub(super) fn of(value: &Value) -> Option<MapValue> {
        value
            .as_bool()
            .map(MapValue::Is)
            .or_else(|| value.as_f64().map(MapValue::Number))
            .or_else(|| value.as_str().map(|it| MapValue::Text(it.to_owned())))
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

/// A point or a box on a map, for something that isn't a tile: where a player starts, or where a
/// door leads.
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

    fn write(&self) -> Value {
        let mut all = vec![entry("name", self.name.as_str()), entry("kind", self.kind.as_str())];
        all.extend([entry("x", self.at[0]), entry("y", self.at[1])]);
        if !self.is_point() {
            all.extend([entry("width", self.size[0]), entry("height", self.size[1])]);
        }
        if !self.values.is_empty() {
            let values = self.values.iter().map(|(name, it)| (name.clone(), it.json()));
            all.push(entry("values", values.collect::<Fields>()));
        }
        all.extend(self.rest.iter().cloned());
        Value::from(all)
    }

    fn read(from: &Value) -> MapObject {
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
            values: values
                .filter_map(|(name, it)| Some((name.clone(), MapValue::of(it)?)))
                .collect(),
            rest: unknown(from, &KNOWN_OF_OBJECT),
        }
    }
}

/// What is on a layer.
#[derive(Clone, Debug, PartialEq)]
pub enum Content {
    /// Tiles of one sheet.
    Tiles {
        /// The path of the `.tiles`, from the folder of the map.
        tiles: String,
        /// What it says about where a player can go.
        collision: Collision,
        /// A row is shared with the maps from before a change, unless it was changed.
        rows: Rc<Vec<Rc<Vec<Cell>>>>,
    },
    /// Points and boxes.
    Objects(Rc<Vec<MapObject>>),
}

/// A layer of a map. The first is the lowest.
#[derive(Clone, Debug, PartialEq)]
pub struct MapLayer {
    /// What it is called.
    pub name: String,
    /// Whether it is seen, in the editor and in a game.
    pub is_visible: bool,
    /// Whether nothing on it can be changed here.
    pub is_locked: bool,
    /// How solid it looks.
    pub opacity: u8,
    /// What is on it.
    pub content: Content,
    /// What this version doesn't know of it, which stays in the file.
    pub rest: Vec<(String, Value)>,
}

impl MapLayer {
    fn new(name: &str, content: Content) -> MapLayer {
        let (name, rest) = (name.to_owned(), Vec::new());
        MapLayer { name, is_visible: true, is_locked: false, opacity: 255, content, rest }
    }

    /// Whether it has tiles, and not objects.
    pub fn has_tiles(&self) -> bool {
        matches!(self.content, Content::Tiles { .. })
    }

    /// The path of its sheet.
    pub fn tiles(&self) -> Option<&str> {
        match &self.content {
            Content::Tiles { tiles, .. } => Some(tiles),
            Content::Objects(_) => None,
        }
    }

    /// The cell at a place, and nothing outside.
    pub fn cell(&self, [x, y]: [i32; 2]) -> Cell {
        let Content::Tiles { rows, .. } = &self.content else { return Cell::EMPTY };
        let row = usize::try_from(y).ok().and_then(|y| rows.get(y));
        let cell = row.and_then(|row| row.get(usize::try_from(x).ok()?));
        cell.copied().unwrap_or_default()
    }

    /// Puts something at a place. Answers whether that changed anything.
    pub fn set(&mut self, at: [i32; 2], cell: Cell) -> bool {
        if self.cell(at) == cell {
            return false;
        }
        let Content::Tiles { rows, .. } = &mut self.content else { return false };
        let [x, y] = at.map(|it| usize::try_from(it).unwrap_or(usize::MAX));
        if rows.get(y).is_none_or(|row| x >= row.len()) {
            return false;
        }
        Rc::make_mut(&mut Rc::make_mut(rows)[y])[x] = cell;
        true
    }

    /// Its objects.
    pub fn objects(&self) -> &[MapObject] {
        match &self.content {
            Content::Objects(objects) => objects,
            Content::Tiles { .. } => &[],
        }
    }

    /// Its objects, to change them.
    pub fn objects_mut(&mut self) -> Option<&mut Vec<MapObject>> {
        match &mut self.content {
            Content::Objects(objects) => Some(Rc::make_mut(objects)),
            Content::Tiles { .. } => None,
        }
    }
}

/// A map.
#[derive(Clone, Debug, PartialEq)]
pub struct Map {
    /// How many tiles there are across and down.
    pub size: [i32; 2],
    /// How large the place of a tile is, in pixels.
    pub tile: [i32; 2],
    /// Its layers, the lowest first.
    pub layers: Vec<MapLayer>,
    /// What this version doesn't know of it, which stays in the file.
    pub rest: Vec<(String, Value)>,
}

impl Map {
    /// One without a layer.
    pub fn new(size: [i32; 2], tile: [i32; 2]) -> Map {
        let size = size.map(|it| it.clamp(1, MOST_TILES));
        Map { size, tile: tile.map(|it| it.clamp(1, 1024)), layers: Vec::new(), rest: Vec::new() }
    }

    /// All of it, in tiles.
    pub fn area(&self) -> Area {
        Area::new(0, 0, self.size[0], self.size[1])
    }

    /// How large it is in pixels.
    pub fn pixels(&self) -> [i32; 2] {
        [self.size[0] * self.tile[0], self.size[1] * self.tile[1]]
    }

    /// A layer with nothing on it, for a sheet.
    pub fn tile_layer(&self, name: &str, tiles: &str) -> MapLayer {
        let row = Rc::new(vec![Cell::EMPTY; self.size[0] as usize]);
        let rows = Rc::new(vec![row; self.size[1] as usize]);
        let tiles = tiles.to_owned();
        MapLayer::new(name, Content::Tiles { tiles, collision: Collision::Tiles, rows })
    }

    /// A layer for objects, without one.
    pub fn object_layer(name: &str) -> MapLayer {
        MapLayer::new(name, Content::Objects(Rc::default()))
    }

    /// A name for a layer that no other has.
    pub fn free_name(&self, name: &str) -> String {
        let is_free = |name: &String| self.layers.iter().all(|it| it.name != *name);
        let names = (1..).map(|at| if at == 1 { name.to_owned() } else { format!("{name} {at}") });
        names.into_iter().find(is_free).unwrap_or_default()
    }

    /// Makes it another size. What was at the top left is then at a place, and what is outside
    /// is gone.
    pub fn resize(&mut self, size: [i32; 2], [left, top]: [i32; 2]) {
        self.size = size.map(|it| it.clamp(1, MOST_TILES));
        let (across, down) = (0..self.size[0], 0..self.size[1]);
        let by = [left * self.tile[0], top * self.tile[1]];
        for layer in &mut self.layers {
            let old = layer.clone();
            match &mut layer.content {
                Content::Tiles { rows, .. } => {
                    let row = |y: i32| -> Vec<Cell> {
                        across.clone().map(|x| old.cell([x - left, y - top])).collect()
                    };
                    *rows = Rc::new(down.clone().map(|y| Rc::new(row(y))).collect());
                }
                Content::Objects(objects) => {
                    for object in Rc::make_mut(objects) {
                        object.at = [object.at[0] + by[0], object.at[1] + by[1]];
                    }
                }
            }
        }
    }

    // Its file.

    /// The text of its file.
    pub fn write(&self) -> String {
        let mut all = vec![
            entry("version", VERSION),
            entry("width", self.size[0]),
            entry("height", self.size[1]),
            entry("tileWidth", self.tile[0]),
            entry("tileHeight", self.tile[1]),
            entry("layers", self.layers.iter().map(write_layer).collect::<Vec<_>>()),
        ];
        all.extend(self.rest.iter().cloned());
        text::write(&all.into())
    }

    /// Reads a file.
    pub fn read(text: &str) -> Result<Map, String> {
        let from = text::read(text, VERSION)?;
        let side = |name: &str, most: i32| {
            whole(&from, name, 1..=most).ok_or_else(|| format!("its `{name}` can't be right"))
        };
        let size = [side("width", MOST_TILES)?, side("height", MOST_TILES)?];
        let tile = [side("tileWidth", 1024)?, side("tileHeight", 1024)?];
        let layers = list(&from, "layers").iter().map(|it| read_layer(it, size));
        let layers = layers.collect::<Result<_, _>>()?;
        Ok(Map { size, tile, layers, rest: unknown(&from, &KNOWN) })
    }
}

fn write_layer(layer: &MapLayer) -> Value {
    let kind = if layer.has_tiles() { "tiles" } else { "objects" };
    let mut all = vec![entry("name", layer.name.as_str()), entry("kind", kind)];
    all.extend([
        entry("visible", layer.is_visible),
        entry("locked", layer.is_locked),
        entry("opacity", layer.opacity),
    ]);
    match &layer.content {
        Content::Tiles { tiles, collision, rows } => {
            all.push(entry("tiles", tiles.as_str()));
            all.push(entry("collision", collision.name()));
            let row = |row: &Rc<Vec<Cell>>| -> Value {
                // Most numbers are this short, and then the columns are under each other.
                let cells = row.iter().map(|it| format!("{:>3}", it.written()));
                cells.collect::<Vec<_>>().join(" ").into()
            };
            all.push(entry("rows", rows.iter().map(row).collect::<Vec<_>>()));
        }
        Content::Objects(objects) => {
            let objects = objects.iter().map(MapObject::write);
            all.push(entry("objects", objects.collect::<Vec<_>>()));
        }
    }
    all.extend(layer.rest.iter().cloned());
    all.into()
}

fn read_layer(from: &Value, [w, h]: [i32; 2]) -> Result<MapLayer, String> {
    let name = word(from, "name").unwrap_or("Layer").to_owned();
    let content = match word(from, "kind") {
        Some("tiles") => {
            let written = list(from, "rows");
            let mut rows = Vec::with_capacity(h as usize);
            for y in 0..h as usize {
                let row = written.get(y).and_then(Value::as_str).unwrap_or_default();
                let mut cells = Vec::with_capacity(w as usize);
                for cell in row.split_whitespace().take(w as usize) {
                    let wrong = || format!("`{cell}` in row {} of `{name}` is no tile", y + 1);
                    cells.push(Cell::read(cell).ok_or_else(wrong)?);
                }
                cells.resize(w as usize, Cell::EMPTY);
                rows.push(Rc::new(cells));
            }
            let collision = word(from, "collision");
            let collision = Collision::ALL.into_iter().find(|it| Some(it.name()) == collision);
            Content::Tiles {
                tiles: word(from, "tiles").unwrap_or_default().to_owned(),
                collision: collision.unwrap_or_default(),
                rows: Rc::new(rows),
            }
        }
        Some("objects") => {
            let objects = list(from, "objects").iter().map(MapObject::read);
            Content::Objects(Rc::new(objects.collect()))
        }
        _ => return Err(format!("the layer `{name}` in it is of no kind that is known")),
    };
    Ok(MapLayer {
        name,
        is_visible: is(from, "visible", true),
        is_locked: is(from, "locked", false),
        opacity: whole(from, "opacity", 0..=255).unwrap_or(255) as u8,
        content,
        rest: unknown(from, &KNOWN_OF_LAYER),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn town() -> Map {
        let mut map = Map::new([4, 2], [16, 16]);
        let mut ground = map.tile_layer("ground", "town.tiles");
        ground.set([0, 0], Cell::new(0));
        ground.set([3, 1], Cell::new(120).turned(Turn { x: true, y: false, z: true }));
        map.layers.push(ground);
        let mut things = Map::object_layer("things");
        let door = MapObject {
            name: "inn".to_owned(),
            kind: "door".to_owned(),
            at: [16, 0],
            size: [16, 24],
            values: vec![
                ("to".to_owned(), MapValue::Text("inn.map".to_owned())),
                ("price".to_owned(), MapValue::Number(12.5)),
                ("open".to_owned(), MapValue::Is(true)),
            ],
            ..MapObject::default()
        };
        let start = MapObject { name: "start".to_owned(), at: [8, 8], ..MapObject::default() };
        things.objects_mut().unwrap().extend([door, start]);
        map.layers.push(things);
        map
    }

    #[test]
    fn a_file_has_everything_and_can_be_read_by_somebody() {
        let map = town();
        let text = map.write();
        assert_eq!(Map::read(&text).unwrap(), map);
        assert!(text.contains("\"rows\": [\"  0   .   .   .\", \"  .   .   . 120xz\"]"), "{text}");
        assert!(
            text.contains("\"values\": { \"to\": \"inn.map\", \"price\": 12.5, \"open\": true }")
        );
        assert!(
            text.contains("{ \"name\": \"start\", \"kind\": \"\", \"x\": 8, \"y\": 8 }"),
            "{text}"
        );
        assert_eq!(Map::read(&text).unwrap().write(), text);
    }

    #[test]
    fn what_is_not_known_stays_and_what_is_wrong_is_said() {
        let text = town().write();
        let more = text
            .replacen("\"version\": 1,", "\"version\": 1, \"mood\": \"good\",", 1)
            .replacen("\"locked\": false", "\"locked\": false, \"parallax\": 0.5", 1)
            .replacen("\"kind\": \"door\"", "\"kind\": \"door\", \"turn\": 90", 1);
        let written = Map::read(&more).unwrap().write();
        for it in ["\"mood\": \"good\"", "\"parallax\": 0.5", "\"turn\": 90"] {
            assert!(written.contains(it), "{written}");
        }
        let why = |from: &str, to: &str| Map::read(&text.replace(from, to)).unwrap_err();
        assert_eq!(why("120xz", "12q"), "`12q` in row 2 of `ground` is no tile");
        assert_eq!(why("\"width\": 4", "\"width\": 0"), "its `width` can't be right");
        assert_eq!(
            why("\"version\": 1", "\"version\": 7"),
            "it was made with a newer Lumen Studio, and this one could lose something of it"
        );
        assert!(Map::read("nothing").is_err());
    }

    #[test]
    fn rows_that_are_too_short_or_long_do_no_harm() {
        let text = town().write().replace("  0   .   .   .", "0 1").replace("120xz", "3 4 5");
        let map = Map::read(&text).unwrap();
        let row = |y: i32| (0..5).map(|x| map.layers[0].cell([x, y]).tile()).collect::<Vec<_>>();
        assert_eq!(row(0), [Some(0), Some(1), None, None, None]);
        assert_eq!(row(1), [None, None, None, Some(3), None]);
    }

    #[test]
    fn tiles_turn_as_they_are_seen() {
        // A tile of 2 by 2, whose pixels are 0 1 / 2 3.
        let seen = |turn: Turn| {
            [[0, 0], [1, 0], [0, 1], [1, 1]].map(|at| {
                let [x, y] = turn.source(at, [2, 2]);
                y * 2 + x
            })
        };
        let none = Turn::default();
        assert_eq!(seen(none), [0, 1, 2, 3]);
        assert_eq!(seen(none.across()), [1, 0, 3, 2]);
        assert_eq!(seen(none.down()), [2, 3, 0, 1]);
        assert_eq!(seen(none.right()), [2, 0, 3, 1]);
        assert_eq!(seen(none.right().across()), [0, 2, 1, 3]);
        assert_eq!(seen(none.right().down()), [3, 1, 2, 0]);
        assert_eq!(none.right().right().right().right(), none);
        assert_eq!(seen(none.across().right()), [3, 1, 2, 0]);
    }

    #[test]
    fn stamps_turn_with_their_tiles() {
        let tiles = |stamp: &Stamp| stamp.cells.iter().map(|it| it.tile()).collect::<Vec<_>>();
        let stamp = Stamp { w: 3, h: 1, cells: [0, 1, 2].map(Cell::new).to_vec() };
        assert_eq!(tiles(&stamp.across()), [Some(2), Some(1), Some(0)]);
        let right = stamp.right();
        assert_eq!((right.w, right.h, tiles(&right)), (1, 3, vec![Some(0), Some(1), Some(2)]));
        assert_eq!(right.cells[0].turn(), Turn { z: true, ..Turn::default() });
        assert_eq!(stamp.right().right().right().right(), stamp);
        assert_eq!(stamp.at([-1, 5]), Cell::new(2));
    }

    #[test]
    fn a_map_can_be_made_larger_on_any_side() {
        let mut map = town();
        map.resize([6, 3], [2, 1]);
        assert_eq!(map.layers[0].cell([2, 1]), Cell::new(0));
        assert_eq!(map.layers[1].objects()[1].at, [40, 24]);
        map.resize([4, 2], [-2, -1]);
        assert_eq!(map, town());
        map.resize([1, 1], [0, 0]);
        assert_eq!(map.layers[0].cell([0, 0]), Cell::new(0));
        assert_eq!(map.layers[0].cell([3, 1]), Cell::EMPTY);
    }

    #[test]
    fn a_change_leaves_the_rows_of_older_maps_alone() {
        let old = town();
        let mut map = old.clone();
        assert!(map.layers[0].set([1, 1], Cell::new(9)));
        assert!(!map.layers[0].set([1, 1], Cell::new(9)));
        assert!(!map.layers[0].set([9, 9], Cell::new(9)));
        assert_eq!(old, town());
        let (Content::Tiles { rows: one, .. }, Content::Tiles { rows: other, .. }) =
            (&old.layers[0].content, &map.layers[0].content)
        else {
            unreachable!()
        };
        assert!(Rc::ptr_eq(&one[0], &other[0]));
    }

    #[test]
    fn what_is_typed_becomes_what_it_looks_like() {
        for (text, value) in [
            ("true", MapValue::Is(true)),
            ("12.5", MapValue::Number(12.5)),
            ("inf", MapValue::Text("inf".to_owned())),
            ("a door", MapValue::Text("a door".to_owned())),
        ] {
            assert_eq!(MapValue::typed(text), value);
            assert_eq!(value.text(), text);
        }
    }
}
