//! What new particles begin with, and what can be put in the place of others.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use lumen::canvas::Shape;
use lumen::color::from_hex;
use lumen::paint::Blend;
use lumen::particles::{Settings, Stop, evenly};

use lumen::color::Color;

/// Something that games often have particles for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Template {
    #[default]
    Fire,
    Smoke,
    Sparks,
    Explosion,
    Magic,
    Rain,
    Snow,
    Confetti,
}

fn colors<const N: usize>(all: [(f32, &str); N]) -> Vec<Stop<Color>> {
    let stop = |(at, hex)| Stop { at, value: from_hex(hex).unwrap_or(Color::WHITE) };
    all.into_iter().map(stop).collect()
}

fn sizes<const N: usize>(all: [(f32, f32); N]) -> Vec<Stop<f32>> {
    all.into_iter().map(|(at, value)| Stop { at, value }).collect()
}

impl Template {
    pub const ALL: [Template; 8] = [
        Template::Fire,
        Template::Smoke,
        Template::Sparks,
        Template::Explosion,
        Template::Magic,
        Template::Rain,
        Template::Snow,
        Template::Confetti,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Template::Fire => "Fire",
            Template::Smoke => "Smoke",
            Template::Sparks => "Sparks",
            Template::Explosion => "Explosion",
            Template::Magic => "Magic",
            Template::Rain => "Rain",
            Template::Snow => "Snow",
            Template::Confetti => "Confetti",
        }
    }

    pub fn settings(self) -> Settings {
        let usual = Settings::default();
        match self {
            Template::Fire => Settings {
                shape: Shape::Glow,
                blend: Blend::Add,
                rate: 140.0,
                lifetime: [0.4, 1.0],
                area: [18.0, 4.0],
                spread: 0.6,
                speed: [25.0, 70.0],
                gravity: [0.0, -40.0],
                sizes: sizes([(0.0, 20.0), (0.3, 26.0), (1.0, 4.0)]),
                size_variation: 0.5,
                colors: colors([
                    (0.0, "#ffd97a80"),
                    (0.3, "#ff8a2a78"),
                    (0.7, "#d2301a50"),
                    (1.0, "#40101000"),
                ]),
                turbulence: 18.0,
                turbulence_size: 40.0,
                ..usual
            },
            Template::Smoke => Settings {
                shape: Shape::Glow,
                rate: 16.0,
                lifetime: [1.8, 3.0],
                area: [10.0, 2.0],
                spread: 0.45,
                speed: [18.0, 34.0],
                gravity: [4.0, -3.0],
                sizes: sizes([(0.0, 14.0), (1.0, 60.0)]),
                size_variation: 0.4,
                colors: colors([(0.0, "#9aa2b400"), (0.2, "#9aa2b478"), (1.0, "#6a708000")]),
                turbulence: 16.0,
                turbulence_size: 70.0,
                ..usual
            },
            Template::Sparks => Settings {
                shape: Shape::Circle,
                blend: Blend::Add,
                rate: 45.0,
                lifetime: [0.3, 0.8],
                spread: 1.3,
                speed: [60.0, 150.0],
                gravity: [0.0, 260.0],
                sizes: sizes([(0.0, 3.0), (1.0, 1.0)]),
                size_variation: 0.4,
                colors: colors([
                    (0.0, "#ffffff"),
                    (0.2, "#ffe08a"),
                    (0.7, "#ff8a2a"),
                    (1.0, "#ff401000"),
                ]),
                trail: 0.12,
                trail_width: 0.8,
                ..usual
            },
            Template::Explosion => Settings {
                shape: Shape::Glow,
                blend: Blend::Add,
                rate: 0.0,
                burst: 120,
                lifetime: [0.3, 0.9],
                area: [6.0, 6.0],
                spread: TAU,
                speed: [20.0, 220.0],
                drag: 4.0,
                sizes: sizes([(0.0, 10.0), (0.15, 26.0), (1.0, 2.0)]),
                size_variation: 0.6,
                colors: colors([
                    (0.0, "#fff4d0b0"),
                    (0.2, "#ffb03a90"),
                    (0.6, "#e0401a60"),
                    (1.0, "#30181800"),
                ]),
                ..usual
            },
            Template::Magic => Settings {
                shape: Shape::Glow,
                blend: Blend::Add,
                rate: 60.0,
                lifetime: [0.8, 1.6],
                area: [44.0, 44.0],
                spread: TAU,
                speed: [2.0, 14.0],
                gravity: [0.0, -22.0],
                sizes: sizes([(0.0, 0.0), (0.2, 10.0), (1.0, 0.0)]),
                size_variation: 0.6,
                colors: colors([(0.0, "#a8f0ff"), (0.45, "#8a7bff"), (1.0, "#ff6ad500")]),
                turbulence: 26.0,
                turbulence_size: 36.0,
                trail: 0.35,
                trail_width: 0.4,
                ..usual
            },
            Template::Rain => Settings {
                blend: Blend::Alpha,
                shape: Shape::Circle,
                rate: 260.0,
                lifetime: [0.5, 0.7],
                area: [320.0, 0.0],
                direction: FRAC_PI_2 + 0.08,
                spread: 0.0,
                speed: [260.0, 340.0],
                sizes: sizes([(0.0, 1.5)]),
                size_variation: 0.5,
                colors: colors([(0.0, "#9cc4ff30"), (0.2, "#9cc4ffc0"), (1.0, "#9cc4ff60")]),
                ..usual
            },
            Template::Snow => Settings {
                shape: Shape::Circle,
                rate: 28.0,
                lifetime: [5.0, 8.0],
                area: [320.0, 0.0],
                direction: FRAC_PI_2,
                spread: 0.7,
                speed: [14.0, 30.0],
                sizes: sizes([(0.0, 3.0)]),
                size_variation: 0.6,
                colors: colors([
                    (0.0, "#e8f0ff00"),
                    (0.1, "#e8f0ff"),
                    (0.8, "#e8f0ff"),
                    (1.0, "#e8f0ff00"),
                ]),
                turbulence: 14.0,
                turbulence_size: 90.0,
                ..usual
            },
            Template::Confetti => Settings {
                shape: Shape::Square,
                rate: 0.0,
                burst: 90,
                lifetime: [1.4, 2.4],
                area: [12.0, 0.0],
                spread: 1.2,
                speed: [120.0, 300.0],
                gravity: [0.0, 190.0],
                drag: 1.6,
                rotation: [0.0, TAU],
                spin: [-3.0 * PI, 3.0 * PI],
                sizes: evenly([5.0]),
                size_variation: 0.5,
                colors: colors([
                    (0.0, "#ffd84d"),
                    (0.35, "#ff6a8a"),
                    (0.7, "#6ac8ff"),
                    (1.0, "#8a7bff00"),
                ]),
                ..usual
            },
        }
    }
}
