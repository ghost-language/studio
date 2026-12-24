//! Terrains, whose tiles find their own edges.
//!
//! A tile of a terrain says on which of its eight sides the same terrain goes on. After somebody
//! has drawn, each place takes the tile that says what is really beside it.

use super::model::{Cell, MapLayer};
use super::tiles::TileSet;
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
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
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

    /// Without the corners that nobody could see, as one of the sides beside them ends.
    fn plain(self) -> Sides {
        let on = |at: usize| self.0 >> (at % 8) & 1 == 1;
        let is_kept = |at: &usize| on(*at) && (at.is_multiple_of(2) || on(at + 7) && on(at + 1));
        Sides((0..8).filter(is_kept).fold(0, |all, at| all | 1 << at))
    }

    /// How badly one fits where another is wanted. A wrong side is worse than all the corners.
    fn far(self, wanted: Sides) -> u32 {
        let wrong = self.plain().0 ^ wanted.plain().0;
        (wrong & 0b0101_0101).count_ones() * 5 + (wrong & 0b1010_1010).count_ones()
    }
}

/// What the tiles of a block are for, going by where they are in it. Most sheets have terrains in
/// one of these ways: 3 by 3 is the edges around a middle, 4 by 4 has single rows and columns too,
/// and 2 by 2 is the corners that go inwards. Anything else is a middle with several looks.
pub fn patch([w, h]: [i32; 2], [x, y]: [i32; 2]) -> Sides {
    let along = |at: i32, side: i32| match at {
        // The fourth one is alone.
        3 => 0..=0,
        _ => (if at > 0 { -1 } else { 0 })..=(if at < side { 1 } else { 0 }),
    };
    match (w, h) {
        (3, 3) | (4, 4) => {
            let (across, down) = (along(x, 2), along(y, 2));
            Sides::from_fn(|to| across.contains(&to[0]) && down.contains(&to[1]))
        }
        (2, 2) => {
            Sides::ALL.with([if x == 0 { 1 } else { -1 }, if y == 0 { 1 } else { -1 }], false)
        }
        _ => Sides::ALL,
    }
}

/// A number for a place that looks as if it came by chance, and is always the same.
pub fn chance([x, y]: [i32; 2]) -> u32 {
    let mut it = (x as u32).wrapping_mul(0x9e37_79b1) ^ (y as u32).wrapping_mul(0x85eb_ca77);
    it = (it ^ it >> 15).wrapping_mul(0x2c1b_3c6d);
    it = (it ^ it >> 12).wrapping_mul(0x297a_2d39);
    it ^ it >> 15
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
        let Some((terrain, sides)) = set.terrain_of(tile) else { continue };
        let wanted = Sides::from_fn(|[x, y]| {
            let to = [at[0] + x, at[1] + y];
            !whole.has(to) || terrain_at(layer, to) == Some(terrain)
        });
        let tiles = &set.terrains[terrain].tiles;
        let Some(least) = tiles.values().map(|it| it.far(wanted)).min() else { continue };
        if sides.far(wanted) == least {
            // It fits already. Maybe somebody has chosen it among those that do.
            continue;
        }
        let best: Vec<u32> =
            tiles.iter().filter(|it| it.1.far(wanted) == least).map(|it| *it.0).collect();
        layer.set(at, Cell::new(best[chance(at) as usize % best.len()]));
    }
}

#[cfg(test)]
mod tests {
    use super::super::model::Map;
    use super::super::tiles::Terrain;
    use super::*;

    /// A sheet with a terrain in the block at its top left, and the corners that go inwards.
    fn sheet() -> TileSet {
        let mut set = TileSet::new("a.png", [8, 8]);
        let block = Area::new(0, 0, 4, 4).pixels();
        let mut tiles: std::collections::BTreeMap<u32, Sides> =
            block.map(|[x, y]| ((y * 10 + x) as u32, patch([4, 4], [x, y]))).collect();
        for [x, y] in Area::new(0, 0, 2, 2).pixels() {
            tiles.insert((y * 10 + x + 5) as u32, patch([2, 2], [x, y]));
        }
        set.terrains.push(Terrain { name: "path".to_owned(), color: [0; 4], tiles });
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
        assert_eq!(patch([3, 3], [0, 0]).name(), "e se s");
        assert_eq!(patch([4, 4], [3, 1]).name(), "n s");
        assert_eq!(patch([4, 4], [3, 3]).name(), "");
        assert_eq!(patch([5, 1], [3, 0]), Sides::ALL);
        assert_eq!(Sides::named("ne").plain(), Sides::default(), "nobody sees such a corner");
    }
}
