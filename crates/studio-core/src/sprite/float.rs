//! A piece that was lifted from a cel, and can be moved, sized and turned until it is let down.
//!
//! What it looked like at first is kept. So however often it is turned, it is only worked out
//! once from that, and doesn't get worse each time.

use super::image::{Area, CLEAR, Image, Mask, Rgba};
use super::model::{Cel, Id};

/// Where a piece is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    /// Its middle, which it is turned around.
    pub middle: [f32; 2],
    /// How large it is before it is turned. Less than nothing is the other way around.
    pub size: [f32; 2],
    /// How far it is turned clockwise, in degrees.
    pub angle: f32,
}

/// What can be taken hold of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Grip {
    /// The piece itself, which is moved.
    Inside,
    /// A corner or the middle of a side: -1, 0 or 1 from left to right and from top to bottom.
    Side(i32, i32),
    /// What is just outside of a corner, which turns it.
    Turn,
}

/// Which keys are held.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Held {
    /// Shift.
    pub shift: bool,
    /// Alt, which is Option on a Mac.
    pub alt: bool,
    /// The system's command key.
    pub cmd: bool,
}

impl Place {
    /// The place that is an area.
    pub fn of(area: Area) -> Place {
        let [x, y, w, h] = [area.x, area.y, area.w, area.h].map(|it| it as f32);
        Place { middle: [x + w / 2.0, y + h / 2.0], size: [w, h], angle: 0.0 }
    }

    fn turned(self, [x, y]: [f32; 2], angle: f32) -> [f32; 2] {
        // Quarters come out exactly, which they don't by themselves.
        let (sin, cos) = match angle.rem_euclid(360.0) {
            0.0 => (0.0, 1.0),
            90.0 => (1.0, 0.0),
            180.0 => (0.0, -1.0),
            270.0 => (-1.0, 0.0),
            it => it.to_radians().sin_cos(),
        };
        [x * cos - y * sin, x * sin + y * cos]
    }

    /// Where a part of it is, which is -1 to 1 from its left to its right and from its top to its
    /// bottom.
    pub fn at(self, part: [f32; 2]) -> [f32; 2] {
        let from = [part[0] * self.size[0] / 2.0, part[1] * self.size[1] / 2.0];
        let [x, y] = self.turned(from, self.angle);
        [self.middle[0] + x, self.middle[1] + y]
    }

