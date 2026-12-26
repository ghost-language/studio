//! Auto tiles, such as grass, water or a wall, whose tiles find their own edges.
//!
//! A tile says on which of its eight sides the same goes on, and each place gets the one that says
//! what is really beside it. Lumen Studio does the same while somebody draws (`map/patch.rs` in
//! `studio-core`), and a test there holds both to the same answers.

use crate::json::{self, Value as Json};
use std::collections::BTreeMap;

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

/// One of the auto tiles of a tileset.
pub struct AutoTile {
    pub name: String,
    /// Its tiles, and on which sides each goes on, with a bit for each.
    pub tiles: BTreeMap<u32, u8>,
    /// How often some come up beside others that fit as well.
    probability: BTreeMap<u32, u32>,
    /// The names of others that it goes on into.
    connects_to: Vec<String>,
}

fn sides(names: &str) -> u8 {
    let bit = |name| SIDES.iter().position(|it| it.0 == name).map_or(0, |at| 1 << at);
    names.split_whitespace().fold(0, |all, name| all | bit(name))
}

/// Without the corners that nobody could see, as one of the sides beside them ends.
fn plain(sides: u8) -> u8 {
    let is_on = |at: usize| sides >> (at % 8) & 1 == 1;
    let is_kept =
        |at: &usize| is_on(*at) && (at.is_multiple_of(2) || is_on(at + 7) && is_on(at + 1));
    (0..8).filter(is_kept).fold(0, |all, at| all | 1 << at)
}

/// How badly one fits where another is wanted. A wrong side is worse than all the corners.
fn far(sides: u8, wanted: u8) -> u32 {
    let wrong = plain(sides) ^ plain(wanted);
    (wrong & 0b0101_0101).count_ones() * 5 + (wrong & 0b1010_1010).count_ones()
}

/// A number for a place that looks as if it came by chance, and is always the same.
fn chance([x, y]: [i32; 2]) -> u32 {
    let mut it = (x as u32).wrapping_mul(0x9e37_79b1) ^ (y as u32).wrapping_mul(0x85eb_ca77);
    it = (it ^ it >> 15).wrapping_mul(0x2c1b_3c6d);
    it = (it ^ it >> 12).wrapping_mul(0x297a_2d39);
    it ^ it >> 15
}

impl AutoTile {
    pub fn read(from: &Json) -> AutoTile {
        let by_tile = |name| {
            let fields = from.get(name).and_then(Json::as_object).unwrap_or_default().iter();
            fields.filter_map(|(tile, it)| Some((tile.parse::<u32>().ok()?, it)))
        };
        let names = json::list(from, "connectsTo").iter().filter_map(Json::as_str);
        AutoTile {
            name: json::text(from, "name").unwrap_or_default().to_owned(),
            tiles: by_tile("tiles")
                .map(|(tile, it)| (tile, sides(it.as_str().unwrap_or_default())))
                .collect(),
            probability: by_tile("probability")
                .filter_map(|(tile, it)| Some((tile, it.as_i64()?.clamp(1, 1000) as u32)))
                .collect(),
            connects_to: names.map(str::to_owned).collect(),
        }
    }

    /// One of some tiles, by chance, with how often each comes up beside the others.
    fn one_of(&self, tiles: &[u32], at: [i32; 2]) -> Option<u32> {
        let weight = |it: &u32| u64::from(self.probability.get(it).copied().unwrap_or(1));
        let mut left = u64::from(chance(at)) % tiles.iter().map(weight).sum::<u64>().max(1);
        let is_it = |it: &&u32| {
            let is_it = left < weight(it);
            left = left.saturating_sub(weight(it));
            is_it
        };
        tiles.iter().find(is_it).copied()
    }
}

/// The tile that belongs to a place, where `it` is which of the auto tiles is there and `tile` what
/// it has now. `beside` answers which one is at another place, and `None` past the edges of the map,
/// where everything goes on.
pub fn fitting(
    all: &[AutoTile],
    it: usize,
    tile: Option<u32>,
    at: [i32; 2],
    beside: impl Fn([i32; 2]) -> Option<Option<usize>>,
) -> Option<u32> {
    let of = all.get(it)?;
    let goes_on = |[x, y]: [i32; 2]| match beside([at[0] + x, at[1] + y]) {
        None => true,
        Some(there) => {
            there.is_some_and(|there| there == it || of.connects_to.contains(&all[there].name))
        }
    };
    let is_on = SIDES.iter().enumerate().filter(|(_, side)| goes_on(side.1));
    let wanted = is_on.fold(0, |all, (at, _)| all | 1 << at);
    let least = of.tiles.values().map(|sides| far(*sides, wanted)).min()?;
    // Somebody may have chosen it among those that fit.
    if let Some(tile) =
        tile.filter(|it| of.tiles.get(it).is_some_and(|it| far(*it, wanted) == least))
    {
        return Some(tile);
    }
    let best: Vec<u32> =
        of.tiles.iter().filter(|it| far(*it.1, wanted) == least).map(|it| *it.0).collect();
    of.one_of(&best, at)
}
