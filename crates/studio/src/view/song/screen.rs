//! What is on the screen of an instrument: each of its parts draws there what it does right now.
//! The line is what comes out of it, and what is grey is what it was before, or where it goes to.

use std::f32::consts::TAU;

use lumen::synth::dial::TIMES;
use lumen::synth::effect::{Kind, bent};
use lumen::synth::patch::{
    self, FILTER_AT, LOUDNESS_AT, MOTION_AT, SECOND_AT, filter, loudness, motion, wave,
};
use lumen::synth::{envelope, filter as tones, scatter, wave as waves};
use rune::{Color, LineCap, Shape, ShapeGradient};

use crate::song::desk::BANDS;
use crate::song::{Part, SongEditor};
use crate::theme::*;

/// How tall a screen is for those who draw on it. All of it grows with a taller one.
const TALL: f32 = 112.0;
/// How far everything stays away from the sides.
const SIDE: f32 = 16.0;

/// The colours that a screen is drawn with.
#[derive(Clone, Copy)]
pub struct Ink {
    /// What comes out of it.
    pub accent: Color,
    /// What it was before, or what is beside it.
    pub before: Color,
    /// Lines to go by, and what is behind everything.
    pub line: Color,
    pub back: Color,
}

impl Ink {
    pub fn new(look: &Look, accent: Color) -> Ink {
        Ink { accent, before: look.faint, line: look.edge, back: look.page }
    }
}

/// What moves while something is heard.
pub struct Now {
    /// The notes that sound: how old each is, and when it was let go.
    ages: Vec<(f32, Option<f32>)>,
    bands: [f32; BANDS],
    /// For how many seconds something was heard.
    time: f32,
}

impl Now {
    pub fn of(editor: &SongEditor) -> Now {
        let seen = &editor.desk.seen;
        Now { ages: seen.ages.clone(), bands: editor.desk.bands, time: editor.time }
    }

    /// How old the note is that was struck last.
    fn age(&self) -> Option<f32> {
        self.ages.iter().map(|it| it.0).min_by(f32::total_cmp)
    }
}

type Point = [f32; 2];

/// Draws on something of a size.
pub struct Pen {
    pub shape: Shape,
    pub w: f32,
    pub h: f32,
    scale: f32,
}

impl Pen {
    pub fn new([w, h]: [f32; 2]) -> Pen {
        Pen { shape: Shape::new(), w, h, scale: 1.0 }
    }

    /// One for which it is so tall, whatever it is.
    fn tall([w, h]: [f32; 2], tall: f32) -> Pen {
        let scale = (h / tall).max(0.1);
        Pen { shape: Shape::new(), w: w / scale, h: tall, scale }
    }

    fn with(mut self, act: impl FnOnce(Shape) -> Shape) -> Pen {
        self.shape = act(self.shape);
        self
    }

    fn at(&self, [x, y]: Point) -> Point {
        [x * self.scale, y * self.scale]
    }

    fn all(&self, points: Vec<Point>) -> Vec<Point> {
        if self.scale == 1.0 { points } else { points.into_iter().map(|it| self.at(it)).collect() }
    }

    pub fn line(self, points: Vec<Point>, width: f32, color: Color) -> Pen {
        let (points, width) = (self.all(points), width * self.scale);
        self.with(|it| it.stroke(points, width, color))
    }

    pub fn straight(self, a: Point, b: Point, width: f32, color: Color) -> Pen {
        let (a, b, width) = (self.at(a), self.at(b), width * self.scale);
        self.with(|it| it.line(a, b, width, LineCap::Round, color))
    }

    pub fn rect(self, rect: [f32; 4], color: Color) -> Pen {
        let rect = rect.map(|it| it * self.scale);
        self.with(|it| it.rect(rect, color))
    }

