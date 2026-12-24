//! The tiles of a sprite that is a sheet of them, and drawing that keeps to them.

use super::Area;

/// Where the tiles are in a picture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Lattice {
    /// How large one is.
    pub tile: [i32; 2],
    /// How far the first one is from the edge.
    pub margin: i32,
    /// How far they are from each other.
    pub spacing: i32,
}

impl Lattice {
    /// Tiles without anything between them.
    pub fn new(tile: [i32; 2]) -> Lattice {
        Lattice { tile, margin: 0, spacing: 0 }
    }

    /// How far it is from one tile to the next, across and down.
    pub fn step(self) -> [i32; 2] {
        self.tile.map(|it| (it + self.spacing).max(1))
    }

    /// How many whole tiles there are across and down in a picture of a size.
    pub fn count(self, size: [i32; 2]) -> [i32; 2] {
        let step = self.step();
        [0, 1].map(|side| ((size[side] - 2 * self.margin + self.spacing) / step[side]).max(0))
    }

    /// Where a tile is, by its column and its row.
    pub fn area(self, at: [i32; 2]) -> Area {
        let step = self.step();
        let [x, y] = [0, 1].map(|side| self.margin + at[side] * step[side]);
        Area::new(x, y, self.tile[0], self.tile[1])
    }

    /// The column and the row of the tile that a pixel is of. Between them there is none, nor
    /// where the picture ends before the tile does.
    pub fn at(self, pixel: [i32; 2], whole: Area) -> Option<[i32; 2]> {
        let step = self.step();
        let at = [0, 1].map(|side| (pixel[side] - self.margin).div_euclid(step[side]));
        let count = self.count([whole.w, whole.h]);
        let is_there = (0..2).all(|side| (0..count[side]).contains(&at[side]));
        (is_there && self.area(at).has(pixel)).then_some(at)
    }

    /// The tile that is nearest to a pixel, and all of them from one pixel to another.
    pub fn block(self, from: [i32; 2], to: [i32; 2], whole: Area) -> Area {
        let (step, count) = (self.step(), self.count([whole.w, whole.h]));
        if count.contains(&0) {
            return Area::default();
        }
        let near = |pixel: [i32; 2]| {
            let at = |side: usize| (pixel[side] - self.margin).div_euclid(step[side]);
            self.area([0, 1].map(|side| at(side).clamp(0, count[side] - 1)))
        };
        near(from).with(near(to))
    }

    /// How far something whose corner is at a place has to go to be on a tile.
    pub fn to_tile(self, corner: [f32; 2]) -> [f32; 2] {
        let step = self.step();
        [0, 1].map(|side| {
            let (step, from) = (step[side] as f32, self.margin as f32);
            ((corner[side] - from) / step).round() * step + from - corner[side]
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pixel_is_of_a_tile_or_between_them() {
        let it = Lattice { tile: [4, 4], margin: 1, spacing: 2 };
        let whole = Area::new(0, 0, 17, 12);
        assert_eq!(it.count([17, 12]), [2, 2]);
        assert_eq!(it.at([1, 1], whole), Some([0, 0]));
        assert_eq!(it.at([5, 1], whole), None, "it is between two");
        assert_eq!(it.at([7, 10], whole), Some([1, 1]));
        assert_eq!(it.at([14, 1], whole), None, "there is no room for a third");
        assert_eq!(it.area([1, 1]), Area::new(7, 7, 4, 4));
        assert_eq!(it.block([2, 2], [16, 2], whole), Area::new(1, 1, 10, 4));
        assert_eq!(it.to_tile([8.0, 3.0]), [-1.0, -2.0]);
    }
}
