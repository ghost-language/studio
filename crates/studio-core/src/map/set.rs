//! What somebody does to the tiles of a sheet, and how it is undone.

use super::history::History;
use super::patch::{Sides, patch};
use super::tiles::{Flag, Moving, Terrain, TileSet};
use crate::sprite::{Area, Rgba};

/// What terrains and flags are marked with, one after the other.
const COLORS: [Rgba; 8] = [
    [35, 121, 234, 255],
    [47, 167, 90, 255],
    [240, 138, 28, 255],
    [138, 85, 221, 255],
    [229, 72, 61, 255],
    [30, 166, 180, 255],
    [214, 88, 160, 255],
    [150, 140, 60, 255],
];

/// What is known of the tiles in a picture, as it is worked on.
#[derive(Debug)]
pub struct TileDocument {
    now: TileSet,
    history: History<TileSet>,
    /// What it was before what isn't done yet, and what that is called.
    busy: Option<(&'static str, TileSet)>,
    revision: u64,
}

impl TileDocument {
    /// One with what was just read or made.
    pub fn new(set: TileSet) -> TileDocument {
        TileDocument { now: set, history: History::default(), busy: None, revision: 0 }
    }

    /// What is known of the tiles.
    pub fn set(&self) -> &TileSet {
        &self.now
    }

    /// Counts up with each change that can be seen.
    pub fn revision(&self) -> u64 {
        self.revision
    }

    /// Whether the pointer is in the middle of something.
    pub fn is_busy(&self) -> bool {
        self.busy.is_some()
    }

    /// Whether something was done since it was saved.
    pub fn is_changed(&self) -> bool {
        self.history.is_changed()
    }

    /// Says that it is saved as it is now, or that it isn't however much is undone.
    pub fn set_saved(&mut self, is_saved: bool) {
        self.history.set_saved(is_saved);
    }

    /// What undo would undo.
    pub fn can_undo(&self) -> Option<&'static str> {
        self.history.name(true)
    }

    /// What redo would do again.
    pub fn can_redo(&self) -> Option<&'static str> {
        self.history.name(false)
    }

    /// Takes back what was done last, or does it again.
    pub fn go(&mut self, is_back: bool) {
        if self.busy.is_some() {
            return self.cancel();
        }
        self.revision += u64::from(self.history.go(is_back, &mut self.now));
    }

    /// Does something that can be undone.
    pub fn edit(&mut self, name: &'static str, edit: impl FnOnce(&mut TileSet)) {
        self.settle();
        self.begin(name);
        self.change(edit);
        self.settle();
    }

    /// Begins something that is one thing to undo, however often it is changed until it is done.
    pub fn begin(&mut self, name: &'static str) {
        self.settle();
        self.busy = Some((name, self.now.clone()));
    }

    /// Changes something, in the middle of what has begun.
    pub fn change(&mut self, edit: impl FnOnce(&mut TileSet)) {
        edit(&mut self.now);
        self.revision += 1;
    }

    /// The same from how it was when it began, for something that goes from a place to another.
    pub fn change_anew(&mut self, edit: impl FnOnce(&mut TileSet)) {
        if let Some((_, before)) = &self.busy {
            self.now = before.clone();
        }
        self.change(edit);
    }

    /// Ends what has begun, as it is.
    pub fn settle(&mut self) {
        if let Some((name, before)) = self.busy.take()
            && before != self.now
        {
            self.history.remember(name, before);
        }
    }

    /// Ends what has begun, as if it had never.
    pub fn cancel(&mut self) {
        if let Some((_, before)) = self.busy.take() {
            self.now = before;
            self.revision += 1;
        }
    }

    /// Adds a terrain without tiles. Answers its place.
    pub fn add_terrain(&mut self) -> usize {
        let count = self.now.terrains.len();
        let has = |name: &String| self.now.terrains.iter().any(|it| it.name == *name);
        let name = (1..).map(|at| format!("Terrain {at}")).find(|it| !has(it));
        let (name, color) = (name.unwrap_or_default(), COLORS[count % COLORS.len()]);
        self.edit("New terrain", |set| {
            set.terrains.push(Terrain { name, color, tiles: Default::default() });
        });
        count
    }

    /// Adds a flag that no tile has yet. Answers its place.
    pub fn add_flag(&mut self) -> usize {
        let count = self.now.flags.len();
        let has = |name: &String| self.now.flags.iter().any(|it| it.name == *name);
        let name = (1..).map(|at| format!("flag{at}")).find(|it| !has(it)).unwrap_or_default();
        let color = COLORS[count % COLORS.len()];
        self.edit("New flag", |set| {
            set.flags.push(Flag { name, color, tiles: Default::default() });
        });
        count
    }

    /// Takes a flag away from all tiles.
    pub fn delete_flag(&mut self, at: usize) {
        self.edit("Delete flag", |set| {
            if at < set.flags.len() {
                set.flags.remove(at);
            }
        });
    }

    /// Forgets a terrain. Its tiles stay.
    pub fn delete_terrain(&mut self, at: usize) {
        self.edit("Delete terrain", |set| {
            if at < set.terrains.len() {
                set.terrains.remove(at);
            }
        });
    }
}