    pub fn block(self, rect: [f32; 4], radius: f32, color: Color) -> Pen {
        let (rect, radius) = (rect.map(|it| it * self.scale), radius * self.scale);
        self.with(|it| it.rounded_rect(rect, radius, color))
    }

    pub fn dot(self, [x, y]: Point, radius: f32, color: Color) -> Pen {
        self.block([x - radius, y - radius, radius * 2.0, radius * 2.0], radius, color)
    }

    /// A dot that stands out from the line it is on.
    pub fn mark(self, at: Point, color: Color, back: Color) -> Pen {
        self.dot(at, 4.6, back).dot(at, 3.0, color)
    }

    /// What is under a line, brighter near it.
    pub fn under(self, points: &[Point], bottom: f32, color: Color, strong: f32) -> Pen {
        let (Some(first), Some(last)) = (points.first(), points.last()) else { return self };
        let mut area = points.to_vec();
        area.extend([[last[0], bottom], [first[0], bottom]]);
        let top = points.iter().fold(bottom, |top, it| top.min(it[1])) * self.scale;
        let bottom = (bottom * self.scale).max(top + 1.0);
        let area = self.all(area);
        let stops = [(0.0, color.alpha(strong)), (1.0, color.alpha(0.0))];
        self.with(|it| {
            it.fill_gradient(area, ShapeGradient::linear([0.0, top], [0.0, bottom], stops))
        })
    }

    /// The points of something that goes from one side to the other, with `margin` at both.
    fn across(&self, count: usize, margin: f32, y: impl Fn(f32) -> f32) -> Vec<Point> {
        let wide = self.w - margin * 2.0;
        let at = |at: usize| at as f32 / (count - 1) as f32;
        (0..count).map(at).map(|part| [margin + part * wide, y(part)]).collect()
    }
}

/// A colour between two others.
pub fn mixed(one: Color, other: Color, part: f32) -> Color {
    let mix = |a: f32, b: f32| a + (b - a) * part;
    Color {
        r: mix(one.r, other.r),
        g: mix(one.g, other.g),
        b: mix(one.b, other.b),
        a: mix(one.a, other.a),
    }
}

/// The points of a part of a circle, in turns from the top.
pub fn arc([x, y]: Point, radius: f32, [from, to]: [f32; 2]) -> Vec<Point> {
    let count = ((to - from).abs() * radius.max(4.0).sqrt() * 16.0).ceil().max(2.0) as usize;
    let at = |at: usize| {
        let turn = (from + (to - from) * at as f32 / count as f32) * TAU;
        [x + turn.sin() * radius, y - turn.cos() * radius]
    };
    (0..=count).map(at).collect()
}

/// Where a tone is from left to right, from 0 to 1, and which one is at a place.
fn place_of(tone: f32) -> f32 {
    (tone / 20.0).max(1.0).log10() / 3.0
}

pub fn tone_at(place: f32) -> f32 {
    20.0 * 10.0_f32.powf(place * 3.0)
}

/// Draws a part of an instrument, with what its dials are on. `first` are those of its first wave.
pub fn draw(
    part: Part,
    dials: &[f32],
    first: &[f32],
    now: &Now,
    ink: Ink,
    size: [f32; 2],
) -> Shape {
    let pen = Pen::tall(size, TALL);
    if dials.is_empty() {
        return pen.shape;
    }
    let pen = match part {
        Part::Section(SECOND_AT) => second_wave(pen, dials, first, now, ink),
        Part::Section(LOUDNESS_AT) => loudness_of(pen, dials, now, ink),
        Part::Section(FILTER_AT) => filter_of(pen, dials, now, ink),
        Part::Section(MOTION_AT) => motion_of(pen, dials, now, ink),
        Part::Section(_) => wave_of(pen, dials, now, ink),
        Part::Effect(Kind::Drive) => drive(pen, dials, ink),
        Part::Effect(Kind::Crush) => crush(pen, dials, ink),
        Part::Effect(Kind::Tape) => tape(pen, dials, now, ink),
        Part::Effect(Kind::Echo) => echo(pen, dials, ink),
        Part::Effect(Kind::Reverb) => reverb(pen, dials, ink),
    };
    pen.shape
}

