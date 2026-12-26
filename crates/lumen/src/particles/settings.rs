//! What particles look like and how they move.

use crate::canvas::Shape;
use crate::color::Color;
use crate::paint::Blend;
use std::f32::consts::{FRAC_PI_2, TAU};

/// How many there can be if a game asks for more.
pub const MOST: usize = 1_000_000;

/// The least and the most of something that differs from one particle to the next.
pub type Range = [f32; 2];

/// Something that particles have at a moment of their life, from 0 to 1. Between two of them it
/// is a mix of both.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stop<T> {
    /// When.
    pub at: f32,
    /// What.
    pub value: T,
}

/// Has several follow each other, with as much time between each two.
pub fn evenly<T>(values: impl IntoIterator<Item = T, IntoIter: ExactSizeIterator>) -> Vec<Stop<T>> {
    let values = values.into_iter();
    let last = (values.len().max(2) - 1) as f32;
    values.enumerate().map(|(at, value)| Stop { at: at as f32 / last, value }).collect()
}

/// Whether they follow each other as [`evenly`] has them.
pub fn is_even<T>(stops: &[Stop<T>]) -> bool {
    let places = evenly(vec![(); stops.len()]);
    places.iter().zip(stops).all(|(place, stop)| (place.at - stop.at).abs() < 0.0001)
}

/// Brings them in order, each at a moment that there is.
pub fn in_order<T>(mut stops: Vec<Stop<T>>) -> Vec<Stop<T>> {
    stops.iter_mut().for_each(|stop| stop.at = stop.at.clamp(0.0, 1.0));
    stops.sort_by(|one, other| one.at.total_cmp(&other.at));
    stops
}

/// What is there at a moment. Before the first it is what the first is, and after the last what
/// that one is.
pub fn along<T: Copy>(stops: &[Stop<T>], share: f32, mix: impl Fn(T, T, f32) -> T) -> Option<T> {
    let (first, last) = (stops.first()?, stops.last()?);
    let next = stops.iter().position(|stop| stop.at > share);
    Some(match next {
        Some(0) => first.value,
        Some(next) => {
            let (from, to) = (&stops[next - 1], &stops[next]);
            mix(from.value, to.value, (share - from.at) / (to.at - from.at))
        }
        None => last.value,
    })
}

/// A number between two.
pub fn mix_numbers(from: f32, to: f32, share: f32) -> f32 {
    from + (to - from) * share
}

/// A color between two.
pub fn mix_colors(from: Color, to: Color, share: f32) -> Color {
    let mix = |index: usize| {
        (mix_numbers(f32::from(from.0[index]), f32::from(to.0[index]), share) + 0.5) as u8
    };
    Color([mix(0), mix(1), mix(2), mix(3)])
}

/// Which frames of a sprite a particle shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Playback {
    /// All of them, over and over again, each for as long as the sprite says.
    #[default]
    Loop,
    /// All of them once, from its first moment to its last.
    Lifetime,
    /// One of them, which is another one for each particle.
    Random,
}

impl Playback {
    /// What a game and a file call each of them.
    pub const NAMES: [(&str, Playback); 3] =
        [("loop", Playback::Loop), ("lifetime", Playback::Lifetime), ("random", Playback::Random)];
}

/// What particles without an image look like, and what a game and a file call that.
pub const SHAPES: [(&str, Shape); 3] =
    [("square", Shape::Square), ("circle", Shape::Circle), ("glow", Shape::Glow)];

/// What particles look like and how they move.
#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    /// Where their image or their sprite is, as the file with the settings says it. One that a
    /// game gives by itself has no name here.
    pub image: Option<String>,
    /// The animation of the sprite, or `None` for the one that a sprite begins with.
    pub animation: Option<String>,
    /// Which of its frames each shows.
    pub playback: Playback,
    /// What they look like without an image.
    pub shape: Shape,
    /// How many begin in a second.
    pub rate: f32,
    /// How many begin at once when a game says so without a number.
    pub burst: usize,
    /// How many there are at most.
    pub max: usize,
    /// How long each lives, in seconds.
    pub lifetime: Range,
    /// How wide and how tall the place is where they begin.
    pub area: [f32; 2],
    /// Where they go, in radians: 0 is right, and what is more turns to the bottom.
    pub direction: f32,
    /// How far they go apart, which is a full circle for all directions.
    pub spread: f32,
    /// How fast they begin, in pixels per second.
    pub speed: Range,
    /// What pulls them to the right and down, in pixels per second, each second.
    pub gravity: [f32; 2],
    /// How soon they get slower.
    pub drag: f32,
    /// How fast the air around them moves, in pixels per second.
    pub turbulence: f32,
    /// How large its swirls are, in pixels.
    pub turbulence_size: f32,
    /// How far they are turned when they begin.
    pub rotation: Range,
    /// How fast they turn, in radians per second.
    pub spin: Range,
    /// How wide each is over its life. Without any, as wide as the image.
    pub sizes: Vec<Stop<f32>>,
    /// How much smaller than that one can be, from 0 to 1.
    pub size_variation: f32,
    /// What color each has over its life.
    pub colors: Vec<Stop<Color>>,
    /// How they are mixed with what is behind them.
    pub blend: Blend,
    /// For how long the way that each has gone is seen, in seconds.
    pub trail: f32,
    /// How wide that is where it begins, as a part of the particle.
    pub trail_width: f32,
    /// Where the settings are of those that begin where one of these ends, as `image` has it.
    pub sub_emitter: Option<String>,
}

