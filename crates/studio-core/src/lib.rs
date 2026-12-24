//! What Studio knows of games and their files. It has no interface, so that all of it can
//! be tested without one.

mod picture;
mod project;

pub use picture::{Picture, palette};
pub use project::{File, Kind, Project};
