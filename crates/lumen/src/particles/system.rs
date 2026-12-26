//! Moves particles and draws them.

use super::flow::{Flow, PERIOD};
use super::settings::{Playback, Range, Settings, along, mix_colors, mix_numbers};
use crate::canvas::{Bit, Canvas, Knot, Picture, Shape};
use crate::color::Color;
use crate::paint::Area;
use std::cell::Cell;
use std::rc::Rc;

/// How wide one without an image is, if nothing says so.
pub const PLAIN_SIZE: f32 = 4.0;

/// How many steps back each particle knows where it was, if that is seen. The step after the last
/// one is known as well, so that the end of a trail moves on smoothly.
const STEPS: usize = 12;

/// Where a particle was, a step after each other in a circle.
type Tail = [[f32; 2]; STEPS + 1];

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
    /// For how long there have been any, for the air around them.
    time: f32,
    /// Where each of them was, if that is seen, which of the places are the latest, and how long
    /// ago that was.
    tails: Vec<Tail>,
    latest: usize,
    since: f32,
    /// Those that begin where one of these ends.
    pub below: Option<Box<System>>,
    /// Where some have ended just now, and how long ago.
    ended: Vec<([f32; 2], f32)>,
}

thread_local! {
    /// How many there have been, so that no two do the same.
    static MADE: Cell<u64> = const { Cell::new(0) };
}

/// The steps of trails that come in some time.
#[derive(Clone, Copy, Default)]
struct Steps {
    count: usize,
    /// When the first is, and how long it is between two, as parts of the time.
    first: f32,
    between: f32,
    /// How long ago the last one is afterwards.
    since: f32,
}

impl Steps {
    fn within(seconds: f32, since: f32, step: f32) -> Steps {
        // Another length may just have been set.
        let since = since.min(step);
        let all = ((since + seconds) / step).floor();
        // Of many, only the last ones are still seen.
        let count = all.min(STEPS as f32 + 1.0);
        let first = (step * (all - count + 1.0) - since) / seconds.max(f32::MIN_POSITIVE);
        let between = step / seconds.max(f32::MIN_POSITIVE);
        Steps { count: count as usize, first, between, since: since + seconds - all * step }
    }
}

impl Particle {
    /// Moves it on, but no further than to where it ends.
    fn go_on(&mut self, settings: &Settings, flow: Option<&Flow>, seconds: f32) {
        let left = (self.lifetime - self.age).max(0.0).min(seconds);
        self.age += seconds;
        if left <= 0.0 {
            return;
        }
        let kept = (-settings.drag * left).exp();
        let air = flow.map_or([0.0; 2], |flow| flow.at(self.at));
        for (side, air) in air.into_iter().enumerate() {
            self.speed[side] = (self.speed[side] + settings.gravity[side] * left) * kept;
            self.at[side] += (self.speed[side] + air) * left;
        }
        self.turn += self.spin * left;
    }

