//! Sparks, smoke, rain and whatever else is many small things that live for a moment.
//! A game says what they are like, and Lumen moves and draws all of them at once.

use crate::bind::{self, Bound};
use crate::canvas::{Bit, Picture, Shape};
use crate::color::Color;
use crate::engine::Engine;
use crate::image::Image;
use crate::paint::{Area, Blend};
use ghost_lang::fault::Kind;
use ghost_lang::host::{Answer, Call, Class, Value, nearest};
use std::cell::{Cell, RefCell};
use std::f32::consts::{FRAC_PI_2, TAU};
use std::rc::Rc;

/// How many there can be if a game asks for more.
const MOST: usize = 1_000_000;

/// How wide one without an image is, if the game does not say.
const PLAIN_SIZE: f32 = 4.0;

/// Every name of a setting, for a game that got one wrong.
const NAMES: [&str; 17] = [
    "area",
    "blendMode",
    "colors",
    "direction",
    "drag",
    "gravity",
    "image",
    "lifetime",
    "max",
    "rate",
    "rotation",
    "shape",
    "sizes",
    "sizeVariation",
    "speed",
    "spin",
    "spread",
];

/// The least and the most of something that differs from one particle to the next.
type Range = [f32; 2];

/// What particles look like and how they move.
#[derive(Clone)]
struct Settings {
    image: Option<(Rc<Picture>, Area)>,
    /// What it looks like without an image.
    shape: Shape,
    rate: f32,
    max: usize,
    lifetime: Range,
    /// How wide and how tall the place is where they begin.
    area: [f32; 2],
    direction: f32,
    spread: f32,
    speed: Range,
    gravity: [f32; 2],
    drag: f32,
    rotation: Range,
    spin: Range,
    /// How wide each is over its life. Without any, as wide as the image.
    sizes: Vec<f32>,
    size_variation: f32,
    colors: Vec<Color>,
    blend: Blend,
}

impl Default for Settings {
    fn default() -> Settings {
        Settings {
            image: None,
            shape: Shape::Square,
            rate: 50.0,
            max: 10_000,
            lifetime: [0.5, 1.0],
            area: [0.0; 2],
            direction: -FRAC_PI_2,
            spread: TAU,
            speed: [50.0, 100.0],
            gravity: [0.0; 2],
            drag: 0.0,
            rotation: [0.0; 2],
            spin: [0.0; 2],
            sizes: Vec::new(),
            size_variation: 0.0,
            colors: vec![Color::WHITE, Color::WHITE.clear()],
            blend: Blend::Alpha,
        }
    }
}

/// One of them.
#[derive(Clone, Copy, Debug)]
struct Particle {
    at: [f32; 2],
    speed: [f32; 2],
    turn: f32,
    spin: f32,
    age: f32,
    lifetime: f32,
    scale: f32,
}

/// Particles that come from one place.
pub struct Particles {
    settings: RefCell<Settings>,
    /// The oldest come first, and are drawn below the others.
    alive: RefCell<Vec<Particle>>,
    /// Where they come from, and where that was at the last update.
    place: Cell<[f32; 2]>,
    before: Cell<Option<[f32; 2]>>,
    is_emitting: Cell<bool>,
    /// The part of the next one that has come together already.
    due: Cell<f32>,
    random: Cell<u64>,
}

thread_local! {
    /// How many there have been, so that no two do the same.
    static MADE: Cell<u64> = const { Cell::new(0) };
}

/// A value somewhere on the way through a list, from 0 to 1.
fn along<T: Copy>(list: &[T], share: f32, mix: impl Fn(T, T, f32) -> T) -> Option<T> {
    let last = list.len().checked_sub(1)?;
    let at = share.clamp(0.0, 1.0) * last as f32;
    let first = (at as usize).min(last);
    Some(mix(list[first], list[(first + 1).min(last)], at - first as f32))
}

fn mix_numbers(from: f32, to: f32, share: f32) -> f32 {
    from + (to - from) * share
}

