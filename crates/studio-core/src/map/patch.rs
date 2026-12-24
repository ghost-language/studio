//! Terrains, whose tiles find their own edges.
//!
//! A tile of a terrain says on which of its eight sides the same terrain goes on. After somebody
//! has drawn, each place takes the tile that says what is really beside it.

use super::model::{Cell, MapLayer};
use super::tiles::{Terrain, TileSet};
use crate::sprite::Area;

/// The sides of a tile, from the top and on to the right, with the corners between them.
const SIDES: [(&str, [i32; 2]); 8] = [
    ("n", [0, -1]),
    ("ne", [1, -1]),
    ("e", [1, 0]),
    ("se", [1, 1]),
    ("s", [0, 1]),
    ("sw", [-1, 1]),
    ("w", [-1, 0]),
    ("nw", [-1, -1]),
];

/// On which sides something goes on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Sides(u8);

impl Sides {
    /// On every side, as in the middle of something.
    pub const ALL: Sides = Sides(255);

    /// Those with these names, such as `n ne e`.
    pub fn named(names: &str) -> Sides {
        let place = |name: &str| SIDES.iter().position(|it| it.0 == name);
        let bits = names.split_whitespace().filter_map(place);
        Sides(bits.fold(0, |all, at| all | 1 << at))
    }

    /// The names of them.
    pub fn name(self) -> String {
        let names = SIDES.iter().enumerate().filter(|(at, _)| self.0 >> at & 1 == 1);
        names.map(|(_, it)| it.0).collect::<Vec<_>>().join(" ")
    }

    /// Those whose neighbour is asked for and found.
    pub fn from_fn(is_on: impl Fn([i32; 2]) -> bool) -> Sides {
        let bits = SIDES.iter().enumerate().filter(|(_, it)| is_on(it.1));
        Sides(bits.fold(0, |all, (at, _)| all | 1 << at))
    }

    /// On how many sides it goes on.
    pub fn count(self) -> u32 {
        self.0.count_ones()
    }

    /// Whether it goes on to a side, which is -1, 0 or 1 across and down.
    pub fn has(self, to: [i32; 2]) -> bool {
        SIDES.iter().position(|it| it.1 == to).is_some_and(|at| self.0 >> at & 1 == 1)
    }

    /// The same with one of them on or off.
    #[must_use]
    pub fn with(self, to: [i32; 2], is_on: bool) -> Sides {
        let bit = SIDES.iter().position(|it| it.1 == to).map_or(0, |at| 1 << at);
        Sides(if is_on { self.0 | bit } else { self.0 & !bit })
    }

    /// Every shape that a tile can have, of which nobody could tell more apart. They are in the
    /// order in which many programs have them in 12 columns.
    pub fn every() -> impl Iterator<Item = Sides> {
        BLOB.as_flattened().iter().filter_map(|it| it.map(Sides))
    }

    /// Without the corners that nobody could see, as one of the sides beside them ends.
    #[must_use]
    pub fn plain(self) -> Sides {
        let on = |at: usize| self.0 >> (at % 8) & 1 == 1;
        let is_kept = |at: &usize| on(*at) && (at.is_multiple_of(2) || on(at + 7) && on(at + 1));
        Sides((0..8).filter(is_kept).fold(0, |all, at| all | 1 << at))
    }

    /// How badly one fits where another is wanted. A wrong side is worse than all the corners.
    pub(super) fn far(self, wanted: Sides) -> u32 {
        let wrong = self.plain().0 ^ wanted.plain().0;
        (wrong & 0b0101_0101).count_ones() * 5 + (wrong & 0b1010_1010).count_ones()
    }
}

/// How the tiles of a terrain are placed in a sheet. Most sheets do it in one of these ways.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layout {
    /// The edges around a middle, 3 by 3.
    Border,
    /// The same with the corners that go inwards on the right of it, 5 by 3.
    Full,
    /// Only those corners, around something else, 2 by 2.
    Corners,
    /// The edges around a middle with single rows and columns too, 4 by 4.
    Lines,
    /// Every shape there is, 12 by 4, as Godot has it.
    Blob,
    /// The same 7 by 7, where each goes on in the one beside it.
    Loop,
    /// What RPG Maker has: 2 by 3 tiles, whose quarters make up all the others.
    Maker,
    /// Any number of tiles that are all in the middle and look differently.
    Middle,
    /// One side of a tile after the other.
    Sides,
}