    /// Its four corners, one after another around it.
    pub fn corners(self) -> [[f32; 2]; 4] {
        [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]].map(|part| self.at(part))
    }

    /// Which part of it is at a place, as `at` takes it.
    fn part(self, at: [f32; 2]) -> [f32; 2] {
        let [x, y] = self.turned([at[0] - self.middle[0], at[1] - self.middle[1]], -self.angle);
        let part = |at: f32, size: f32| if size == 0.0 { 9.0 } else { at / (size / 2.0) };
        [part(x, self.size[0]), part(y, self.size[1])]
    }

    /// The pixels it can be on.
    pub fn area(self) -> Area {
        let corners = self.corners();
        let ends = |side: usize| {
            let all = corners.map(|it| it[side]);
            let least = all.into_iter().fold(f32::INFINITY, f32::min);
            let most = all.into_iter().fold(f32::NEG_INFINITY, f32::max);
            ((least + 0.01).floor() as i32, (most - 0.01).ceil() as i32)
        };
        let ((left, right), (top, bottom)) = (ends(0), ends(1));
        Area::new(left, top, right - left, bottom - top)
    }

    /// What is taken hold of at a place, if it is no further away than `reach`.
    pub fn grip(self, at: [f32; 2], reach: f32) -> Option<Grip> {
        let far = |to: [f32; 2]| (to[0] - at[0]).hypot(to[1] - at[1]);
        let sides = (-1..=1).flat_map(|y| (-1..=1).map(move |x| (x, y)));
        let sides = sides.filter(|it| *it != (0, 0));
        let near = sides.map(|(x, y)| (far(self.at([x as f32, y as f32])), Grip::Side(x, y)));
        let near = near.min_by(|one, other| one.0.total_cmp(&other.0));
        // A small piece can still be moved by its middle.
        let is_inside = self.part(at).iter().all(|it| it.abs() <= 1.0);
        let least = self.size[0].abs().min(self.size[1].abs());
        let near =
            near.filter(|(far, _)| *far <= if is_inside { reach.min(least / 4.0) } else { reach });
        if let Some((_, grip)) = near {
            return Some(grip);
        }
        if is_inside {
            return Some(Grip::Inside);
        }
        let corner = self.corners().into_iter().map(far).fold(f32::INFINITY, f32::min);
        (corner <= reach * 3.0).then_some(Grip::Turn)
    }

    /// Where it is once a grip was pulled from one place to another.
    pub fn pulled(self, grip: Grip, from: [f32; 2], to: [f32; 2], held: Held) -> Place {
        let mut by = [to[0] - from[0], to[1] - from[1]];
        match grip {
            Grip::Inside => {
                if held.shift {
                    by[usize::from(by[0].abs() >= by[1].abs())] = 0.0;
                }
                let by = by.map(f32::round);
                Place { middle: [self.middle[0] + by[0], self.middle[1] + by[1]], ..self }
            }
            Grip::Turn => {
                let angle = |at: [f32; 2]| {
                    (at[1] - self.middle[1]).atan2(at[0] - self.middle[0]).to_degrees()
                };
                let angle = (self.angle + angle(to) - angle(from)).rem_euclid(360.0);
                let angle = if held.shift { even_angle(angle) } else { angle };
                Place { angle, ..self }
            }
            Grip::Side(x, y) => self.sized([x, y], by, held),
        }
    }

    fn sized(self, side: [i32; 2], by: [f32; 2], held: Held) -> Place {
        let [x, y] = self.turned(by, -self.angle);
        let twice = if held.alt { 2.0 } else { 1.0 };
        let sized = |at: usize, by: f32| {
            let size = self.size[at] + by * side[at] as f32 * twice;
            // As the pixels are, and never nothing.
            let size = size.round();
            if size == 0.0 { self.size[at].signum() } else { size }
        };
        let mut size = [sized(0, x), sized(1, y)];
        if held.shift {
            let part = |at: usize| size[at] / self.size[at];
            let most = match side {
                [0, _] => part(1),
                [_, 0] => part(0),
                _ if part(0).abs() > part(1).abs() => part(0),
                _ => part(1),
            };
            size = self.size.map(|it| (it * most).round());
        }
        if held.alt {
            // With an odd number of pixels more on it, it can't stay where it was exactly.
            return Place { size, ..self }.on_pixels();
        }
        // What is on the other side stays where it is.
        let still = side.map(|it| -it as f32);
        let before = self.at(still);
        let moved = Place { size, ..self };
        let after = moved.at(still);
        let middle = std::array::from_fn(|at| self.middle[at] + before[at] - after[at]);
        Place { middle, ..moved }
    }

    /// It with its edges between pixels, if it isn't turned.
    pub fn on_pixels(self) -> Place {
        if self.angle % 90.0 != 0.0 {
            return self;
        }
        let is_on_side = self.angle % 180.0 != 0.0;
        let size = if is_on_side { [self.size[1], self.size[0]] } else { self.size };
        let middle = std::array::from_fn(|at| {
            let half = size[at].abs() / 2.0;
            (self.middle[at] - half + 0.001).round() + half
        });
        Place { middle, ..self }
    }
}

/// The nearest angle at which a line of pixels looks even.
fn even_angle(angle: f32) -> f32 {
    let nice = [0.0, 26.565_052, 45.0, 63.434_948, 90.0];
    let (quarter, rest) = ((angle / 90.0).floor() * 90.0, angle.rem_euclid(90.0));
    let near = |one: &f32, other: &f32| (one - rest).abs().total_cmp(&(other - rest).abs());
    (quarter + nice.into_iter().min_by(near).unwrap_or(0.0)).rem_euclid(360.0)
}

/// A piece that was lifted.
#[derive(Clone, Debug, PartialEq)]
pub struct Float {
    /// The layer it is on, and the frame.
    pub layer: Id,
    /// The frame it is in.
    pub frame: usize,
    /// The cel without it.
    pub under: Cel,
    /// What it looked like when it was lifted.
    pub image: Image,
    /// Which pixels of that are in it.
    pub mask: Mask,
    /// Where it is now.
    pub place: Place,
    /// Whether slanted edges are kept smooth when it is turned.
    pub is_smooth: bool,
}

