//! What is drawn over a canvas, on every ground.

use rune::{Color, El, LineCap, Shape, el};
use studio_core::sprite::{Area, Mask};

use crate::theme::Look;

/// How long the parts are of the line around what is chosen.
const ANT: f32 = 4.0;
/// A line around more edges than this is drawn without parts.
const MOST_EDGES: usize = 3000;

/// Where something on a sprite or a map is on the canvas.
#[derive(Clone, Copy)]
pub struct Seen {
    pub left: f32,
    pub top: f32,
    /// How large a pixel is on the canvas, or a tile of a map: across and down.
    pub zoom: [f32; 2],
    pub room: [f32; 2],
}

impl Seen {
    pub fn at(self, [x, y]: [f32; 2]) -> [f32; 2] {
        [self.left + x * self.zoom[0], self.top + y * self.zoom[1]]
    }

    pub fn pixel(self, at: [i32; 2]) -> [f32; 2] {
        self.at(at.map(|it| it as f32))
    }

    /// The part of it that is in sight.
    pub fn part(self, whole: Area) -> Area {
        let corner = [self.left, self.top];
        let from = [0, 1].map(|side| (-corner[side] / self.zoom[side]).floor() as i32);
        let far = |side: usize| (self.room[side] - corner[side]) / self.zoom[side];
        let to = [0, 1].map(|side| far(side).ceil() as i32);
        Area::new(from[0], from[1], to[0] - from[0], to[1] - from[1]).and(whole)
    }
}

/// Something that is only seen.
pub fn over(shape: Shape) -> El {
    el().absolute(0.0, 0.0).w_full().h_full().shape(shape).a11y_hidden()
}

/// Lines between pixels or tiles, which are plainer where there is room for them.
pub fn grid(seen: Seen, whole: Area, has_room: bool) -> Shape {
    let part = seen.part(whole);
    let color = Color::srgb(0x808088).alpha(if has_room { 0.38 } else { 0.24 });
    let mut shape = Shape::new();
    let mut thin = |from: [i32; 2], to: [i32; 2]| {
        let line = [seen.pixel(from), seen.pixel(to)];
        shape = std::mem::take(&mut shape).segment(line[0], line[1], 0.5, LineCap::Butt, color);
    };
    if part.is_empty() {
        return shape;
    }
    (part.x..=part.right()).for_each(|x| thin([x, part.y], [x, part.bottom()]));
    (part.y..=part.bottom()).for_each(|y| thin([part.x, y], [part.right(), y]));
    shape
}

/// The line around what is chosen, which moves so that it is seen on every ground.
pub fn ants(mut shape: Shape, mask: &Mask, seen: Seen, step: u8) -> Shape {
    let edges = mask.edges();
    let is_simple = edges.len() > MOST_EDGES;
    for [from, to] in edges {
        let (from, to) = (seen.pixel(from), seen.pixel(to));
        shape = shape.segment(from, to, 1.0, LineCap::Butt, Color::BLACK);
        if is_simple {
            continue;
        }
        let side = usize::from(from[0] == to[0]);
        let (start, end) = (from[side].min(to[side]), from[side].max(to[side]));
        let round = 2.0 * ANT;
        let far = start + from[1 - side] - f32::from(step);
        let mut at = start - far.rem_euclid(round);
        while at < end {
            let (one, other) = (at.max(start), (at + ANT).min(end));
            if one < other {
                let (mut a, mut b) = (from, from);
                (a[side], b[side]) = (one, other);
                shape = shape.segment(a, b, 1.0, LineCap::Butt, Color::WHITE);
            }
            at += round;
        }
    }
    shape
}

/// Something that is in the way. What only holds from above has a line at its upper side.
pub fn blocker(shape: Shape, corners: Vec<[f32; 2]>, is_platform: bool, look: &Look) -> Shape {
    let red = look.red.ink;
    if !is_platform {
        return shape.fill(corners, red.alpha(0.42));
    }
    let top = corners.iter().map(|it| it[1]).fold(f32::INFINITY, f32::min);
    let bottom = corners.iter().map(|it| it[1]).fold(f32::NEG_INFINITY, f32::max);
    let middle = (top + bottom) / 2.0;
    let next = corners.iter().cycle().skip(1);
    let sides: Vec<_> = corners.iter().copied().zip(next.copied()).collect();
    let shape = shape.fill(corners, red.alpha(0.16));
    // Its upper sides are those that begin and end above the middle, or are slanted.
    sides.into_iter().fold(shape, |shape, (from, to)| {
        let is_wall = (from[0] - to[0]).abs() < 0.01;
        if is_wall || (from[1] + to[1]) / 2.0 > middle {
            return shape;
        }
        shape.segment(from, to, 2.0, LineCap::Butt, red)
    })
}

/// A line that is seen on every ground.
pub fn seen_line(shape: Shape, points: Vec<[f32; 2]>, is_closed: bool) -> Shape {
    let shadow = Color::BLACK.alpha(0.55);
    shape.stroke_with(points.clone(), is_closed, 2.5, LineCap::Butt, shadow).stroke_with(
        points,
        is_closed,
        1.0,
        LineCap::Butt,
        Color::WHITE,
    )
}
