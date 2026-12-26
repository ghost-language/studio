//! What pushes particles around when the air is not still: swirls that slowly turn into others.

use std::sync::OnceLock;

/// How many swirls there are across before they come again, and how many steps each has.
const SWIRLS: usize = 16;
const STEPS: usize = 8;
const SIDE: usize = SWIRLS * STEPS;
/// How many swirls they move on in a second.
const PACE: f32 = 0.3;
/// After how many seconds everything is as it was.
pub const PERIOD: f32 = SWIRLS as f32 / PACE;

/// How the air moves at some time.
#[derive(Clone, Copy)]
pub struct Flow {
    field: &'static [[f32; 2]],
    strength: f32,
    /// Swirls for each pixel.
    scale: f32,
    gone: f32,
}

/// Which way it goes at each step. It goes around in circles and never comes together, so it
/// neither gathers particles nor drives them apart.
fn field() -> &'static [[f32; 2]] {
    static FIELD: OnceLock<Vec<[f32; 2]>> = OnceLock::new();
    FIELD.get_or_init(|| {
        // Hills and valleys, along whose sides everything goes. Each crossing of a coarse net
        // has a slope of its own.
        let slope = |x: usize, y: usize| {
            let number = ((y % SWIRLS) * SWIRLS + x % SWIRLS) as u32 + 1;
            let mixed = (number.wrapping_mul(0x9e37_79b9) ^ 0x5bd1_e995).wrapping_mul(0x85eb_ca6b);
            let angle = (mixed >> 12) as f32 / (1 << 20) as f32 * std::f32::consts::TAU;
            [angle.cos(), angle.sin()]
        };
        let height = |x: usize, y: usize| {
            let (x, y) = (x % SIDE, y % SIDE);
            let [part_x, part_y] = [x, y].map(|it| (it % STEPS) as f32 / STEPS as f32);
            let near = |right: usize, down: usize| {
                let [across, along] = slope(x / STEPS + right, y / STEPS + down);
                across * (part_x - right as f32) + along * (part_y - down as f32)
            };
            let smooth = |it: f32| it * it * it * (it * (it * 6.0 - 15.0) + 10.0);
            let mix = |from: f32, to: f32, share: f32| from + (to - from) * share;
            let (share_x, share_y) = (smooth(part_x), smooth(part_y));
            let above = mix(near(0, 0), near(1, 0), share_x);
            mix(above, mix(near(0, 1), near(1, 1), share_x), share_y)
        };
        let way = |at: usize| {
            let (x, y) = (at % SIDE, at / SIDE);
            let (before, after) = (SIDE - 1, 1);
            let down = height(x, y + after) - height(x, y + before);
            [down, -(height(x + after, y) - height(x + before, y))]
        };
        let ways: Vec<[f32; 2]> = (0..SIDE * SIDE).map(way).collect();
        let sum: f32 = ways.iter().map(|[x, y]| x * x + y * y).sum();
        // Two of them are added up, which makes them stronger by the root of 2.
        let usual = (sum / ways.len() as f32 * 2.0).sqrt();
        ways.into_iter().map(|way| way.map(|it| it / usual)).collect()
    })
}

impl Flow {
    /// How it moves after some seconds, with a usual speed in pixels per second and swirls of a
    /// size in pixels. `None` if it doesn't.
    pub fn new(strength: f32, size: f32, seconds: f32) -> Option<Flow> {
        let gone = seconds * PACE;
        let flow = || Flow { field: field(), strength, scale: 1.0 / size.max(1.0), gone };
        (strength != 0.0).then(flow)
    }

    fn look(&self, x: f32, y: f32) -> [f32; 2] {
        let [x, y] = [x, y].map(|it| it * STEPS as f32);
        let (left, top) = (x.floor(), y.floor());
        let (share_x, share_y) = (x - left, y - top);
        let wrap = |it: f32| it as i64 as usize & (SIDE - 1);
        let (left, top) = (wrap(left), wrap(top));
        let (right, bottom) = ((left + 1) & (SIDE - 1), (top + 1) & (SIDE - 1));
        let row = |y: usize| [self.field[y * SIDE + left], self.field[y * SIDE + right]];
        let (above, below) = (row(top), row(bottom));
        [0, 1].map(|side| {
            let above = above[0][side] + (above[1][side] - above[0][side]) * share_x;
            let below = below[0][side] + (below[1][side] - below[0][side]) * share_x;
            above + (below - above) * share_y
        })
    }

    /// How fast it goes at a place, in pixels per second.
    pub fn at(&self, [x, y]: [f32; 2]) -> [f32; 2] {
        let (x, y) = (x * self.scale, y * self.scale);
        // Two that slide over each other are never the same for long.
        let one = self.look(x, y + self.gone);
        let other = self.look(x + self.gone + 5.5, y + 9.5);
        [0, 1].map(|side| (one[side] + other[side]) * self.strength)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_is_as_strong_as_was_asked_for_and_goes_around() {
        assert!(Flow::new(0.0, 50.0, 0.0).is_none());
        let flow = Flow::new(30.0, 50.0, 2.0).unwrap();
        let places = || (0..6400).map(|at| [(at % 80) as f32 * 10.0, (at / 80) as f32 * 10.0]);
        let mut sum = 0.0;
        for [x, y] in places() {
            let [right, down] = flow.at([x, y]);
            sum += right * right + down * down;
            // It is smooth, and what goes in at a place comes out as well.
            let [next, _] = flow.at([x + 1.0, y]);
            let [_, below] = flow.at([x, y + 1.0]);
            assert!((next - right).abs() < 12.0);
            assert!((next - right + below - down).abs() < 6.0, "{x} {y}");
        }
        let usual = (sum / 6400.0f32).sqrt();
        assert!((25.0..35.0).contains(&usual), "{usual}");
        // It is another one later, and the same again after a while.
        let at = |seconds| Flow::new(30.0, 50.0, seconds).unwrap().at([120.0, -75.0]);
        let ([x, y], [again_x, again_y]) = (at(1.0), at(1.0 + PERIOD));
        assert!((x - again_x).abs() < 0.1 && (y - again_y).abs() < 0.1);
        assert!((x - at(2.5)[0]).abs() + (y - at(2.5)[1]).abs() > 1.0);
    }
}
