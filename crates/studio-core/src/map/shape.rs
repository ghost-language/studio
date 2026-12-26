//! What part of a tile is in the way: all of it, a part, or a slope.

use super::draw::Sheets;
use super::model::{Collision, Content, Map, Turn};
use super::tiles::TileSet;

/// The most corners of a shape.
pub const MOST_CORNERS: usize = 16;

/// What part of a solid tile is in the way.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TileShape {
    /// Its corners, in pixels of the tile. Without any it is all of the tile.
    pub corners: Vec<[i32; 2]>,
    /// Whether it only holds what comes from above, as a platform does that one jumps through.
    pub is_platform: bool,
}

/// The shapes that are had most, with what each is called.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ready {
    /// All of the tile.
    Whole,
    /// Its upper half.
    Top,
    /// Its lower half.
    Bottom,
    /// Its left half.
    Left,
    /// Its right half.
    Right,
    /// A half that is in the middle.
    Middle,
    /// From the bottom at the left to the top at the right.
    Up,
    /// From the top at the left to the bottom at the right.
    Down,
    /// The same as [`Ready::Up`], hanging from the top.
    UpAbove,
    /// The same as [`Ready::Down`], hanging from the top.
    DownAbove,
    /// The first half of a slope that is two tiles long.
    UpLow,
    /// The second half of it.
    UpHigh,
    /// The first half of one that goes down.
    DownHigh,
    /// The second half of it.
    DownLow,
}

impl Ready {
    /// Every one, in the order they are listed.
    pub const ALL: [Ready; 14] = [
        Ready::Whole,
        Ready::Top,
        Ready::Bottom,
        Ready::Left,
        Ready::Right,
        Ready::Middle,
        Ready::Up,
        Ready::Down,
        Ready::UpAbove,
        Ready::DownAbove,
        Ready::UpLow,
        Ready::UpHigh,
        Ready::DownHigh,
        Ready::DownLow,
    ];

    /// What it is called, for somebody to read.
    pub fn title(self) -> &'static str {
        match self {
            Ready::Whole => "Full",
            Ready::Top => "Top Half",
            Ready::Bottom => "Bottom Half",
            Ready::Left => "Left Half",
            Ready::Right => "Right Half",
            Ready::Middle => "Center",
            Ready::Up => "Slope Up",
            Ready::Down => "Slope Down",
            Ready::UpAbove => "Ceiling Slope Down",
            Ready::DownAbove => "Ceiling Slope Up",
            Ready::UpLow => "Gentle Slope Up, First Half",
            Ready::UpHigh => "Gentle Slope Up, Second Half",
            Ready::DownHigh => "Gentle Slope Down, First Half",
            Ready::DownLow => "Gentle Slope Down, Second Half",
        }
    }

    /// Its corners in a tile of a size. All of the tile has none.
    pub fn corners(self, [w, h]: [i32; 2]) -> Vec<[i32; 2]> {
        let block =
            |x: i32, y: i32, to_x: i32, to_y: i32| vec![[x, y], [to_x, y], [to_x, to_y], [x, to_y]];
        let (across, down) = (w / 2, h / 2);
        match self {
            Ready::Whole => Vec::new(),
            Ready::Top => block(0, 0, w, down),
            Ready::Bottom => block(0, down, w, h),
            Ready::Left => block(0, 0, across, h),
            Ready::Right => block(across, 0, w, h),
            Ready::Middle => block(w / 4, h / 4, w - w / 4, h - h / 4),
            Ready::Up => vec![[w, 0], [w, h], [0, h]],
            Ready::Down => vec![[0, 0], [w, h], [0, h]],
            Ready::UpAbove => vec![[0, 0], [w, 0], [w, h]],
            Ready::DownAbove => vec![[0, 0], [w, 0], [0, h]],
            Ready::UpLow => vec![[w, down], [w, h], [0, h]],
            Ready::UpHigh => vec![[0, down], [w, 0], [w, h], [0, h]],
            Ready::DownHigh => vec![[0, 0], [w, down], [w, h], [0, h]],
            Ready::DownLow => vec![[0, down], [w, h], [0, h]],
        }
    }
}

impl TileShape {
    /// Its corners in a tile of a size, also when it is all of it.
    pub fn outline(&self, [w, h]: [i32; 2]) -> Vec<[i32; 2]> {
        if self.corners.is_empty() {
            return vec![[0, 0], [w, 0], [w, h], [0, h]];
        }
        self.corners.clone()
    }

    /// Moves a corner, and keeps it on the tile.
    pub fn move_corner(&mut self, at: usize, to: [i32; 2], tile: [i32; 2]) {
        self.corners = self.outline(tile);
        if let Some(it) = self.corners.get_mut(at) {
            *it = [0, 1].map(|side| to[side].clamp(0, tile[side]));
        }
        self.settle(tile);
    }