impl Float {
    /// Whether it is exactly as it was lifted, wherever it is.
    fn is_plain(&self) -> bool {
        let [w, h] = [self.image.width() as f32, self.image.height() as f32];
        self.place.size == [w, h] && self.place.angle == 0.0
    }

    /// What it looks like now, which pixels are in it, and where that begins.
    pub fn drawn(&self) -> (Area, Image, Mask) {
        let area = self.place.area();
        if self.is_plain() {
            return (area, self.image.clone(), self.mask.moved([area.x, area.y]));
        }
        // Eight times as large with smooth edges, and then taken from there: that is how the
        // edges stay whole when it is turned. The idea is Xenowhirl's, who called it RotSprite.
        let is_smooth = self.is_smooth
            && self.place.angle % 90.0 != 0.0
            && self.image.width().max(self.image.height()) <= 256;
        let large = is_smooth.then(|| self.image.doubled().doubled().doubled());
        let times = if is_smooth { 8.0 } else { 1.0 };
        let from = large.as_ref().unwrap_or(&self.image);
        let part = |[x, y]: [i32; 2]| {
            let middle = [(x + area.x) as f32 + 0.5, (y + area.y) as f32 + 0.5];
            let part = self.place.part(middle);
            let is_in = part.iter().all(|it| (-1.0..1.0).contains(it));
            let at = |part: f32, size: i32, times: f32| {
                (((part + 1.0) / 2.0 * size as f32 * times) as i32).min(size * times as i32 - 1)
            };
            is_in.then(|| {
                let (w, h) = (self.image.width(), self.image.height());
                let fine = [at(part[0], w, times), at(part[1], h, times)];
                (fine, [at(part[0], w, 1.0), at(part[1], h, 1.0)])
            })
        };
        let image =
            Image::from_fn(area.w, area.h, |at| part(at).map_or(CLEAR, |(fine, _)| from.get(fine)));
        let mask = Mask::from_fn(area, |[x, y]| {
            let at = [x - area.x, y - area.y];
            part(at).is_some_and(|(_, at)| self.mask.has(at)) || image.get(at)[3] > 0
        });
        (area, image, mask)
    }