/// The line in the middle, around which a wave goes.
fn middle(pen: Pen, ink: Ink) -> Pen {
    let (w, y) = (pen.w, pen.h / 2.0);
    pen.straight([SIDE, y], [w - SIDE, y], 0.6, ink.line)
}

/// How high a wave is at a place, which is in turns.
fn wave_at(dials: &[f32], turns: f32) -> f32 {
    let whole = turns.floor();
    let kind = dials[wave::KIND] as usize;
    waves::at(kind, turns - whole, 0.004, dials[wave::SHAPE], whole as i64)
}

/// How many turns of a wave are seen: more of one that is tuned higher.
fn turns_of(dials: &[f32]) -> f32 {
    (3.0 * (dials[wave::TUNE] / 24.0).exp2()).clamp(1.0, 9.0)
}

fn wave_of(pen: Pen, dials: &[f32], now: &Now, ink: Ink) -> Pen {
    let h = pen.h;
    let (turns, level, detune) = (turns_of(dials), dials[wave::LEVEL], dials[wave::DETUNE]);
    let run = now.time * 0.35;
    let line = |pen: &Pen, off: f32| {
        pen.across(420, SIDE, |part| {
            h / 2.0 - wave_at(dials, part * turns + off + run * (1.0 + off)) * h * 0.38 * level
        })
    };
    let mut pen = middle(pen, ink);
    if detune > 0.0 {
        for side in [-1.0, 1.0] {
            let points = line(&pen, side * detune * 0.16);
            pen = pen.line(points, 0.9, ink.accent.alpha(0.35));
        }
    }
    let points = line(&pen, 0.0);
    pen.line(points, 1.5, ink.accent)
}

fn second_wave(pen: Pen, dials: &[f32], first: &[f32], now: &Now, ink: Ink) -> Pen {
    // Behind it is what comes of both of them.
    let (h, level) = (pen.h, dials[wave::LEVEL]);
    let run = now.time * 0.35;
    let (one, other) = (turns_of(first), turns_of(dials));
    let both = pen.across(420, SIDE, |part| {
        let it = wave_at(dials, part * other + run);
        let turns = part * one + run;
        let it = match dials[wave::MIX] as usize {
            0 => (wave_at(first, turns) * first[wave::LEVEL] + it * level) * 0.6,
            1 => wave_at(first, turns + it * level * level * 1.5),
            _ => wave_at(first, turns) * (1.0 - level + it * level),
        };
        h / 2.0 - it * h * 0.38
    });
    wave_of(pen.line(both, 1.0, ink.before), dials, now, ink)
}

/// Where each part of a loudness ends, in seconds: the attack, the decay, how long the key is
/// held after that, and the release.
fn ends_of(dials: &[f32]) -> [f32; 4] {
    let [attack, decay, release] =
        [loudness::ATTACK, loudness::DECAY, loudness::RELEASE].map(|at| dials[at]);
    // The time it is held is its player's, so it gets a part of the rest.
    let stay = ((attack + decay + release) * 0.3).max(0.04);
    let mut at = 0.0;
    [attack, decay, stay, release].map(|long| {
        at += long;
        at
    })
}