    /// Puts another corner on the line after one. Answers whether there was room for it.
    pub fn add_corner(&mut self, after: usize, to: [i32; 2], tile: [i32; 2]) -> bool {
        self.corners = self.outline(tile);
        let is_added = self.corners.len() < MOST_CORNERS && after < self.corners.len();
        if is_added {
            let to = [0, 1].map(|side| to[side].clamp(0, tile[side]));
            self.corners.insert(after + 1, to);
        } else {
            self.settle(tile);
        }
        is_added
    }

    /// Takes a corner away. A triangle has to keep its three.
    pub fn remove_corner(&mut self, at: usize, tile: [i32; 2]) {
        let mut corners = self.outline(tile);
        if corners.len() > 3 && at < corners.len() {
            corners.remove(at);
            self.corners = corners;
            self.settle(tile);
        }
    }

    /// One that is all of the tile again has no corners of its own.
    fn settle(&mut self, tile: [i32; 2]) {
        if self.corners == TileShape::default().outline(tile) {
            self.corners.clear();
        }
    }

    /// As it is in a file.
    pub(super) fn written(&self) -> String {
        written(&self.corners)
    }
}

/// Corners as they are in a file: `0,8 16,8 16,16`.
pub(super) fn written(corners: &[[i32; 2]]) -> String {
    corners.iter().map(|[x, y]| format!("{x},{y}")).collect::<Vec<_>>().join(" ")
}

pub(super) fn corners_in(text: &str) -> Option<Vec<[i32; 2]>> {
    let corner = |it: &str| {
        let (x, y) = it.split_once(',')?;
        Some([x.parse().ok()?, y.parse().ok()?])
    };
    let all: Option<Vec<_>> = text.split_whitespace().map(corner).collect();
    all.filter(|it| it.len() > 2)
}

impl Turn {
    /// Where a point of a tile is seen when the tile is turned.
    pub fn place(self, [x, y]: [i32; 2], [w, h]: [i32; 2]) -> [f32; 2] {
        let x = if self.x { w - x } else { x } as f32;
        let y = if self.y { h - y } else { y } as f32;
        let (across, down) = (w as f32 / 2.0, h as f32 / 2.0);
        if self.z { [across + down - y, down + x - across] } else { [x, y] }
    }
}

impl TileSet {
    /// What part of a tile is in the way, if it is.
    pub fn shape(&self, tile: u32) -> Option<TileShape> {
        self.solid.contains(&tile).then(|| TileShape {
            corners: self.shapes.get(&tile).cloned().unwrap_or_default(),
            is_platform: self.platforms.contains(&tile),
        })
    }

    /// Says what part of a tile is in the way, or that nothing is.
    pub fn set_shape(&mut self, tile: u32, shape: Option<&TileShape>) {
        self.solid.remove(&tile);
        self.shapes.remove(&tile);
        self.platforms.remove(&tile);
        let Some(shape) = shape else { return };
        self.solid.insert(tile);
        if !shape.corners.is_empty() {
            self.shapes.insert(tile, shape.corners.clone());
        }
        if shape.is_platform {
            self.platforms.insert(tile);
        }
    }

    /// The names of the flags that a tile has.
    pub fn flags_of(&self, tile: u32) -> impl Iterator<Item = &str> {
        self.flags.iter().filter(move |it| it.tiles.contains(&tile)).map(|it| it.name.as_str())
    }
}

/// Something that is in the way on a map.
#[derive(Clone, Debug, PartialEq)]
pub struct Blocker {
    /// Its corners, in pixels of the map.
    pub corners: Vec<[f32; 2]>,
    /// Whether it only holds what comes from above.
    pub is_platform: bool,
}

impl Map {
    /// What is in the way at a place, just as a game has it.
    pub fn blockers(&self, sheets: &Sheets, at: [i32; 2]) -> Vec<Blocker> {
        let mut all = Vec::new();
        let [tw, th] = self.tile;
        let [left, top] = [at[0] * tw, at[1] * th];
        for layer in &self.layers {
            let Content::Tiles { tiles, collision, .. } = &layer.content else { continue };
            let cell = layer.cell(at);
            let Some(tile) = cell.tile() else { continue };
            let set = sheets.get(tiles).and_then(|it| it.as_ref().ok()).map(|it| &it.set);
            let is_solid = set.is_some_and(|it| it.solid.contains(&tile));
            match collision {
                Collision::Nothing => continue,
                // It clears what is under it. What is over it can be in the way again, and so can
                // its own tiles, such as the railing of a bridge.
                Collision::Open => all.clear(),
                Collision::Tiles | Collision::All => {}
            }
            if !is_solid && *collision != Collision::All {
                continue;
            }
            let is_platform = set.is_some_and(|it| it.platforms.contains(&tile));
            let shape = set.and_then(|it| Some((it.tile, it.shapes.get(&tile)?)));
            let corners = match shape {
                None => [[0, 0], [tw, 0], [tw, th], [0, th]]
                    .map(|[x, y]| [(left + x) as f32, (top + y) as f32])
                    .to_vec(),
                Some((size, corners)) => {
                    let from = [left as f32, (top + th - size[1]) as f32];
                    let corners = corners.iter().map(|it| cell.turn().place(*it, size));
                    corners.map(|it| [from[0] + it[0], from[1] + it[1]]).collect()
                }
            };
            all.push(Blocker { corners, is_platform });
        }
        all
    }