    fn is_over(&self) -> bool {
        self.age >= self.lifetime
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
            time: 0.0,
            tails: Vec::new(),
            latest: 0,
            since: 0.0,
            below: None,
            ended: Vec::new(),
        }
    }

    /// The same as ever from here on, for a picture that has to be the same each time.
    pub fn begin_with(&mut self, number: u64) {
        self.random = number.wrapping_mul(0x9e37_79b9_7f4a_7c15);
        self.time = 0.0;
        if let Some(below) = &mut self.below {
            below.begin_with(number + 1);
        }
    }

    /// How many there are, with those that began where another one ended.
    pub fn count(&self) -> usize {
        self.alive.len() + self.below.as_ref().map_or(0, |it| it.count())
    }

    /// Whether there is no room for another one.
    pub fn is_full(&self) -> bool {
        self.alive.len() >= self.settings.max || self.below.as_ref().is_some_and(|it| it.is_full())
    }

    /// How many bytes they take.
    pub fn weight(&self) -> usize {
        self.alive.capacity() * size_of::<Particle>()
            + self.tails.capacity() * size_of::<Tail>()
            + self.below.as_ref().map_or(0, |it| it.weight())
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
        self.tails.clear();
        if let Some(below) = &mut self.below {
            below.clear();
        }
    }

    fn flow(&self) -> Option<Flow> {
        Flow::new(self.settings.turbulence, self.settings.turbulence_size, self.time)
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
    fn add(&mut self, at: [f32; 2], age: f32, flow: Option<&Flow>) {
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
        let from = particle.at;
        particle.go_on(&self.settings, flow, age);
        if !particle.is_over() {
            self.alive.push(particle);
            if self.settings.trail > 0.0 {
                self.tails.push([from; STEPS + 1]);
            }
        }
    }

    /// Moves those on that there are, and takes the ones away of which nothing is seen any more.
    fn go_on(&mut self, seconds: f32) {
        let (settings, flow) = (&self.settings, self.flow());
        let trail = settings.trail;
        let mut steps = Steps::default();
        if trail <= 0.0 {
            self.tails.clear();
        } else {
            if self.tails.len() != self.alive.len() {
                self.tails.clear();
                self.tails.extend(self.alive.iter().map(|it| [it.at; STEPS + 1]));
            }
            steps = Steps::within(seconds, self.since, trail / STEPS as f32);
            self.since = steps.since;
        }
        // The way that one has gone is seen until its end gets there as well.
        let is_seen = settings.colors.last().is_none_or(|it| it.value.0[3] > 0);
        let longer = if is_seen { trail } else { 0.0 };
        let mut kept = 0;
        for at in 0..self.alive.len() {
            let mut particle = self.alive[at];
            let (from, was_over) = (particle.at, particle.is_over());
            particle.go_on(settings, flow.as_ref(), seconds);
            let over = particle.age - particle.lifetime;
            if over >= 0.0 {
                if !was_over && self.below.is_some() {
                    self.ended.push((particle.at, over));
                }
                if over >= longer {
                    continue;
                }
            }
            if trail > 0.0 {
                let mut tail = self.tails[at];
                for number in 0..steps.count {
                    let share = steps.first + steps.between * number as f32;
                    let place = [0, 1].map(|it| mix_numbers(from[it], particle.at[it], share));
                    tail[(self.latest + 1 + number) % tail.len()] = place;
                }
                self.tails[kept] = tail;
            }
            self.alive[kept] = particle;
            kept += 1;
        }
        self.alive.truncate(kept);
        self.tails.truncate(kept);
        self.latest = (self.latest + steps.count) % (STEPS + 1);
    }

    /// Moves them on, and lets as many begin as come in that time.
    pub fn update(&mut self, seconds: f32) {
        self.go_on(seconds);
        self.time = (self.time + seconds) % PERIOD;
        self.begin(seconds);
        if let Some(below) = &mut self.below {
            below.is_emitting = false;
            below.update(seconds);
            let (flow, count) = (below.flow(), below.settings.burst);
            for (at, age) in self.ended.drain(..) {
                (0..count.min(below.settings.max)).for_each(|_| below.add(at, age, flow.as_ref()));
            }
        }
    }

    /// Lets as many begin as come in some time.
    fn begin(&mut self, seconds: f32) {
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
        let flow = self.flow();
        for number in 0..useful as usize {
            let share = (number as f32 + 1.0) / useful;
            let at = [0, 1].map(|side| mix_numbers(before[side], place[side], share));
            self.add(at, seconds * (1.0 - share), flow.as_ref());
        }
    }

    /// Lets many begin at once.
    pub fn emit(&mut self, count: usize) {
        for _ in 0..count.min(self.settings.max) {
            self.add(self.place, 0.0, None);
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
        let size_of = |particle: &Particle, share: f32| {
            along(&settings.sizes, share, mix_numbers).unwrap_or(width) * particle.scale
        };
        self.draw_trails(canvas, size_of);
        let moving = look.map(|(_, frames)| frames).filter(|frames| !frames.is_still());
        let bits = self.alive.iter().filter(|particle| !particle.is_over()).map(|particle| {
            let share = particle.age / particle.lifetime;
            let size = size_of(particle, share);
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
        if let Some(below) = &self.below {
            below.draw(canvas);
        }
    }

    /// Draws the ways that they have gone, which get thinner and fade away.
    fn draw_trails(&self, canvas: &mut Canvas, size_of: impl Fn(&Particle, f32) -> f32) {
        let settings = &self.settings;
        if settings.trail <= 0.0 || self.tails.len() != self.alive.len() {
            return;
        }
        let is_glow = settings.shape == Shape::Glow && self.look.is_none();
        let shape = if is_glow { Shape::Glow } else { Shape::Circle };
        let step = settings.trail / STEPS as f32;
        // How long ago each of the places was, as a part of the whole. Only a part of the last
        // piece is seen.
        let since = (self.since / step).clamp(0.0, 1.0);
        canvas.draw_ribbons(shape, settings.blend, self.alive.len(), |at, knots| {
            let (particle, tail) = (&self.alive[at], &self.tails[at]);
            let share = (particle.age / particle.lifetime).min(1.0);
            let width = size_of(particle, share) * settings.trail_width;
            let color = along(&settings.colors, share, mix_colors).unwrap_or(Color::WHITE);
            if width <= 0.0 || color.0[3] == 0 {
                return;
            }
            let mut knot = |at: [f32; 2], ago: f32| {
                let left = 1.0 - ago;
                let [r, g, b, a] = color.0;
                let color = Color([r, g, b, (f32::from(a) * left) as u8]);
                knots.push(Knot { at, width: width * left, color });
            };
            knot(particle.at, 0.0);
            let place = |back: usize| tail[(self.latest + tail.len() - back) % tail.len()];
            for back in 0..STEPS {
                knot(place(back), (since + back as f32) / STEPS as f32);
            }
            let (from, to) = (place(STEPS - 1), place(STEPS));
            knot([0, 1].map(|side| mix_numbers(from[side], to[side], 1.0 - since)), 1.0);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::super::settings::Stop;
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
    fn a_trail_follows_and_gets_there_too() {
        let mut system = system(|settings| {
            (settings.speed, settings.spread, settings.direction) = ([100.0; 2], 0.0, 0.0);
            (settings.rate, settings.trail) = (0.0, 0.24);
            settings.colors.truncate(1);
        });
        system.emit(1);
        // How far the places are behind it, from the latest on.
        let behind = |system: &System| -> Vec<f32> {
            let (head, tail) = (system.alive[0].at[0], system.tails[0]);
            let place = |back: usize| tail[(system.latest + tail.len() - back) % tail.len()][0];
            (0..=STEPS).map(|back| head - place(back)).collect()
        };
        // Whether the updates are short or long, there is a place for every fiftieth of a second.
        for seconds in [0.005, 0.03, 0.017, 0.3] {
            system.clear();
            system.emit(1);
            while system.alive[0].age < 0.6 {
                system.update(seconds);
            }
            for (back, far) in behind(&system).into_iter().enumerate() {
                let wanted = (system.since + back as f32 * 0.02) * 100.0;
                assert!((far - wanted).abs() < 0.1, "{seconds}: {back} {far} {wanted}");
            }
        }
        // It stands where it ended until all of the way has come there.
        while !system.alive[0].is_over() {
            system.update(0.01);
        }
        let end = system.alive[0].at[0];
        assert!((end - 100.0).abs() < 0.1, "{end}");
        system.update(0.2);
        assert_eq!((system.count(), system.alive[0].at[0]), (1, end));
        system.update(0.1);
        assert_eq!((system.count(), system.tails.len()), (0, 0));
        // One that has faded away is gone at once.
        system.settings.colors = vec![Stop { at: 0.0, value: Color::WHITE.clear() }];
        system.emit(1);
        system.update(1.01);
        assert_eq!(system.count(), 0);
        // It can be turned on and off at any time.
        system.settings.trail = 0.0;
        system.emit(3);
        system.settings.trail = 1.0;
        system.emit(1);
        system.update(0.1);
        assert_eq!((system.count(), system.tails.len()), (4, 4));
    }

    #[test]
    fn others_begin_where_one_ends() {
        let mut rockets = system(|settings| {
            (settings.rate, settings.spread, settings.speed) = (0.0, 0.0, [100.0; 2]);
        });
        let sparks =
            Settings { burst: 5, speed: [0.0; 2], lifetime: [2.0; 2], ..rockets.settings.clone() };
        rockets.below = Some(Box::new(System::new(sparks, None)));
        rockets.emit(2);
        (0..9).for_each(|_| rockets.update(0.1));
        assert_eq!(rockets.count(), 2);
        rockets.update(0.15);
        let below = rockets.below.as_ref().unwrap();
        assert_eq!((rockets.alive.len(), below.alive.len()), (0, 10));
        // They begin where it ended, and not where it was seen the last time.
        assert!(
            below.alive.iter().all(|it| it.at[0].abs() < 0.1 && (it.at[1] + 100.0).abs() < 0.1)
        );
        assert!(below.alive.iter().all(|it| (it.age - 0.05).abs() < 0.01));
        rockets.update(1.0);
        assert_eq!(rockets.count(), 10, "none of them begin by themselves");
        rockets.clear();
        assert_eq!(rockets.count(), 0);
    }

    #[test]
    fn turbulence_moves_what_stands_still() {
        let mut still = system(|settings| {
            (settings.speed, settings.turbulence, settings.area) = ([0.0; 2], 40.0, [400.0; 2]);
        });
        still.settings.lifetime = [5.0; 2];
        still.emit(200);
        let before: Vec<[f32; 2]> = still.alive.iter().map(|it| it.at).collect();
        (0..20).for_each(|_| still.update(0.05));
        let far =
            |(from, to): (&[f32; 2], &Particle)| (to.at[0] - from[0]).hypot(to.at[1] - from[1]);
        let far: f32 = before.iter().zip(&still.alive).map(far).sum::<f32>() / 200.0;
        assert!((10.0..40.0).contains(&far), "{far}");
        assert!(still.alive.iter().all(|it| it.speed == [0.0; 2]), "it adds up to nothing");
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