fn loudness_of(pen: Pen, dials: &[f32], now: &Now, ink: Ink) -> Pen {
    let (w, h) = (pen.w, pen.h);
    let (top, bottom) = (10.0, h - 10.0);
    let ends = ends_of(dials);
    // Long parts take less room than they need, or short ones couldn't be seen.
    let mut places = [0.0; 5];
    for at in 0..4 {
        let from = if at == 0 { 0.0 } else { ends[at - 1] };
        places[at + 1] = places[at] + (ends[at] - from).powf(0.45);
    }
    let wide = (w - SIDE * 2.0) / places[4].max(0.000_1);
    let start = |part: usize| if part == 0 { 0.0 } else { ends[part - 1] };
    let x_of = |seconds: f32, part: usize| {
        let share = (seconds - start(part)) / (ends[part] - start(part)).max(0.000_01);
        SIDE + (places[part] + (places[part + 1] - places[part]) * share.clamp(0.0, 1.0)) * wide
    };
    let y_of = |level: f32| bottom - level * (bottom - top);
    let part_of = |part: usize| -> Vec<Point> {
        (0..=24)
            .map(|at| start(part) + (ends[part] - start(part)) * at as f32 / 24.0)
            .map(|at| [x_of(at, part), y_of(envelope::level(dials, at, Some(ends[2])))])
            .collect()
    };
    let parts = [0, 1, 2, 3].map(part_of);
    let whole = parts.concat();
    let mut pen = pen.straight([SIDE, bottom], [w - SIDE, bottom], 0.6, ink.line);
    pen = pen.under(&whole, bottom, ink.accent, 0.22).line(whole, 1.5, ink.accent);
    // Where one part goes over into the next.
    for points in &parts[..3] {
        pen = pen.mark(points[24], ink.accent, ink.back);
    }
    // Where each note is.
    for (age, until) in &now.ages {
        let (seconds, part) = match until {
            Some(until) if age > until => (ends[2] + age - until, 3),
            _ if *age < ends[0] => (*age, 0),
            _ if *age < ends[1] => (*age, 1),
            _ => ((ends[1] + (age - ends[1]) * 0.2).min(ends[2]), 2),
        };
        if seconds < ends[3] {
            // It is on the line, wherever the note was let go.
            let level = envelope::level(dials, seconds, Some(ends[2]));
            let (x, y) = (x_of(seconds, part), y_of(level));
            pen = pen.straight([x, y], [x, bottom], 1.0, ink.accent.alpha(0.6));
        }
    }
    pen
}

fn filter_of(pen: Pen, dials: &[f32], now: &Now, ink: Ink) -> Pen {
    let (w, h) = (pen.w, pen.h);
    let (kind, peak) = (dials[filter::KIND] as usize, dials[filter::PEAK]);
    let curve = |pen: &Pen, cutoff: f32| {
        pen.across(120, 0.0, |part| {
            let loud = tones::response(kind, cutoff, peak, tone_at(part));
            let decibels = 20.0 * loud.max(0.000_1).log10();
            (h * 0.40 - decibels * h * 0.0155).clamp(4.0, h + 4.0)
        })
    };
    // The tones that are heard, as bars behind it.
    let wide = w / BANDS as f32;
    let mut pen = (0..BANDS).fold(pen, |pen, at| {
        let tall = now.bands[at] * (h - 10.0);
        let rect = [at as f32 * wide + 0.8, h - tall, wide - 1.6, tall];
        if tall < 1.0 { pen } else { pen.block(rect, 1.0, ink.line.alpha(ink.line.a * 0.6)) }
    });
    if dials[filter::SWEEP].abs() > 0.004 && dials[filter::TIME] > 0.0 {
        // Where it comes from.
        let far = curve(&pen, patch::swept(dials, 0.0));
        pen = pen.line(far, 1.0, ink.before);
    }
    // While a note sounds, it is drawn where it is now.
    let cutoff = patch::swept(dials, now.age().unwrap_or(f32::INFINITY));
    let points = curve(&pen, cutoff);
    let x = place_of(cutoff) * w;
    let near = |it: &&Point| (it[0] - x).abs() < w / 200.0;
    let y = points.iter().find(near).map_or(h * 0.40, |it| it[1]);
    pen.under(&points, h, ink.accent, 0.22).line(points, 1.5, ink.accent).mark(
        [x.clamp(5.0, w - 5.0), y],
        ink.accent,
        ink.back,
    )
}

