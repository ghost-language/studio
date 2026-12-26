//! Moves particles and draws them.

use super::settings::{Playback, Range, Settings, along, mix_colors, mix_numbers};
use crate::canvas::{Bit, Canvas, Picture};
use crate::color::Color;
use crate::paint::Area;
use std::cell::Cell;
use std::rc::Rc;

/// How wide one without an image is, if nothing says so.
pub const PLAIN_SIZE: f32 = 4.0;

/// One of them.
#[derive(Clone, Copy, Debug)]
pub(super) struct Particle {
    pub at: [f32; 2],
    pub speed: [f32; 2],
    turn: f32,
    spin: f32,
    age: f32,
    lifetime: f32,
    scale: f32,
    /// Which frame it shows, from 0 to 1, if that is another one for each.
    pick: f32,
}

/// The frames that particles go through, in the order they are shown.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Frames {
    /// Where each is in the picture.
    parts: Vec<Area>,
    /// The frames in the order they are shown, and when each of them ends, in seconds.
    steps: Vec<(u32, f32)>,
}

impl Frames {
    /// The one frame that a still image is.
    pub fn still(part: Area) -> Frames {
        Frames { parts: vec![part], steps: vec![(0, 1.0)] }
    }

    /// Frames in the order they are shown, each with how long that is, in seconds.
    pub fn new(shown: impl IntoIterator<Item = (Area, f64)>) -> Frames {
        let (mut frames, mut end) = (Frames::default(), 0.0);
        for (part, time) in shown {
            let known = frames.parts.iter().position(|it| *it == part);
            let at = known.unwrap_or_else(|| {
                frames.parts.push(part);
                frames.parts.len() - 1
            });
            end += time.max(0.001) as f32;
            frames.steps.push((at as u32, end));
        }
        frames
    }

    /// Whether there is nothing to choose.
    pub fn is_still(&self) -> bool {
        self.parts.len() < 2
    }

    /// How large each is.
    fn size(&self) -> [f32; 2] {
        let part = self.parts.first().copied().unwrap_or_default();
        [part.width, part.height].map(|side| side.max(1) as f32)
    }

    /// Which part of the picture a particle shows.
    fn part_of(&self, particle: &Particle, playback: Playback) -> u32 {
        let Some((_, length)) = self.steps.last() else { return 0 };
        let time = match playback {
            Playback::Loop => particle.age % length,
            Playback::Lifetime => particle.age / particle.lifetime * length,
            // However long each is shown, none comes more often than the others.
            Playback::Random => {
                let last = self.parts.len() as u32 - 1;
                return ((particle.pick * self.parts.len() as f32) as u32).min(last);
            }
        };
        let step = self.steps.partition_point(|(_, end)| *end <= time);
        self.steps[step.min(self.steps.len() - 1)].0
    }
}

/// An image that particles have, or a sprite.
#[derive(Clone)]
pub struct Look {
    /// The picture it is in.
    pub picture: Rc<Picture>,
    /// What of it they show.
    pub frames: Rc<Frames>,
}

/// Particles that come from one place.
pub struct System {
    /// What they are like.
    pub settings: Settings,
    /// What they show instead of a shape.
    pub look: Option<Look>,
    /// Whether more of them begin as time goes by.
    pub is_emitting: bool,
    /// The oldest come first, and are drawn below the others.
    pub(super) alive: Vec<Particle>,
    /// Where they come from, and where that was at the last update.
    place: [f32; 2],
    before: Option<[f32; 2]>,
    /// The part of the next one that has come together already.
    due: f32,
    random: u64,
}