/// The shapes of 12 by 4 tiles, as the bits of [`Sides`]. They are those of the template that
/// Godot's documentation has for a terrain that looks at corners and sides.
const BLOB: [[Option<u8>; 12]; 4] = {
    const fn row(it: [u8; 12], gap: usize) -> [Option<u8>; 12] {
        let (mut all, mut at) = ([None; 12], 0);
        while at < 12 {
            if at != gap {
                all[at] = Some(it[at]);
            }
            at += 1;
        }
        all
    }
    [
        row([16, 20, 84, 80, 213, 92, 116, 87, 28, 125, 124, 112], 12),
        row([17, 21, 85, 81, 29, 127, 253, 113, 31, 119, 0, 245], 10),
        row([1, 5, 69, 65, 23, 223, 247, 209, 95, 255, 221, 241], 12),
        row([0, 4, 68, 64, 117, 71, 197, 93, 7, 199, 215, 193], 12),
    ]
};

/// The shapes of 7 by 7 tiles, each of which fits to those beside it. The one that is alone is
/// there three times, of which the first counts.
const LOOP: [[u8; 7]; 7] = [
    [0, 4, 92, 124, 116, 80, 0],
    [16, 20, 87, 223, 241, 21, 64],
    [29, 117, 85, 71, 221, 125, 112],
    [31, 253, 113, 28, 127, 247, 209],
    [23, 199, 213, 95, 255, 245, 81],
    [5, 84, 93, 119, 215, 193, 17],
    [0, 1, 7, 197, 69, 68, 65],
];

impl Layout {
    /// How many tiles it has across and down, if that is always the same.
    pub fn size(self) -> Option<[i32; 2]> {
        match self {
            Layout::Border => Some([3, 3]),
            Layout::Full => Some([5, 3]),
            Layout::Corners => Some([2, 2]),
            Layout::Lines => Some([4, 4]),
            Layout::Blob => Some([12, 4]),
            Layout::Loop => Some([7, 7]),
            Layout::Maker => Some([2, 3]),
            Layout::Middle | Layout::Sides => None,
        }
    }

    /// On which sides a terrain goes on from the tile at a place of the layout. There is none at
    /// some, and none by itself in RPG Maker's.
    pub fn sides(self, [x, y]: [i32; 2]) -> Option<Sides> {
        let along = |at: i32| match at {
            // The fourth one is alone.
            3 => 0..=0,
            _ => (if at > 0 { -1 } else { 0 })..=(if at < 2 { 1 } else { 0 }),
        };
        let border = || {
            let (across, down) = (along(x), along(y));
            Sides::from_fn(|to| across.contains(&to[0]) && down.contains(&to[1]))
        };
        let inwards = |x: i32| {
            let to = [if x == 0 { 1 } else { -1 }, if y == 0 { 1 } else { -1 }];
            Sides::ALL.with(to, false)
        };
        let (column, row) = (usize::try_from(x).ok()?, usize::try_from(y).ok()?);
        match self {
            Layout::Middle => return Some(Sides::ALL),
            Layout::Sides | Layout::Maker => return None,
            _ => {}
        }
        let [wide, tall] = self.size()?;
        if x >= wide || y >= tall {
            return None;
        }
        match self {
            Layout::Full if x > 2 => (y < 2).then(|| inwards(x - 3)),
            Layout::Corners => Some(inwards(x)),
            Layout::Blob => BLOB[row][column].map(Sides),
            Layout::Loop => {
                let is_spare = matches!([x, y], [6, 0] | [0, 6]);
                (!is_spare).then(|| Sides(LOOP[row][column]))
            }
            _ => Some(border()),
        }
    }
}

/// A number for a place that looks as if it came by chance, and is always the same.
pub fn chance([x, y]: [i32; 2]) -> u32 {
    let mut it = (x as u32).wrapping_mul(0x9e37_79b1) ^ (y as u32).wrapping_mul(0x85eb_ca77);
    it = (it ^ it >> 15).wrapping_mul(0x2c1b_3c6d);
    it = (it ^ it >> 12).wrapping_mul(0x297a_2d39);
    it ^ it >> 15
}

