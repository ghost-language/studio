//! What is known of the tiles in a picture, as it is open, and what a press on one of them says.

use std::fs;
use std::path::PathBuf;
use std::time::Instant;

use rune::Pixels;
use studio_core::map::{Sides, TileDocument, TileSet, TileShape};
use studio_core::sprite::{Area, from_png};

use crate::art::Art;
use crate::camera::Camera;
use crate::files::Content;
use crate::maps::MapArt;
use crate::saving::{Upkeep, Work};
use crate::sheets::Lent;
use crate::studio::Studio;

/// What a press on a tile says of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    /// Which part of it is in the way.
    Solid,
    /// What else it is, such as water.
    Flags,
    /// That it is of a terrain, and on which sides that goes on.
    Terrain,
    /// Which tiles it shows one after the other.
    Moving,
    /// What else is to be known of it.
    Values,
}

impl Mark {
    /// Every one, with what it is called and the key that takes it.
    pub const ALL: [(Mark, &'static str, char); 5] = [
        (Mark::Solid, "Collision", '1'),
        (Mark::Flags, "Flags", '2'),
        (Mark::Terrain, "Terrains", '3'),
        (Mark::Moving, "Animations", '4'),
        (Mark::Values, "Values", '5'),
    ];
}

/// How tiles are marked with a terrain.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum By {
    /// A block with a border around it.
    Block,
    /// A block with something else in its middle, which has the inner corners.
    Hole,
    /// One side of a tile after the other.
    Side,
}

impl By {
    pub const ALL: [(By, &'static str); 3] =
        [(By::Block, "Block"), (By::Hole, "Hole"), (By::Side, "Sides")];
}

/// What the pointer is in the middle of.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Marking {
    /// Tiles get the shape of the brush, or are no more in the way.
    Solid(bool),
    /// Tiles get a flag, or lose it.
    Flag(bool),
    /// A block becomes a terrain, or no more.
    Block { from: [i32; 2], is_away: bool },
    /// Single sides do.
    Sides { is_away: bool },
    /// Tiles are gone over that one shows after the other.
    Moving { from: [i32; 2], is_away: bool },
}

/// The file of a sheet that is open.
pub struct TilesEditor {
    pub document: TileDocument,
    /// The folder it is in, from which its picture is found.
    folder: PathBuf,
    /// The picture as large as it is, or why there is none.
    pub picture: Result<([i32; 2], Pixels), String>,
    /// Whether that is one that isn't saved yet.
    is_lent: bool,
    /// Where the pointer is, in pixels of the picture.
    pub hover: Option<[f32; 2]>,
    pub marking: Option<Marking>,
    /// The terrain that tiles are marked with.
    pub terrain: usize,
    /// The flag that they are.
    pub flag: usize,
    /// The tile whose shape, values or animation is seen.
    pub chosen: Option<u32>,
    /// When it was opened, from which its tiles move.
    pub since: Instant,
    upkeep: Upkeep,
}

impl Work for TilesEditor {
    fn is_changed(&self) -> bool {
        self.document.is_changed()
    }

    fn revision(&self) -> u64 {
        self.document.revision()
    }

    fn is_busy(&self) -> bool {
        self.document.is_busy()
    }

    fn bytes(&self) -> Result<Vec<u8>, String> {
        Ok(self.document.set().write().into_bytes())
    }

    fn upkeep(&self) -> &Upkeep {
        &self.upkeep
    }

    fn upkeep_mut(&mut self) -> &mut Upkeep {
        &mut self.upkeep
    }
}

impl TilesEditor {
    pub fn new(set: TileSet, folder: PathBuf) -> TilesEditor {
        let mut editor = TilesEditor {
            document: TileDocument::new(set),
            folder,
            picture: Err(String::new()),
            is_lent: false,
            hover: None,
            marking: None,
            terrain: 0,
            flag: 0,
            chosen: None,
            since: Instant::now(),
            upkeep: Upkeep::default(),
        };
        editor.read_picture();
        editor
    }

    /// Reads its picture, which can have changed.
    pub fn read_picture(&mut self) {
        let name = &self.document.set().picture;
        let bytes = fs::read(self.folder.join(name)).map_err(|why| match why.kind() {
            std::io::ErrorKind::NotFound => format!("There is no `{name}` beside it."),
            _ => format!("Its picture `{name}` can't be read: {why}."),
        });
        let read = |bytes: Vec<u8>| {
            from_png(&bytes).map_err(|why| format!("Its picture `{name}` can't be read: {why}."))
        };
        self.picture = bytes.and_then(read).map(|it| {
            let (wide, tall) = (it.width(), it.height());
            ([wide, tall], Pixels::from_rgba(wide as u32, tall as u32, it.bytes()))
        });
    }