fn motion_of(pen: Pen, dials: &[f32], now: &Now, ink: Ink) -> Pen {
    let (w, h) = (pen.w, pen.h);
    let time = dials[motion::TIME];
    let seconds = (time * 1.6 + 0.7).min(9.0);
    // Small slides are seen as well as large ones.
    let slide = dials[motion::SLIDE];
    let far = (slide.abs() / 60.0).powf(0.45) * h * 0.40 * slide.signum();
    let part_of = |at: f32| if slide == 0.0 { 0.0 } else { patch::slid(dials, at) / slide };
    let height = |at: f32| h / 2.0 - far * part_of(at) - patch::wobbles(dials, at) * h * 0.20;
    let x_of = |at: f32| SIDE + (at / seconds).min(1.0) * (w - SIDE * 2.0);
    let mut pen = middle(pen, ink);
    if slide != 0.0 {
        // Where the slide ends.
        pen = pen.straight([x_of(time), 8.0], [x_of(time), h - 8.0], 0.8, ink.before.alpha(0.5));
    }
    let points = pen.across(600, SIDE, |part| height(part * seconds));
    pen = pen.line(points, 1.5, ink.accent);
    let age = now.age().filter(|age| *age < seconds).unwrap_or(0.0);
    pen.mark([x_of(age), height(age)], ink.accent, ink.back)
}

fn drive(pen: Pen, dials: &[f32], ink: Ink) -> Pen {
    let h = pen.h;
    let [kind, drive, level, mix] = [dials[0], dials[1], dials[3], dials[4]];
    let (kind, push) = (kind as usize, 1.0 + drive * 9.0);
    let tall = h * 0.30 * (1.0 + level / 36.0);
    let wave = |part: f32| (part * TAU * 3.0).sin() * 0.8;
    let before = pen.across(240, SIDE, |part| h / 2.0 - wave(part) * tall);
    let after = pen.across(480, SIDE, |part| {
        let it = wave(part);
        h / 2.0 - (it + (bent(kind, it * push) - it) * mix) * tall
    });
    middle(pen, ink).line(before, 1.0, ink.before).line(after, 1.5, ink.accent)
}

fn crush(pen: Pen, dials: &[f32], ink: Ink) -> Pen {
    let (w, h) = (pen.w, pen.h);
    let [bits, rate, shake, mix] = [dials[0], dials[1], dials[2], dials[3]];
    let steps = 2.0_f32.powf((bits - 1.0).min(5.0));
    let count = (8.0 + place_of(rate).min(1.0) * 80.0) as usize;
    let wide = (w - SIDE * 2.0) / count as f32;
    let wave = |part: f32| (part * TAU * 2.0).sin() * 0.72 + (part * TAU * 5.1).sin() * 0.24;
    let place = |at: usize| {
        let off = if at == 0 || at == count { 0.0 } else { scatter(at as i64, 7) * shake * 0.45 };
        SIDE + (at as f32 + off) * wide
    };
    let mut points = Vec::new();
    for at in 0..count {
        let smooth = wave((at as f32 + 0.5) / count as f32);
        let it = smooth + ((smooth * steps).round() / steps - smooth) * mix;
        let y = h / 2.0 - it * h * 0.38;
        points.extend([[place(at), y], [place(at + 1), y]]);
    }
    let smooth = pen.across(200, SIDE, |part| h / 2.0 - wave(part) * h * 0.38);
    middle(pen, ink).line(smooth, 1.0, ink.before).line(points, 1.5, ink.accent)
}