/// One of some tiles, by chance, with how often each comes up beside the others.
fn one_of(tiles: &[u32], terrain: &Terrain, at: [i32; 2]) -> u32 {
    let often = |it: &u32| u64::from(terrain.often(*it));
    let mut left = u64::from(chance(at)) % tiles.iter().map(often).sum::<u64>().max(1);
    let is_it = |it: &&u32| {
        let is_it = left < often(it);
        left = left.saturating_sub(often(it));
        is_it
    };
    tiles.iter().find(is_it).or(tiles.first()).copied().unwrap_or_default()
}

/// Gives every place in an area the tile of its terrain that fits. Past the edges of the map
/// everything goes on.
pub fn fit(layer: &mut MapLayer, set: &TileSet, area: Area, whole: Area) {
    let terrain_at = |layer: &MapLayer, at: [i32; 2]| {
        layer.cell(at).tile().and_then(|it| set.terrain_of(it)).map(|it| it.0)
    };
    // Only what is where counts, and not which tile it has, so the order doesn't matter.
    for at in area.and(whole).pixels() {
        let Some(tile) = layer.cell(at).tile() else { continue };
        let Some((of, sides)) = set.terrain_of(tile) else { continue };
        let terrain = &set.terrains[of];
        let wanted = Sides::from_fn(|[x, y]| {
            let to = [at[0] + x, at[1] + y];
            let goes_on = |it: usize| it == of || terrain.joins.contains(&set.terrains[it].name);
            !whole.has(to) || terrain_at(layer, to).is_some_and(goes_on)
        });
        let Some(least) = terrain.tiles.values().map(|it| it.far(wanted)).min() else { continue };
        if sides.far(wanted) == least {
            // It fits already. Maybe somebody has chosen it among those that do.
            continue;
        }
        let best: Vec<u32> =
            terrain.tiles.iter().filter(|it| it.1.far(wanted) == least).map(|it| *it.0).collect();
        layer.set(at, Cell::new(one_of(&best, terrain, at)));
    }
}

#[cfg(test)]
mod tests {
    use super::super::model::Map;
    use super::*;

    /// A sheet with a terrain in the block at its top left, and the corners that go inwards.
    fn sheet() -> TileSet {
        let mut set = TileSet::new("a.png", [8, 8]);
        let block = Area::new(0, 0, 4, 4).pixels();
        let mut path = Terrain::new("path", [0; 4]);
        let of = |layout: Layout, at| layout.sides(at).unwrap();
        path.tiles.extend(block.map(|[x, y]| ((y * 10 + x) as u32, of(Layout::Lines, [x, y]))));
        for [x, y] in Area::new(0, 0, 2, 2).pixels() {
            path.tiles.insert((y * 10 + x + 5) as u32, of(Layout::Corners, [x, y]));
        }
        set.terrains.push(path);
        set
    }

    fn drawn(rows: &[&str]) -> Vec<Vec<u32>> {
        let size = [rows[0].len() as i32, rows.len() as i32];
        let map = Map::new(size, [8, 8]);
        let mut layer = map.tile_layer("a", "a.tiles");
        for at in map.area().pixels() {
            if rows[at[1] as usize].as_bytes()[at[0] as usize] == b'#' {
                layer.set(at, Cell::new(11));
            }
        }
        fit(&mut layer, &sheet(), map.area(), map.area());
        let row = |y| (0..size[0]).map(|x| layer.cell([x, y]).tile().unwrap_or(99)).collect();
        (0..size[1]).map(row).collect()
    }

    #[test]
    fn a_block_gets_its_edges() {
        let seen = drawn(&[".....", ".###.", ".###.", ".###.", "....."]);
        assert_eq!(seen[1], [99, 0, 1, 2, 99]);
        assert_eq!(seen[2], [99, 10, 11, 12, 99]);
        assert_eq!(seen[3], [99, 20, 21, 22, 99]);
    }

    #[test]
    fn single_rows_and_columns_have_their_own() {
        let seen = drawn(&["......", ".#.##.", ".#....", ".#..#.", "......"]);
        assert_eq!([seen[1][1], seen[2][1], seen[3][1]], [3, 13, 23]);
        assert_eq!([seen[1][3], seen[1][4]], [30, 32]);
        assert_eq!(seen[3][4], 33);
    }

