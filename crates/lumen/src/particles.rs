//! Sparks, smoke, rain and whatever else is many small things that live for a moment.
//! A game or a file says what they are like, and Lumen moves and draws all of them at once.
//!
//! [`System`] is all of it that knows of no game, which is why the editor shows exactly what a
//! game will.

mod class;
pub mod file;
mod flow;
mod settings;
mod system;

pub use class::{Loaded, Particles, class, reread};
pub use settings::{
    MOST, Playback, Range, SHAPES, Settings, Stop, along, evenly, in_order, is_even, mix_colors,
    mix_numbers,
};
pub use system::{Frames, Look, System};