fn tape(pen: Pen, dials: &[f32], now: &Now, ink: Ink) -> Pen {
    // The same wave, as even as it was and as it comes from a tape that isn't.
    let h = pen.h;
    let [wobble, age, warm, mix] = [dials[0], dials[1], dials[2], dials[3]];
    let run = now.time * 0.4;
    let straight = |part: f32| (part * TAU * 5.0).sin();
    let before = pen.across(300, SIDE, |part| h / 2.0 - straight(part) * h * 0.30);
    let after = pen.across(600, SIDE, |part| {
        let sway =
            ((part * 1.6 + run) * TAU).sin() * 0.05 + ((part * 4.3 - run) * TAU).sin() * 0.015;
        let it = straight(part + sway * wobble) * (1.0 - warm * 0.25);
        let dust = scatter((part * 600.0) as i64, 3) * age * 0.10;
        let it = straight(part) + (it + dust - straight(part)) * mix;
        h / 2.0 - it * h * 0.30
    });
    middle(pen, ink).line(before, 1.0, ink.before).line(after, 1.5, ink.accent)
}

/// Bars around the middle: where each is, how tall it is, and how wide, in its colour.
fn bars(pen: Pen, all: impl IntoIterator<Item = ([f32; 3], Color)>) -> Pen {
    let h = pen.h;
    all.into_iter().fold(pen, |pen, ([x, tall, wide], color)| {
        let tall = (tall * (h - 20.0)).max(wide);
        pen.block([x - wide / 2.0, (h - tall) / 2.0, wide, tall], wide / 2.0, color)
    })
}

fn echo(pen: Pen, dials: &[f32], ink: Ink) -> Pen {
    // The first is what is played, and each after it comes back later and is quieter.
    let w = pen.w;
    let [way, time, back, mix] = [dials[0], dials[1], dials[2], dials[4]];
    let beat = TIMES.get(time as usize).map_or(0.5, |it| it.1);
    let step = 14.0 + beat.powf(0.7) * (w - SIDE * 2.0) * 0.13;
    let count = ((w - SIDE * 2.0 - 4.0) / step) as usize;
    let loud = |at: usize| (0.25 + mix * 0.75) * back.powf((at - 1) as f32);
    let pen = middle(pen, ink);
    let h = pen.h;
    let pen = bars(pen, [([SIDE + 3.0, 0.8, 4.0], ink.before)]);
    (1..=count).filter(|at| loud(*at) > 0.02).fold(pen, |pen, at| {
        let x = SIDE + 3.0 + at as f32 * step;
        let color = ink.accent.alpha(0.35 + loud(at) * 0.65);
        if way < 0.5 {
            return bars(pen, [([x, loud(at) * 0.8, 4.0], color)]);
        }
        // Left is above the line, and right under it.
        let tall = (loud(at) * (h / 2.0 - 14.0)).max(4.0);
        let y = if at % 2 == 1 { h / 2.0 - tall } else { h / 2.0 };
        pen.block([x - 2.0, y, 4.0, tall], 2.0, color)
    })
}

fn reverb(pen: Pen, dials: &[f32], ink: Ink) -> Pen {
    // What comes back from the walls, until nothing is left of it.
    let w = pen.w;
    let [size, time, soft, mix] = [dials[0], dials[1], dials[2], dials[3]];
    // A large room answers later.
    let gap = 10.0 + size * 34.0;
    let count = ((w - SIDE * 2.0 - gap) / 5.0) as usize;
    let pen = middle(pen, ink);
    let pen = bars(pen, [([SIDE + 3.0, 0.8, 4.0], ink.before)]);
    let long = 0.12 + (time / 12.0).clamp(0.0, 1.0).sqrt() * 0.75;
    let tail = (0..count).map(|at| {
        let part = at as f32 / count as f32;
        let uneven = 0.72 + scatter(at as i64, 5) * 0.28 * (1.0 - soft * 0.8);
        let loud = (-part * 3.2 / long).exp() * uneven * (0.35 + mix * 0.65) * 0.8;
        let color = ink.accent.alpha(0.30 + loud * 0.7);
        ([SIDE + gap + 6.0 + at as f32 * 5.0, loud, 2.4], color)
    });
    bars(pen, tail.filter(|it| it.0[1] > 0.004))
}