fn mix_colors(from: Color, to: Color, share: f32) -> Color {
    let mix = |index: usize| {
        (mix_numbers(f32::from(from.0[index]), f32::from(to.0[index]), share) + 0.5) as u8
    };
    Color([mix(0), mix(1), mix(2), mix(3)])
}

impl Particle {
    /// Moves it on, and says whether it is still there.
    fn go_on(&mut self, settings: &Settings, seconds: f32) -> bool {
        self.age += seconds;
        if self.age >= self.lifetime {
            return false;
        }
        let kept = (-settings.drag * seconds).exp();
        for side in 0..2 {
            self.speed[side] = (self.speed[side] + settings.gravity[side] * seconds) * kept;
            self.at[side] += self.speed[side] * seconds;
        }
        self.turn += self.spin * seconds;
        true
    }
}

impl Particles {
    fn new(settings: Settings) -> Particles {
        let number = MADE.with(|made| {
            made.set(made.get() + 1);
            made.get()
        });
        Particles {
            settings: RefCell::new(settings),
            alive: RefCell::default(),
            place: Cell::default(),
            before: Cell::default(),
            is_emitting: Cell::new(true),
            due: Cell::default(),
            random: Cell::new(number.wrapping_mul(0x9e37_79b9_7f4a_7c15)),
        }
    }

