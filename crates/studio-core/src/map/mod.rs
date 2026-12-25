//! Maps: layers of tiles from a sheet, objects over them, and the files they are kept in.
//!
//! None of it knows of a window. A test presses and drags, and looks at the tiles that come out.

mod auto;
mod document;
mod draw;
mod history;
mod model;
mod patch;
mod paths;
mod set;
mod shape;
mod text;
mod tiled;
mod tiles;

pub use auto::Made;
pub use document::{MapDocument, MapTool, MapTools, Press};
pub use draw::{Sheet, SheetError, Sheets, draw, tile_image};
pub use history::History;
pub use model::{
    Cell, Collision, Content, MAP_ENDING, MOST_TILES, Map, MapLayer, MapObject, MapValue, Stamp,
    Turn,
};
pub use patch::{Layout, Sides, fit};
pub use paths::{path_from, path_in};
pub use set::TileDocument;
pub use shape::{Blocker, MOST_CORNERS, Ready, TileShape};
pub use tiled::{from_tiled, is_tiled, name_of};
pub use tiles::{Flag, Moving, TILES_ENDING, Terrain, TileSet};