impl Default for Settings {
    fn default() -> Settings {
        Settings {
            image: None,
            animation: None,
            playback: Playback::Loop,
            shape: Shape::Square,
            rate: 50.0,
            burst: 50,
            max: 10_000,
            lifetime: [0.5, 1.0],
            area: [0.0; 2],
            direction: -FRAC_PI_2,
            spread: TAU,
            speed: [50.0, 100.0],
            gravity: [0.0; 2],
            drag: 0.0,
            turbulence: 0.0,
            turbulence_size: 50.0,
            rotation: [0.0; 2],
            spin: [0.0; 2],
            sizes: Vec::new(),
            size_variation: 0.0,
            colors: evenly([Color::WHITE, Color::WHITE.clear()]),
            blend: Blend::Alpha,
            trail: 0.0,
            trail_width: 1.0,
            sub_emitter: None,
        }
    }
}

/// What a setting is called, and how it goes from some settings to others.
pub type Taking = (&'static str, fn(&mut Settings, &Settings));

/// Every setting. A mistake in a name is compared with these.
pub const ALL: [Taking; 25] = [
    ("animation", |to, from| to.animation.clone_from(&from.animation)),
    ("area", |to, from| to.area = from.area),
    ("blendMode", |to, from| to.blend = from.blend),
    ("burst", |to, from| to.burst = from.burst),
    ("colors", |to, from| to.colors.clone_from(&from.colors)),
    ("direction", |to, from| to.direction = from.direction),
    ("drag", |to, from| to.drag = from.drag),
    ("gravity", |to, from| to.gravity = from.gravity),
    ("image", |to, from| to.image.clone_from(&from.image)),
    ("lifetime", |to, from| to.lifetime = from.lifetime),
    ("max", |to, from| to.max = from.max),
    ("playback", |to, from| to.playback = from.playback),
    ("rate", |to, from| to.rate = from.rate),
    ("rotation", |to, from| to.rotation = from.rotation),
    ("shape", |to, from| to.shape = from.shape),
    ("sizeVariation", |to, from| to.size_variation = from.size_variation),
    ("sizes", |to, from| to.sizes.clone_from(&from.sizes)),
    ("speed", |to, from| to.speed = from.speed),
    ("spin", |to, from| to.spin = from.spin),
    ("spread", |to, from| to.spread = from.spread),
    ("subEmitter", |to, from| to.sub_emitter.clone_from(&from.sub_emitter)),
    ("trail", |to, from| to.trail = from.trail),
    ("trailWidth", |to, from| to.trail_width = from.trail_width),
    ("turbulence", |to, from| to.turbulence = from.turbulence),
    ("turbulenceSize", |to, from| to.turbulence_size = from.turbulence_size),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_list_is_gone_through() {
        let even = evenly([10.0, 20.0, 0.0]);
        let at = |stops: &[Stop<f32>], share| along(stops, share, mix_numbers);
        assert_eq!(
            [0.0, 0.25, 0.5, 0.75, 1.0, 9.0].map(|share| at(&even, share)),
            [10.0, 15.0, 20.0, 10.0, 0.0, 0.0].map(Some)
        );
        assert_eq!(at(&[], 0.5), None);
        let uneven = in_order(vec![
            Stop { at: 0.6, value: 0.0 },
            Stop { at: 0.2, value: 8.0 },
            Stop { at: 0.6, value: 4.0 },
        ]);
        assert!(is_even(&even) && is_even(&evenly([1.0])) && !is_even(&uneven));
        assert_eq!(
            [0.0, 0.2, 0.4, 0.6, 1.0].map(|share| at(&uneven, share)),
            [8.0, 8.0, 4.0, 4.0, 4.0].map(Some)
        );
        let gray = mix_colors(Color::WHITE, Color::BLACK, 0.5);
        assert_eq!(gray, Color::rgb(128, 128, 128));
    }
}