thread_local! {
    /// How many there have been, so that no two do the same.
    static MADE: Cell<u64> = const { Cell::new(0) };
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

impl System {
    /// Particles that are like that, of which there are none yet.
    pub fn new(settings: Settings, look: Option<Look>) -> System {
        let number = MADE.with(|made| {
            made.set(made.get() + 1);
            made.get()
        });
        System {
            settings,
            look,
            is_emitting: true,
            alive: Vec::new(),
            place: [0.0; 2],
            before: None,
            due: 0.0,
            random: number.wrapping_mul(0x9e37_79b9_7f4a_7c15),
        }
    }

    /// The same as ever from here on, for a picture that has to be the same each time.
    pub fn begin_with(&mut self, number: u64) {
        self.random = number.wrapping_mul(0x9e37_79b9_7f4a_7c15);
    }

    /// How many there are.
    pub fn count(&self) -> usize {
        self.alive.len()
    }

    /// How many bytes they take.
    pub fn weight(&self) -> usize {
        self.alive.capacity() * size_of::<Particle>()
    }

    /// Moves the place they come from. Those that are there already stay where they are.
    pub fn set_place(&mut self, place: [f32; 2]) {
        self.place = place;
    }

    /// Lets more of them begin again.
    pub fn start(&mut self) {
        self.is_emitting = true;
        // Nothing begins on the way that the place went in between.
        self.before = None;
    }

    /// Takes all of them away.
    pub fn clear(&mut self) {
        self.alive.clear();
    }

    /// A random number from 0 to 1.
    fn random(&mut self) -> f32 {
        // SplitMix64, which is good from its first number on.
        let next = self.random.wrapping_add(0x9e37_79b9_7f4a_7c15);
        self.random = next;
        let mixed = (next ^ (next >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        let mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((mixed ^ (mixed >> 31)) >> 40) as f32 / (1u64 << 24) as f32
    }

    fn within(&mut self, [least, most]: Range) -> f32 {
        mix_numbers(least, most, self.random())
    }

    /// Lets one begin at a place, if there is room for it.
    fn add(&mut self, at: [f32; 2], age: f32) {
        if self.alive.len() >= self.settings.max {
            return;
        }
        let direction = self.settings.direction + (self.random() - 0.5) * self.settings.spread;
        let speed = self.within(self.settings.speed);
        let mut particle = Particle {
            at: [0, 1].map(|side| at[side] + (self.random() - 0.5) * self.settings.area[side]),
            speed: [direction.cos() * speed, direction.sin() * speed],
            turn: self.within(self.settings.rotation),
            spin: self.within(self.settings.spin),
            age: 0.0,
            lifetime: self.within(self.settings.lifetime),
            scale: 1.0 - self.settings.size_variation * self.random(),
            pick: self.random(),
        };
        if particle.go_on(&self.settings, age) {
            self.alive.push(particle);
        }
    }

    /// Moves them on, and lets as many begin as come in that time.
    pub fn update(&mut self, seconds: f32) {
        let settings = &self.settings;
        self.alive.retain_mut(|particle| particle.go_on(settings, seconds));
        let place = self.place;
        let before = self.before.replace(place).unwrap_or(place);
        if !self.is_emitting || self.settings.rate <= 0.0 || seconds <= 0.0 {
            return;
        }
        // Those of one update begin one after another, on the way that the place has gone.
        // Any that would be gone already, or for which there is no room, are not counted out.
        let due = self.due + self.settings.rate * seconds;
        let count = due.floor();
        self.due = due - count;
        let useful = count.min(self.settings.max as f32);
        for number in 0..useful as usize {
            let share = (number as f32 + 1.0) / useful;
            let at = [0, 1].map(|side| mix_numbers(before[side], place[side], share));
            self.add(at, seconds * (1.0 - share));
        }
    }

    /// Lets many begin at once.
    pub fn emit(&mut self, count: usize) {
        for _ in 0..count.min(self.settings.max) {
            self.add(self.place, 0.0);
        }
    }

    /// Draws them.
    pub fn draw(&self, canvas: &mut Canvas) {
        let shape;
        let look = match &self.look {
            Some(look) => Some((&*look.picture, &*look.frames)),
            None => {
                shape = canvas.shape(self.settings.shape).map(|picture| {
                    let [width, height] = picture.size().map(|side| side as i32);
                    (picture, Frames::still(Area { x: 0, y: 0, width, height }))
                });
                shape.as_ref().map(|(picture, frames)| (&**picture, frames))
            }
        };
        let [width, height] = match &self.look {
            Some(look) => look.frames.size(),
            None => [PLAIN_SIZE; 2],
        };
        let settings = &self.settings;
        let moving = look.map(|(_, frames)| frames).filter(|frames| !frames.is_still());
        let bits = self.alive.iter().map(|particle| {
            let share = particle.age / particle.lifetime;
            let size = along(&settings.sizes, share, mix_numbers).unwrap_or(width) * particle.scale;
            Bit {
                at: particle.at,
                turn: particle.turn,
                size: [size, size * height / width],
                color: along(&settings.colors, share, mix_colors).unwrap_or(Color::WHITE),
                part: moving.map_or(0, |frames| frames.part_of(particle, settings.playback)),
            }
        });
        let image = look.map(|(picture, frames)| (picture, &*frames.parts));
        canvas.draw_bits(image, settings.blend, bits);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn system(change: impl FnOnce(&mut Settings)) -> System {
        let mut settings = Settings { lifetime: [1.0; 2], ..Settings::default() };
        change(&mut settings);
        System::new(settings, None)
    }

    #[test]
    fn as_many_begin_as_were_asked_for() {
        // Less than one for each update, which has to add up.
        let mut slow = system(|settings| settings.rate = 10.0);
        (0..60).for_each(|_| slow.update(1.0 / 64.0));
        assert_eq!(slow.count(), 9);
        // After a second, as many end as begin.
        (0..600).for_each(|_| slow.update(1.0 / 64.0));
        assert!((9..=10).contains(&slow.count()), "{}", slow.count());
        slow.is_emitting = false;
        slow.update(1.0);
        assert_eq!(slow.count(), 0);
        slow.emit(7);
        assert_eq!(slow.count(), 7);
    }

    #[test]
    fn there_are_never_too_many() {
        let mut many = system(|settings| (settings.rate, settings.max) = (1e9, 100));
        many.update(0.5);
        assert!(many.count() <= 100);
        many.emit(usize::MAX);
        assert_eq!(many.count(), 100);
        // Longer than any lives.
        many.update(1e6);
        assert!(many.count() <= 100);
    }

    #[test]
    fn a_place_that_moves_leaves_a_trail() {
        let mut trail = system(|settings| (settings.rate, settings.speed) = (100.0, [0.0; 2]));
        trail.set_place([50.0, 0.0]);
        trail.update(0.0);
        trail.set_place([150.0, 0.0]);
        trail.update(0.1);
        let across: Vec<f32> = trail.alive.iter().map(|it| it.at[0].round()).collect();
        assert_eq!(across, [60.0, 70.0, 80.0, 90.0, 100.0, 110.0, 120.0, 130.0, 140.0, 150.0]);
    }

    #[test]
    fn gravity_pulls_and_drag_slows() {
        let still = |settings: &mut Settings| {
            (settings.speed, settings.gravity) = ([0.0; 2], [0.0, 100.0]);
        };
        let mut falling = system(still);
        falling.emit(1);
        (0..50).for_each(|_| falling.update(0.01));
        let free = falling.alive[0].speed;
        assert!(free[0] == 0.0 && (free[1] - 50.0).abs() < 0.1, "{free:?}");
        let mut braked = system(|settings| {
            still(settings);
            settings.drag = 5.0;
        });
        braked.emit(1);
        (0..50).for_each(|_| braked.update(0.01));
        assert!(braked.alive[0].speed[1] < 20.0);
    }

    #[test]
    fn each_shows_the_frame_that_is_its_turn() {
        let part = |x| Area { x, y: 0, width: 8, height: 4 };
        // The second one is shown twice, as one that goes back and forth does.
        let shown = [(part(0), 0.1), (part(8), 0.2), (part(16), 0.1), (part(8), 0.2)];
        let frames = Frames::new(shown);
        assert_eq!((frames.parts.len(), frames.size(), frames.is_still()), (3, [8.0, 4.0], false));
        let at = |age: f32, playback| {
            let mut system = system(|settings| settings.lifetime = [3.0; 2]);
            system.emit(1);
            let particle = Particle { age, pick: age / 3.0, ..system.alive[0] };
            frames.part_of(&particle, playback)
        };
        let loops = [0.0, 0.05, 0.15, 0.35, 0.5, 0.65, 0.75].map(|age| at(age, Playback::Loop));
        assert_eq!(loops, [0, 0, 1, 2, 1, 0, 1]);
        let once = [0.0, 0.4, 1.0, 1.7, 2.5, 3.0].map(|age| at(age, Playback::Lifetime));
        assert_eq!(once, [0, 0, 1, 2, 1, 1]);
        let picked = [0.0, 0.9, 1.1, 1.9, 2.1, 3.0].map(|age| at(age, Playback::Random));
        assert_eq!(picked, [0, 0, 1, 1, 2, 2]);
    }
}