impl TileSet {
    /// Has a block of tiles be a terrain's, by how such blocks mostly are, or no more.
    pub fn set_block(&mut self, terrain: usize, block: Area, columns: i32, is_away: bool) {
        for at in block.pixels() {
            let sides = patch([block.w, block.h], [at[0] - block.x, at[1] - block.y]);
            self.set_sides(terrain, (at[1] * columns + at[0]) as u32, (!is_away).then_some(sides));
        }
    }

    /// The same for a block that has something else in its middle, such as an island: the corner
    /// that is towards the middle doesn't go on.
    pub fn set_hole(&mut self, terrain: usize, block: Area, columns: i32, is_away: bool) {
        let to = |at: i32, size: i32| match at {
            _ if size < 2 => 0,
            0 => 1,
            _ if at == size - 1 => -1,
            _ => 0,
        };
        for [x, y] in block.pixels() {
            let inwards = [to(x - block.x, block.w), to(y - block.y, block.h)];
            let sides = Sides::ALL.with(inwards, false);
            let sides = if inwards.contains(&0) { Sides::ALL } else { sides };
            self.set_sides(terrain, (y * columns + x) as u32, (!is_away).then_some(sides));
        }
    }

    /// Says on which sides a terrain goes on from a tile, or that the tile is none of its. A tile
    /// is of a single terrain.
    pub fn set_sides(&mut self, terrain: usize, tile: u32, sides: Option<Sides>) {
        if terrain >= self.terrains.len() {
            return;
        }
        match sides {
            Some(sides) => {
                self.terrains.iter_mut().for_each(|it| _ = it.tiles.remove(&tile));
                self.terrains[terrain].tiles.insert(tile, sides);
            }
            None => _ = self.terrains[terrain].tiles.remove(&tile),
        }
    }

    /// Has several tiles move together, such as those of a tree. `size` is how many it has across
    /// and down, and its pictures are from one place to the other, beside or under each other.
    pub fn set_moving_together(
        &mut self,
        from: [i32; 2],
        to: [i32; 2],
        size: [i32; 2],
        columns: i32,
    ) {
        let by = [0, 1].map(|side| (to[side] - from[side]).div_euclid(size[side].max(1)).max(0));
        let steps = Area::new(0, 0, by[0] + 1, by[1] + 1);
        for [x, y] in Area::new(from[0], from[1], size[0], size[1]).pixels() {
            let frame = |[i, j]: [i32; 2]| (y + j * size[1]) * columns + x + i * size[0];
            let is_there = |[i, _]: &[i32; 2]| x + i * size[0] < columns;
            let frames = steps.pixels().filter(is_there).map(|it| frame(it) as u32);
            self.set_moving(frames.collect());
        }
    }