    /// Shows its picture as it is drawn on now, though that isn't saved.
    pub fn borrow_picture(&mut self, lent: &Lent) {
        let place = fs::canonicalize(self.folder.join(&self.document.set().picture)).ok();
        match place.and_then(|it| lent.get(&it)) {
            Some(it) => {
                let (wide, tall) = (it.width(), it.height());
                let pixels = Pixels::from_rgba(wide as u32, tall as u32, it.bytes());
                (self.picture, self.is_lent) = (Ok(([wide, tall], pixels)), true);
            }
            None if self.is_lent => {
                self.is_lent = false;
                self.read_picture();
            }
            None => {}
        }
    }

    pub fn camera(&self) -> Camera {
        let [wide, tall] = self.picture.as_ref().map_or([256, 256], |it| it.0);
        Camera::new(wide as u32, tall as u32)
    }

    /// How many tiles there are across and down.
    pub fn grid(&self) -> [i32; 2] {
        self.picture.as_ref().map_or([0, 0], |it| self.document.set().grid(it.0))
    }

    /// Where a tile is in the picture.
    pub fn area(&self, tile: u32) -> Area {
        self.document.set().place(tile, self.grid()[0])
    }

    /// The place of the tile that is somewhere in the picture, across and down. It is the
    /// nearest one if there is none.
    pub fn place(&self, at: [f32; 2]) -> [i32; 2] {
        let (set, grid) = (self.document.set(), self.grid());
        [0, 1].map(|side| {
            let step = (set.tile[side] + set.spacing) as f32;
            let place = ((at[side] - set.margin as f32) / step).floor() as i32;
            place.clamp(0, (grid[side] - 1).max(0))
        })
    }

    /// The number of the tile at a place.
    pub fn tile(&self, [x, y]: [i32; 2]) -> u32 {
        (y * self.grid()[0] + x).max(0) as u32
    }

    /// The tile that the pointer is on, if it is on one.
    pub fn hovered(&self) -> Option<u32> {
        let at = self.hover?;
        let grid = self.grid();
        let tile = self.tile(self.place(at));
        let area = self.area(tile);
        let is_on = area.has(at.map(|it| it.floor() as i32));
        (is_on && grid[0] > 0 && grid[1] > 0).then_some(tile)
    }

    /// Which side of its tile a place is on: -1, 0 or 1 across and down.
    pub fn side(&self, at: [f32; 2]) -> [i32; 2] {
        let area = self.area(self.tile(self.place(at)));
        let (from, size) = ([area.x, area.y], [area.w, area.h]);
        [0, 1].map(|side| {
            let part = (at[side] - from[side] as f32) * 3.0 / size[side] as f32;
            (part.floor() as i32 - 1).clamp(-1, 1)
        })
    }

    /// The button goes down on a tile, or what was begun goes on.
    pub fn press(&mut self, tools: &MapArt, at: [f32; 2], is_other: bool) {
        if self.hovered().is_none() {
            return;
        }
        let (place, tile) = (self.place(at), self.tile(self.place(at)));
        self.marking = match tools.mark {
            Mark::Solid => {
                self.chosen = Some(tile);
                self.document.begin("Collision");
                // What has the shape already loses it, as one does with the others.
                let is_it = self.document.set().shape(tile).as_ref() == Some(&tools.shape);
                Some(Marking::Solid(!is_other && !is_it))
            }
            Mark::Flags => {
                if self.document.set().flags.is_empty() {
                    self.flag = self.document.add_flag();
                }
                self.document.begin("Flag");
                let has_it = self
                    .document
                    .set()
                    .flags
                    .get(self.flag)
                    .is_some_and(|it| it.tiles.contains(&tile));
                Some(Marking::Flag(!is_other && !has_it))
            }
            Mark::Terrain => {
                if self.document.set().terrains.is_empty() {
                    self.terrain = self.document.add_terrain();
                }
                self.document.begin("Terrain");
                Some(if tools.by == By::Side {
                    // Pressing a side that is on takes it away, as one does with the others.
                    let of = self.document.set().terrain_of(tile).filter(|it| it.0 == self.terrain);
                    let to = self.side(at);
                    let is_on = of.is_some_and(|it| to == [0, 0] || it.1.has(to));
                    Marking::Sides { is_away: is_other || is_on }
                } else {
                    Marking::Block { from: place, is_away: is_other }
                })
            }
            Mark::Moving => {
                self.document.begin("Animation");
                // One press only chooses. A later picture stands for the tile that shows it.
                let moving = &self.document.set().moving;
                let is_in = |it: &&u32| moving[it].frames.contains(&tile);
                let first = moving.keys().find(is_in).filter(|_| !moving.contains_key(&tile));
                self.chosen = Some(first.copied().unwrap_or(tile));
                Some(Marking::Moving { from: place, is_away: is_other })
            }
            Mark::Values => {
                self.chosen = Some(tile);
                None
            }
        };
        self.go_over(tools, at);
    }