    /// A random number from 0 to 1.
    fn random(&self) -> f32 {
        // SplitMix64, which is good from its first number on.
        let next = self.random.get().wrapping_add(0x9e37_79b9_7f4a_7c15);
        self.random.set(next);
        let mixed = (next ^ (next >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        let mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((mixed ^ (mixed >> 31)) >> 40) as f32 / (1u64 << 24) as f32
    }

    fn within(&self, [least, most]: Range) -> f32 {
        mix_numbers(least, most, self.random())
    }

    /// Lets one begin at a place, if there is room for it.
    fn add(&self, settings: &Settings, at: [f32; 2], age: f32) {
        if self.alive.borrow().len() >= settings.max {
            return;
        }
        let direction = settings.direction + (self.random() - 0.5) * settings.spread;
        let speed = self.within(settings.speed);
        let mut particle = Particle {
            at: [0, 1].map(|side| at[side] + (self.random() - 0.5) * settings.area[side]),
            speed: [direction.cos() * speed, direction.sin() * speed],
            turn: self.within(settings.rotation),
            spin: self.within(settings.spin),
            age: 0.0,
            lifetime: self.within(settings.lifetime),
            scale: 1.0 - settings.size_variation * self.random(),
        };
        if particle.go_on(settings, age) {
            self.alive.borrow_mut().push(particle);
        }
    }

    fn update(&self, seconds: f32) {
        let settings = self.settings.borrow();
        self.alive.borrow_mut().retain_mut(|particle| particle.go_on(&settings, seconds));
        let place = self.place.get();
        let before = self.before.replace(Some(place)).unwrap_or(place);
        if !self.is_emitting.get() || settings.rate <= 0.0 || seconds <= 0.0 {
            return;
        }
        // Those of one update begin one after another, on the way that the place has gone.
        // Any that would be gone already, or for which there is no room, are not counted out.
        let due = self.due.get() + settings.rate * seconds;
        let count = due.floor();
        self.due.set(due - count);
        let useful = count.min(settings.max as f32);
        for number in 0..useful as usize {
            let share = (number as f32 + 1.0) / useful;
            let at = [0, 1].map(|side| mix_numbers(before[side], place[side], share));
            self.add(&settings, at, seconds * (1.0 - share));
        }
    }

    fn emit(&self, count: usize) {
        let settings = self.settings.borrow();
        for _ in 0..count.min(settings.max) {
            self.add(&settings, self.place.get(), 0.0);
        }
    }

    fn draw(&self, engine: &Engine) {
        let settings = self.settings.borrow();
        let mut canvas = engine.canvas.borrow_mut();
        let (image, [width, height]) = match &settings.image {
            Some((picture, part)) => {
                (Some((picture.clone(), *part)), [part.width as f32, part.height as f32])
            }
            None => {
                let shape = canvas.shape(settings.shape).map(|picture| {
                    let [width, height] = picture.size().map(|side| side as i32);
                    (picture, Area { x: 0, y: 0, width, height })
                });
                (shape, [PLAIN_SIZE; 2])
            }
        };
        let image = image.as_ref().map(|(picture, part)| (&**picture, *part));
        let alive = self.alive.borrow();
        let bits = alive.iter().map(|particle| {
            let share = particle.age / particle.lifetime;
            let size = along(&settings.sizes, share, mix_numbers).unwrap_or(width) * particle.scale;
            Bit {
                at: particle.at,
                turn: particle.turn,
                size: [size, size * height / width],
                color: along(&settings.colors, share, mix_colors).unwrap_or(Color::WHITE),
            }
        });
        canvas.draw_bits(image, settings.blend, bits);
    }
}

// What a game says

/// Something that a setting can't be, and what it takes.
fn wrong<T>(call: &Call, name: &str, takes: &str) -> Answer<T> {
    bind::wrong(call, 0, format!("can't use this for `{name}`"), format!("it takes {takes}"))
}

fn number(value: &Value) -> Option<f32> {
    let number = match value {
        Value::Integer(number) => *number as f32,
        Value::Decimal(number) => *number as f32,
        _ => return None,
    };
    number.is_finite().then_some(number)
}

fn numbers(value: &Value) -> Option<Vec<f32>> {
    match value {
        Value::List(list) => list.iter().map(number).collect(),
        one => Some(vec![number(one)?]),
    }
}

impl Settings {
    /// Takes over what a map says, and leaves the rest as it is.
    fn change(&mut self, call: &Call) -> Answer<()> {
        let given = match call.value(0)? {
            Value::Map(pairs) => pairs,
            _ => return Err(call.refuse(0, "a map of settings")),
        };
        for (name, value) in &given {
            let Value::String(name) = name else {
                return bind::wrong(call, 0, "can't use a setting without a name", SETTINGS);
            };
            self.change_one(call, name, value)?;
        }
        Ok(())
    }

    fn change_one(&mut self, call: &Call, name: &str, value: &Value) -> Answer<()> {
        let one = |least: f32, takes: &str| match number(value) {
            Some(number) if number >= least => Ok(number),
            _ => wrong(call, name, takes),
        };
        let range = |least: f32| match numbers(value).as_deref() {
            Some([one]) if *one >= least => Ok([*one; 2]),
            Some([from, to]) if from.min(*to) >= least => Ok([from.min(*to), from.max(*to)]),
            _ => {
                let above = if least == 0.0 { " from 0 up" } else { "" };
                let takes = format!(
                    "a number{above}, or a list of the lowest and the highest, such as `[10, 20]`"
                );
                wrong(call, name, &takes)
            }
        };
        let pair = || match numbers(value).as_deref() {
            Some([x, y]) => Ok([*x, *y]),
            _ => wrong(call, name, "a list of two numbers, such as `[0, 100]`"),
        };
        const FROM_ZERO: &str = "a number from 0 up";
        match name {
            "image" => {
                self.image = match value {
                    Value::Null => None,
                    Value::Object(object) => match object.get::<Image>() {
                        Some(image) => Some((image.picture.clone(), image.area())),
                        None => return wrong(call, name, "an `Image`"),
                    },
                    _ => return wrong(call, name, "an `Image`"),
                }
            }
            "shape" => {
                let shape = match value {
                    Value::String(shape) => SHAPES.iter().find(|(known, _)| known == shape),
                    _ => None,
                };
                match shape {
                    Some((_, shape)) => self.shape = *shape,
                    None => return wrong(call, name, "\"square\", \"circle\" or \"glow\""),
                }
            }
            "rate" => self.rate = one(0.0, FROM_ZERO)?,
            "max" => self.max = (one(0.0, FROM_ZERO)? as usize).min(MOST),
            "lifetime" => self.lifetime = range(0.0)?,
            "area" => self.area = pair()?,
            "direction" => self.direction = one(f32::MIN, "an angle in radians")?,
            "spread" => self.spread = one(f32::MIN, "an angle in radians")?,
            "speed" => self.speed = range(f32::MIN)?,
            "gravity" => self.gravity = pair()?,
            "drag" => self.drag = one(0.0, FROM_ZERO)?,
            "rotation" => self.rotation = range(f32::MIN)?,
            "spin" => self.spin = range(f32::MIN)?,
            "sizes" => {
                self.sizes = match numbers(value) {
                    Some(sizes) if sizes.iter().all(|size| *size >= 0.0) => sizes,
                    _ => {
                        return wrong(call, name, "a list of numbers from 0 up, such as `[8, 0]`");
                    }
                }
            }
            "sizeVariation" => match number(value) {
                Some(share @ 0.0..=1.0) => self.size_variation = share,
                _ => return wrong(call, name, "a number from 0 to 1"),
            },
            "colors" => {
                let color = |value: &Value| match value {
                    Value::Object(object) => object.get::<Color>().map(|color| *color),
                    _ => None,
                };
                let colors = match value {
                    Value::List(list) => list.iter().map(color).collect(),
                    one => color(one).map(|color| vec![color]),
                };
                match colors {
                    Some(colors) if !colors.is_empty() => self.colors = colors,
                    _ => {
                        let takes = "a list of colors, such as `[color.yellow, color.red]`";
                        return wrong(call, name, takes);
                    }
                }
            }
            "blendMode" => {
                let Value::String(mode) = value else {
                    return wrong(call, name, BLEND_MODES);
                };
                match Blend::NAMES.iter().find(|(known, _)| known == mode) {
                    Some((_, blend)) => self.blend = *blend,
                    None => return wrong(call, name, BLEND_MODES),
                }
            }
            _ => {
                let help = match nearest(name, NAMES) {
                    Some(meant) => format!("did you mean `{meant}`?"),
                    None => SETTINGS.to_owned(),
                };
                let fault =
                    call.fault_about(0, Kind::Name, format!("particles have no setting `{name}`"));
                return Err(Box::new(fault.with_help(help)));
            }
        }
        Ok(())
    }
}

const SETTINGS: &str = "write settings as in `{ rate: 100, speed: [50, 100] }`";
const SHAPES: [(&str, Shape); 3] =
    [("square", Shape::Square), ("circle", Shape::Circle), ("glow", Shape::Glow)];
const BLEND_MODES: &str = "\"alpha\", \"add\", \"multiply\" or \"none\"";

/// The class of particles.
pub fn class(engine: &Rc<Engine>) -> Class<Particles> {
    let class = Class::<Particles>::new("Particles", "a particle system")
        .text(|particles| format!("Particles: {}", particles.alive.borrow().len()))
        .weight(|particles| particles.alive.borrow().capacity() * size_of::<Particle>());
    Bound::new(engine, class)
        .made_by(0..=1, |_, call| {
            let mut settings = Settings::default();
            if call.count() > 0 {
                settings.change(call)?;
            }
            Ok(Particles::new(settings))
        })
        .method("set", 1, |_, particles, call| {
            // A mistake must not leave half of it.
            let mut settings = particles.settings.borrow().clone();
            settings.change(call)?;
            particles.settings.replace(settings);
            Ok(())
        })
        .method("setPosition", 2, |_, particles, call| {
            let [x, y] = call.numbers()?;
            particles.place.set([x as f32, y as f32]);
            Ok(())
        })
        .method("emit", 1, |_, particles, call| {
            particles.emit(call.number(0)?.max(0.0) as usize);
            Ok(())
        })
        .method("update", 0..=1, |engine, particles, call| {
            let seconds = call.number_or(0, engine.clock.delta.get())?;
            particles.update(seconds.max(0.0) as f32);
            Ok(())
        })
        .method("draw", 0, |engine, particles, _| {
            particles.draw(engine);
            Ok(())
        })
        .method("start", 0, |_, particles, _| {
            particles.is_emitting.set(true);
            // Nothing begins on the way that the place went in between.
            particles.before.set(None);
            Ok(())
        })
        .method("stop", 0, |_, particles, _| {
            particles.is_emitting.set(false);
            Ok(())
        })
        .method("clear", 0, |_, particles, _| {
            particles.alive.borrow_mut().clear();
            Ok(())
        })
        .getter("isEmitting", |particles| particles.is_emitting.get())
        .getter("getCount", |particles| particles.alive.borrow().len() as i64)
        .done()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn particles(change: impl FnOnce(&mut Settings)) -> Particles {
        let mut settings = Settings { lifetime: [1.0; 2], ..Settings::default() };
        change(&mut settings);
        Particles::new(settings)
    }

    fn count(particles: &Particles) -> usize {
        particles.alive.borrow().len()
    }

    #[test]
    fn as_many_begin_as_were_asked_for() {
        // Less than one for each update, which has to add up.
        let slow = particles(|settings| settings.rate = 10.0);
        (0..60).for_each(|_| slow.update(1.0 / 64.0));
        assert_eq!(count(&slow), 9);
        // After a second, as many end as begin.
        (0..600).for_each(|_| slow.update(1.0 / 64.0));
        assert!((9..=10).contains(&count(&slow)), "{}", count(&slow));
        slow.is_emitting.set(false);
        slow.update(1.0);
        assert_eq!(count(&slow), 0);
        slow.emit(7);
        assert_eq!(count(&slow), 7);
    }

    #[test]
    fn there_are_never_too_many() {
        let many = particles(|settings| (settings.rate, settings.max) = (1e9, 100));
        many.update(0.5);
        assert!(count(&many) <= 100);
        many.emit(usize::MAX);
        assert_eq!(count(&many), 100);
        // Longer than any lives.
        many.update(1e6);
        assert!(count(&many) <= 100);
    }

    #[test]
    fn a_place_that_moves_leaves_a_trail() {
        let trail = particles(|settings| (settings.rate, settings.speed) = (100.0, [0.0; 2]));
        trail.place.set([50.0, 0.0]);
        trail.update(0.0);
        trail.place.set([150.0, 0.0]);
        trail.update(0.1);
        let across: Vec<f32> = trail.alive.borrow().iter().map(|it| it.at[0].round()).collect();
        assert_eq!(across, [60.0, 70.0, 80.0, 90.0, 100.0, 110.0, 120.0, 130.0, 140.0, 150.0]);
    }

    #[test]
    fn gravity_pulls_and_drag_slows() {
        let still = |settings: &mut Settings| {
            (settings.speed, settings.gravity) = ([0.0; 2], [0.0, 100.0]);
        };
        let falling = particles(still);
        falling.emit(1);
        (0..50).for_each(|_| falling.update(0.01));
        let free = falling.alive.borrow()[0].speed;
        assert!(free[0] == 0.0 && (free[1] - 50.0).abs() < 0.1, "{free:?}");
        let braked = particles(|settings| {
            still(settings);
            settings.drag = 5.0;
        });
        braked.emit(1);
        (0..50).for_each(|_| braked.update(0.01));
        assert!(braked.alive.borrow()[0].speed[1] < 20.0);
    }

    #[test]
    fn a_list_is_gone_through_evenly() {
        let at = |share| along(&[10.0, 20.0, 0.0], share, mix_numbers);
        assert_eq!(
            [0.0, 0.25, 0.5, 0.75, 1.0, 9.0].map(at),
            [10.0, 15.0, 20.0, 10.0, 0.0, 0.0].map(Some)
        );
        assert_eq!(along(&[], 0.5, mix_numbers), None);
        let gray = mix_colors(Color::WHITE, Color::BLACK, 0.5);
        assert_eq!(gray, Color::rgb(128, 128, 128));
    }
}