    /// Has a tile show others one after the other. With fewer than two it stands still.
    pub fn set_moving(&mut self, frames: Vec<u32>) {
        let Some(first) = frames.first().copied() else { return };
        if frames.len() < 2 {
            self.moving.remove(&first);
            return;
        }
        let time = self.moving.get(&first).map_or(120, |it| it.time);
        self.moving.insert(first, Moving { frames, time });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn document() -> TileDocument {
        TileDocument::new(TileSet::new("a.png", [16, 16]))
    }

    #[test]
    fn a_hole_has_the_inner_corners() {
        let mut it = document();
        it.add_terrain();
        let mut set = it.set().clone();
        set.set_hole(0, Area::new(2, 1, 2, 2), 8, false);
        let missing = |tile: u32, to| !set.terrains[0].tiles[&tile].has(to);
        assert!(missing(10, [1, 1]) && missing(11, [-1, 1]));
        assert!(missing(18, [1, -1]) && missing(19, [-1, -1]));
        assert!(!missing(10, [-1, -1]) && !missing(10, [1, 0]));
    }

    #[test]
    fn tiles_move_together() {
        let mut set = TileSet::new("a.png", [16, 16]);
        set.set_moving_together([1, 1], [6, 2], [2, 2], 8);
        assert_eq!(set.moving[&9].frames, [9, 11, 13]);
        assert_eq!(set.moving[&18].frames, [18, 20, 22]);
        assert_eq!(set.moving.len(), 4);
        set.set_moving_together([1, 1], [2, 2], [2, 2], 8);
        assert!(set.moving.is_empty(), "one picture doesn't move");
    }

    #[test]
    fn a_stroke_is_one_thing_to_undo() {
        let mut it = document();
        it.begin("Solid");
        for tile in 0..5 {
            it.change(|set| _ = set.solid.insert(tile));
        }
        it.settle();
        assert!(it.is_changed());
        assert_eq!(it.can_undo(), Some("Solid"));
        it.go(true);
        assert!(it.set().solid.is_empty() && !it.is_changed());
        it.go(false);
        assert_eq!(it.set().solid.len(), 5);
        // What makes no difference is nothing to undo.
        it.edit("Solid", |set| _ = set.solid.insert(3));
        it.go(true);
        assert_eq!(it.can_undo(), None);
        it.begin("Solid");
        it.change(|set| _ = set.solid.insert(9));
        it.go(true);
        assert!(it.set().solid.is_empty() && !it.is_busy());
        it.begin("Solid");
        it.change_anew(|set| set.solid.extend(1..9));
        it.change_anew(|set| set.solid.extend(1..3));
        it.settle();
        assert_eq!(it.set().solid.len(), 2);
    }

    #[test]
    fn a_block_becomes_a_terrain_and_a_tile_is_of_one_only() {
        let mut it = document();
        let (path, wall) = (it.add_terrain(), it.add_terrain());
        assert_eq!(it.set().terrains[wall].name, "Terrain 2");
        it.edit("Terrain", |set| set.set_block(path, Area::new(1, 0, 3, 3), 8, false));
        assert_eq!(it.set().terrains[path].tiles[&1].name(), "e se s");
        assert_eq!(it.set().terrain_of(10), Some((path, Sides::ALL)));
        it.edit("Terrain", |set| set.set_sides(wall, 10, Some(Sides::default())));
        assert_eq!(it.set().terrain_of(10), Some((wall, Sides::default())));
        assert_eq!(it.set().terrains[path].tiles.len(), 8);
        it.edit("Terrain", |set| set.set_block(path, Area::new(1, 0, 3, 3), 8, true));
        assert!(it.set().terrains[path].tiles.is_empty());
        it.delete_terrain(path);
        assert_eq!(it.set().terrains.len(), 1);
    }

    #[test]
    fn flags_are_made_and_taken_away() {
        let mut it = document();
        assert_eq!([it.add_flag(), it.add_flag()], [0, 1]);
        it.edit("Flag", |set| _ = set.flags[1].tiles.insert(3));
        assert_eq!(it.set().flags_of(3).collect::<Vec<_>>(), ["flag2"]);
        it.delete_flag(0);
        assert_eq!(it.add_flag(), 1);
        assert_eq!(it.set().flags[1].name, "flag1");
        it.go(true);
        it.go(true);
        assert_eq!(it.set().flags.len(), 2);
    }

    #[test]
    fn a_tile_moves_through_others_and_stands_still_again() {
        let mut it = document();
        it.edit("Animation", |set| set.set_moving(vec![4, 5, 6]));
        it.edit("Animation", |set| {
            if let Some(it) = set.moving.get_mut(&4) {
                it.time = 80;
            }
        });
        it.edit("Animation", |set| set.set_moving(vec![4, 5]));
        assert_eq!(it.set().moving[&4], Moving { frames: vec![4, 5], time: 80 });
        it.edit("Animation", |set| set.set_moving(vec![4]));
        assert!(it.set().moving.is_empty());
    }
}