    /// The cel with it on it, where it is now, and which pixels are in it.
    pub fn laid(&self, whole: Area) -> (Cel, Mask) {
        let (area, image, mask) = self.drawn();
        let mut cel = self.under.over(whole.with(area));
        let [x, y] = cel.at;
        cel.image.change(area.moved([-x, -y]), |[cel_x, cel_y], was: Rgba| {
            let pixel = image.get([cel_x + x - area.x, cel_y + y - area.y]);
            super::blend::Blend::Normal.over(was, pixel, 255)
        });
        (cel, mask)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NONE: Held = Held { shift: false, alt: false, cmd: false };
    const SHIFT: Held = Held { shift: true, ..NONE };
    const ALT: Held = Held { alt: true, ..NONE };

    fn float(rows: &[&str]) -> Float {
        let (w, h) = (rows[0].len() as i32, rows.len() as i32);
        let is_in = |[x, y]: [i32; 2]| rows[y as usize].as_bytes()[x as usize] == b'#';
        let image = Image::from_fn(w, h, |at| if is_in(at) { [1, 2, 3, 255] } else { CLEAR });
        Float {
            layer: 1,
            frame: 0,
            under: Cel { at: [0, 0], image: Image::new(8, 8), opacity: 255 },
            image,
            mask: Mask::from_fn(Area::new(0, 0, w, h), is_in),
            place: Place::of(Area::new(2, 2, w, h)),
            is_smooth: true,
        }
    }

    fn drawn(float: &Float) -> String {
        let (area, image, _) = float.drawn();
        let image = &image;
        let row = |y| (0..area.w).map(move |x| if image.get([x, y])[3] > 0 { '#' } else { '.' });
        (0..area.h).map(|y| row(y).collect::<String>()).collect::<Vec<_>>().join("\n")
    }

    #[test]
    fn it_is_turned_and_flipped_without_losing_a_pixel() {
        let mut it = float(&["###", "#.."]);
        it.place.angle = 90.0;
        it.place = it.place.on_pixels();
        assert_eq!(drawn(&it), "##\n.#\n.#");
        it.place.angle = 180.0;
        assert_eq!(drawn(&Float { place: it.place.on_pixels(), ..it.clone() }), "..#\n###");
        (it.place.angle, it.place.size) = (0.0, [-3.0, 2.0]);
        assert_eq!(drawn(&Float { place: it.place.on_pixels(), ..it.clone() }), "###\n..#");
        it.place.size = [6.0, 4.0];
        it.place = it.place.on_pixels();
        assert_eq!(drawn(&it), "######\n######\n##....\n##....");
    }

    #[test]
    fn a_block_stays_whole_when_it_is_turned() {
        let mut it = float(&["#####"; 5]);
        it.place.angle = 45.0;
        let (_, image, mask) = it.drawn();
        let count = image.area().pixels().filter(|at| image.get(*at)[3] > 0).count();
        assert!((21..=29).contains(&count), "{count}\n{}", drawn(&it));
        assert_eq!(mask.count(), count);
    }

    #[test]
    fn it_is_pulled_by_its_sides() {
        let place = Place::of(Area::new(2, 2, 4, 4));
        let pull = |grip, by: [f32; 2], held| place.pulled(grip, [0.0; 2], by, held);
        let area = |place: Place| place.area();
        assert_eq!(area(pull(Grip::Inside, [1.4, -2.0], NONE)), Area::new(3, 0, 4, 4));
        assert_eq!(area(pull(Grip::Inside, [3.0, -2.0], SHIFT)), Area::new(5, 2, 4, 4));
        assert_eq!(area(pull(Grip::Side(1, 1), [2.0, 1.0], NONE)), Area::new(2, 2, 6, 5));
        assert_eq!(area(pull(Grip::Side(-1, 0), [-1.0, 9.0], NONE)), Area::new(1, 2, 5, 4));
        assert_eq!(area(pull(Grip::Side(1, 1), [4.0, 1.0], SHIFT)), Area::new(2, 2, 8, 8));
        assert_eq!(area(pull(Grip::Side(1, 0), [1.0, 0.0], ALT)), Area::new(1, 2, 6, 4));
        let other = pull(Grip::Side(1, 0), [-6.0, 0.0], NONE);
        assert_eq!((area(other), other.size), (Area::new(0, 2, 2, 4), [-2.0, 4.0]));
        assert_eq!(pull(Grip::Side(1, 0), [-4.0, 0.0], NONE).size, [1.0, 4.0]);
        let turned = place.pulled(Grip::Turn, [9.0, 4.0], [8.0, 7.5], SHIFT);
        assert_eq!(turned.angle, 45.0);
    }

    #[test]
    fn it_is_taken_hold_of_where_it_is() {
        let place = Place::of(Area::new(0, 0, 20, 20));
        let grip = |x, y| place.grip([x, y], 2.0);
        assert_eq!(grip(10.0, 10.0), Some(Grip::Inside));
        assert_eq!(grip(0.5, 0.5), Some(Grip::Side(-1, -1)));
        assert_eq!(grip(21.0, 10.0), Some(Grip::Side(1, 0)));
        assert_eq!(grip(23.0, 23.0), Some(Grip::Turn));
        assert_eq!(grip(30.0, 10.0), None);
        let small = Place::of(Area::new(0, 0, 1, 1));
        assert_eq!(small.grip([0.5, 0.5], 2.0), Some(Grip::Inside));
        assert_eq!(small.grip([1.5, 1.5], 2.0), Some(Grip::Side(1, 1)));
    }

    #[test]
    fn it_is_laid_over_what_is_under_it() {
        let mut it = float(&["#."]);
        it.under.image.set([3, 2], [9, 9, 9, 255]);
        let (cel, mask) = it.laid(Area::new(0, 0, 8, 8));
        assert_eq!(cel.get([2, 2]), [1, 2, 3, 255]);
        assert_eq!(cel.get([3, 2]), [9, 9, 9, 255], "what is clear hides nothing");
        assert_eq!(mask.area(), Area::new(2, 2, 1, 1));
        it.place.middle[0] -= 4.0;
        assert_eq!(it.laid(Area::new(0, 0, 8, 8)).0.get([-2, 2]), [1, 2, 3, 255]);
    }
}