    #[test]
    fn corners_go_inwards_and_the_map_goes_on_past_its_edges() {
        // One corner of nine is missing.
        let seen = drawn(&["#####", "#####", "##.##", "#####", "#####"]);
        assert_eq!(seen[1][1], 5, "nothing is at its lower right");
        assert_eq!([seen[1][3], seen[3][1], seen[3][3]], [6, 15, 16]);
        assert_eq!([seen[0][0], seen[4][4]], [11, 11]);
        assert_eq!([seen[1][2], seen[2][1]], [21, 12]);
    }

    #[test]
    fn what_fits_already_stays() {
        let mut set = sheet();
        set.terrains[0].tiles.insert(50, Sides::ALL);
        let map = Map::new([3, 3], [8, 8]);
        let mut layer = map.tile_layer("a", "a.tiles");
        map.area().pixels().for_each(|at| _ = layer.set(at, Cell::new(50)));
        fit(&mut layer, &set, map.area(), map.area());
        assert_eq!(layer.cell([1, 1]).tile(), Some(50));
    }

    #[test]
    fn sides_have_names() {
        let sides = Sides::named("e ne n nonsense");
        assert_eq!(sides.name(), "n ne e");
        assert!(sides.has([1, -1]) && !sides.has([0, 1]));
        assert_eq!(sides.with([1, -1], false).with([0, 1], true).name(), "n e s");
        let names = |of: Layout, at| of.sides(at).map(Sides::name);
        assert_eq!(names(Layout::Border, [0, 0]).unwrap(), "e se s");
        assert_eq!(names(Layout::Lines, [3, 1]).unwrap(), "n s");
        assert_eq!(names(Layout::Lines, [3, 3]).unwrap(), "");
        assert_eq!(names(Layout::Full, [3, 2]), None);
        assert_eq!(Layout::Full.sides([4, 1]), Layout::Corners.sides([1, 1]));
        assert_eq!(Layout::Middle.sides([5, 9]), Some(Sides::ALL));
        assert_eq!(Sides::named("ne").plain(), Sides::default(), "nobody sees such a corner");
    }
    #[test]
    fn the_large_layouts_have_every_shape_once() {
        let all: Vec<_> = Sides::every().collect();
        assert_eq!(all.len(), 47);
        for layout in [Layout::Blob, Layout::Loop] {
            let [wide, tall] = layout.size().unwrap();
            let places = Area::new(0, 0, wide, tall).pixels();
            let found: Vec<_> = places.filter_map(|it| layout.sides(it)).collect();
            assert_eq!(found.len(), 47, "{layout:?}");
            for it in &all {
                assert_eq!(it.plain(), *it);
                assert!(found.contains(it), "{layout:?} is without {}", it.name());
            }
        }
        // In the one that goes around, what is beside each other fits.
        for [x, y] in Area::new(0, 0, 7, 7).pixels() {
            let (Some(it), Some(right)) =
                (Layout::Loop.sides([x, y]), Layout::Loop.sides([x + 1, y]))
            else {
                continue;
            };
            assert_eq!(it.has([1, 0]), right.has([-1, 0]), "at {x}, {y}");
        }
    }

    #[test]
    fn one_goes_on_into_another() {
        let mut set = sheet();
        let mut bridge = Terrain::new("bridge", [0; 4]);
        bridge.tiles.insert(60, Sides::ALL);
        set.terrains.push(bridge);
        let map = Map::new([3, 1], [8, 8]);
        let drawn = |set: &TileSet| {
            let mut layer = map.tile_layer("a", "a.tiles");
            layer.set([0, 0], Cell::new(0));
            layer.set([1, 0], Cell::new(60));
            fit(&mut layer, set, map.area(), map.area());
            layer.cell([0, 0]).tile()
        };
        assert_eq!(drawn(&set), Some(12));
        set.terrains[0].joins.push("bridge".to_owned());
        assert_eq!(drawn(&set), Some(11));
    }

    #[test]
    fn some_looks_come_more_often() {
        let mut it = Terrain::new("grass", [0; 4]);
        it.often.insert(1, 9);
        let count = |it: &Terrain| {
            let places = Area::new(0, 0, 50, 50).pixels();
            places.filter(|at| one_of(&[1, 2], it, *at) == 1).count()
        };
        assert!((2150..2350).contains(&count(&it)), "{}", count(&it));
        it.often.clear();
        assert!((1150..1350).contains(&count(&it)), "{}", count(&it));
    }
}