    /// The flags of the tiles at a place. What is under a bridge doesn't count.
    pub fn flags(&self, sheets: &Sheets, at: [i32; 2]) -> Vec<String> {
        let mut all: Vec<String> = Vec::new();
        for layer in self.layers.iter().rev() {
            let Content::Tiles { tiles, collision, .. } = &layer.content else { continue };
            let Some(tile) = layer.cell(at).tile() else { continue };
            if let Some(sheet) = sheets.get(tiles).and_then(|it| it.as_ref().ok()) {
                all.extend(sheet.set.flags_of(tile).map(str::to_owned));
            }
            if *collision == Collision::Open {
                break;
            }
        }
        all.sort();
        all.dedup();
        all
    }
}

#[cfg(test)]
mod tests {
    use super::super::model::Cell;
    use super::super::tiles::Flag;
    use super::*;
    use crate::map::Sheet;
    use crate::sprite::Image;

    #[test]
    fn a_shape_is_changed_by_its_corners() {
        let size = [16, 16];
        let mut it = TileShape::default();
        it.move_corner(0, [0, 8], size);
        assert_eq!(it.corners, [[0, 8], [16, 0], [16, 16], [0, 16]]);
        it.move_corner(0, [-9, -9], size);
        assert_eq!(it, TileShape::default(), "it is all of the tile again");
        assert!(it.add_corner(0, [8, 4], size));
        assert_eq!(it.corners[1], [8, 4]);
        it.remove_corner(1, size);
        assert!(it.corners.is_empty());
        it.corners = Ready::Up.corners(size);
        it.remove_corner(0, size);
        assert_eq!(it.corners.len(), 3);
        assert_eq!(it.written(), "16,0 16,16 0,16");
        assert_eq!(corners_in(&it.written()), Some(it.corners));
        assert_eq!(corners_in("1,2 3,4"), None);
        for ready in Ready::ALL {
            let corners = ready.corners(size);
            assert!(corners.iter().flatten().all(|it| (0..=16).contains(it)), "{ready:?}");
        }
    }

    #[test]
    fn a_map_has_the_shapes_of_its_tiles_as_they_are_turned() {
        let mut set = TileSet::new("a.png", [16, 16]);
        let slope = TileShape { corners: Ready::Up.corners([16, 16]), is_platform: false };
        set.set_shape(1, Some(&slope));
        set.set_shape(2, Some(&TileShape { is_platform: true, ..TileShape::default() }));
        assert_eq!(set.shape(1), Some(slope));
        set.set_shape(3, Some(&TileShape::default()));
        set.set_shape(3, None);
        assert!(set.shape(3).is_none() && set.shape(2).is_some_and(|it| it.is_platform));
        let tiles = [1, 2].into_iter().collect();
        set.flags.push(Flag { name: "wet".to_owned(), color: [0; 4], tiles });
        let picture = Image::new(64, 16);
        let sheets = [("a.tiles".to_owned(), Ok(Sheet { set, picture }))].into_iter().collect();

        let mut map = Map::new([3, 2], [16, 16]);
        let mut ground = map.tile_layer("Ground", "a.tiles");
        let mirrored = Cell::new(1).turned(Turn::default().across());
        let right = Cell::new(1).turned(Turn::default().right());
        for (x, cell) in [(0, mirrored), (1, Cell::new(2)), (2, right)] {
            ground.set([x, 1], cell);
        }
        map.layers.push(ground);
        let at = |x: i32| map.blockers(&sheets, [x, 1]);
        assert_eq!(at(0)[0].corners, [[0.0, 16.0], [0.0, 32.0], [16.0, 32.0]]);
        assert_eq!((at(1)[0].corners.len(), at(1)[0].is_platform), (4, true));
        assert_eq!(at(2)[0].corners, [[48.0, 32.0], [32.0, 32.0], [32.0, 16.0]]);
        assert_eq!(map.flags(&sheets, [1, 1]), ["wet"]);
        assert!(map.blockers(&sheets, [0, 0]).is_empty() && map.flags(&sheets, [9, 9]).is_empty());

        // A bridge clears what is under it, but not its own railing or what stands on it.
        let bridge = |tile, collision| {
            let mut layer = map.tile_layer("Bridge", "a.tiles");
            layer.set([0, 1], Cell::new(tile));
            if let Content::Tiles { collision: it, .. } = &mut layer.content {
                *it = collision;
            }
            layer
        };
        let boards = bridge(0, Collision::Open);
        let more = [bridge(2, Collision::Open), bridge(0, Collision::All)];
        map.layers.push(boards);
        assert!(map.blockers(&sheets, [0, 1]).is_empty());
        for (layer, count) in more.into_iter().zip([1, 2]) {
            map.layers.push(layer);
            assert_eq!(map.blockers(&sheets, [0, 1]).len(), count);
        }
    }
}