    /// The pointer goes over tiles while the button is down.
    pub fn go_over(&mut self, tools: &MapArt, at: [f32; 2]) {
        let (place, columns, terrain) = (self.place(at), self.grid()[0], self.terrain);
        let (tile, side) = (self.tile(place), self.side(at));
        match self.marking {
            Some(Marking::Solid(is_solid)) => {
                self.chosen = Some(tile);
                self.document.change(|set| set.set_shape(tile, is_solid.then_some(&tools.shape)));
            }
            Some(Marking::Flag(has_it)) => {
                let flag = self.flag;
                self.document.change(|set| {
                    let Some(it) = set.flags.get_mut(flag) else { return };
                    if has_it {
                        it.tiles.insert(tile);
                    } else {
                        it.tiles.remove(&tile);
                    }
                });
            }
            Some(Marking::Block { from, is_away }) => {
                let block = Area::between(from, place);
                let is_hole = tools.by == By::Hole;
                self.document.change_anew(|set| {
                    if is_hole {
                        set.set_hole(terrain, block, columns, is_away);
                    } else {
                        set.set_block(terrain, block, columns, is_away);
                    }
                });
            }
            Some(Marking::Sides { is_away }) => self.document.change(|set| {
                let was = set.terrain_of(tile).filter(|it| it.0 == terrain).map(|it| it.1);
                let sides = match (side, is_away) {
                    // Its middle is the tile itself.
                    ([0, 0], true) => None,
                    ([0, 0], false) => Some(was.unwrap_or_default()),
                    (side, _) => match was {
                        None if is_away => None,
                        was => Some(was.unwrap_or(Sides::default()).with(side, !is_away)),
                    },
                };
                set.set_sides(terrain, tile, sides);
            }),
            Some(Marking::Moving { is_away: true, .. }) => {
                let tiles = self.together(tools.together);
                self.document.change(|set| set.moving.retain(|it, _| !tiles.contains(it)));
            }
            Some(Marking::Moving { from, .. }) if tools.together != [1, 1] => {
                let size = tools.together;
                // Within one picture, nothing has been said yet.
                let is_one = (0..2).all(|it| place[it] - from[it] < size[it]);
                self.document.change_anew(|set| {
                    if !is_one {
                        set.set_moving_together(from, place, size, columns);
                    }
                });
            }
            Some(Marking::Moving { from, .. }) => {
                let (from, to) = (self.tile(from), tile);
                // Going back over them, the first is still the one that is on the map.
                let frames = if from <= to {
                    (from..=to).collect()
                } else {
                    (to..=from).rev().collect::<Vec<_>>()
                };
                self.document.change_anew(|set| {
                    if frames.len() > 1 {
                        set.set_moving(frames);
                    }
                });
            }
            None => {}
        }
    }

    /// The tile that is seen and those that move together with it.
    pub fn together(&self, size: [i32; 2]) -> Vec<u32> {
        let Some(chosen) = self.chosen else { return Vec::new() };
        let columns = self.grid()[0].max(1);
        let at = [chosen as i32 % columns, chosen as i32 / columns];
        let all = Area::new(at[0], at[1], size[0], size[1]);
        let is_there = |it: &[i32; 2]| it[0] < columns;
        all.pixels().filter(is_there).map(|it| self.tile(it)).collect()
    }

    /// Whether the tile that is seen has the shape of the brush. It then changes with it.
    pub fn is_shaped(&self, shape: &TileShape) -> bool {
        self.chosen.and_then(|it| self.document.set().shape(it)).as_ref() == Some(shape)
    }

    /// The button is lifted, or what was begun is let go of.
    pub fn release(&mut self, is_kept: bool) {
        self.marking = None;
        if is_kept { self.document.settle() } else { self.document.cancel() }
    }
}

impl Studio {
    /// The file of a sheet that is seen.
    pub fn tiles(&self) -> Option<&TilesEditor> {
        match &self.opened()?.content {
            Content::Tiles(editor) => Some(editor),
            _ => None,
        }
    }

    /// Does something to the file of a sheet that is seen.
    pub fn change_tiles<T>(
        &mut self,
        act: impl FnOnce(&mut TilesEditor, &mut MapArt, &mut Art) -> T,
    ) -> Option<T> {
        let shown = self.tabs.shown_mut()?;
        let Content::Tiles(editor) = &mut shown.opened.content else { return None };
        let answer = act(editor, &mut self.map_art, &mut self.art);
        editor.terrain = editor.terrain.min(editor.document.set().terrains.len().max(1) - 1);
        editor.flag = editor.flag.min(editor.document.set().flags.len().max(1) - 1);
        shown.is_kept |= editor.document.is_changed();
        Some(answer)
    }
}
