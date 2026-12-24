//! Which pixels a line, a shape or a brush covers.

use std::collections::{BTreeMap, HashSet};
use std::rc::Rc;

use super::image::{Area, Image, Mask, Rgba};

/// The pixels of a line, both ends too, in order.
pub fn line(from: [i32; 2], to: [i32; 2]) -> Vec<[i32; 2]> {
    let (across, down) = ((to[0] - from[0]).abs(), (to[1] - from[1]).abs());
    let step = [(to[0] - from[0]).signum(), (to[1] - from[1]).signum()];
    let (mut at, mut left, mut pixels) = (from, across - down, vec![from]);
    while at != to {
        let twice = 2 * left;
        if twice >= -down {
            left -= down;
            at[0] += step[0];
        }
        if twice <= across {
            left += across;
            at[1] += step[1];
        }
        pixels.push(at);
    }
    pixels
}

/// The outline of the ellipse that fills an area, as Alois Zingl draws it.
pub fn ellipse(area: Area) -> Vec<[i32; 2]> {
    if area.is_empty() {
        return Vec::new();
    }
    let (mut left, mut right) = (area.x, area.right() - 1);
    let (across, tall) = (i64::from(area.w - 1), i64::from(area.h - 1));
    let odd = tall & 1;
    let (mut dx, mut dy) = (4 * (1 - across) * tall * tall, 4 * (odd + 1) * across * across);
    let mut error = dx + dy + odd * across * across;
    let mut lower = area.y + ((tall + 1) / 2) as i32;
    let mut upper = lower - odd as i32;
    let (by_y, by_x) = (8 * across * across, 8 * tall * tall);
    let mut pixels = Vec::new();
    while left <= right {
        pixels.extend([[right, lower], [left, lower], [left, upper], [right, upper]]);
        let twice = 2 * error;
        if twice <= dy {
            lower += 1;
            upper -= 1;
            dy += by_y;
            error += dy;
        }
        if twice >= dx || 2 * error > dy {
            left += 1;
            right -= 1;
            dx += by_x;
            error += dx;
        }
    }
    // What is only one or two wide ends before it is as tall as it has to be.
    while lower < area.bottom() || upper >= area.y {
        for y in [lower, upper].into_iter().filter(|y| (area.y..area.bottom()).contains(y)) {
            pixels.extend([[left - 1, y], [right + 1, y]]);
        }
        lower += 1;
        upper -= 1;
    }
    let mut seen = HashSet::new();
    pixels.retain(|at| area.has(*at) && seen.insert(*at));
    pixels
}

/// The outline of something, and all that is in it. An outline has no gaps.
pub fn filled(outline: &[[i32; 2]]) -> Vec<[i32; 2]> {
    let mut rows: BTreeMap<i32, (i32, i32)> = BTreeMap::new();
    for [x, y] in outline {
        let row = rows.entry(*y).or_insert((*x, *x));
        *row = (row.0.min(*x), row.1.max(*x));
    }
    rows.into_iter().flat_map(|(y, (from, to))| (from..=to).map(move |x| [x, y])).collect()
}

/// A rectangle with corners that are so round, with all that is in it.
pub fn rectangle(area: Area, round: i32) -> Vec<[i32; 2]> {
    let round = round.min(area.w / 2).min(area.h / 2);
    if round <= 0 {
        return area.pixels().collect();
    }
    let corner: HashSet<[i32; 2]> =
        filled(&ellipse(Area::new(0, 0, 2 * round, 2 * round))).into_iter().collect();
    let near = |at: i32, size: i32| match at {
        _ if at < round => at,
        _ if at >= size - round => at - size + 2 * round,
        _ => round,
    };
    let is_in =
        |[x, y]: &[i32; 2]| corner.contains(&[near(x - area.x, area.w), near(y - area.y, area.h)]);
    area.pixels().filter(is_in).collect()
}

/// Only those that have something beside them that isn't one of them.
pub fn outline(pixels: &[[i32; 2]]) -> Vec<[i32; 2]> {
    let all: HashSet<[i32; 2]> = pixels.iter().copied().collect();
    let is_edge = |[x, y]: &[i32; 2]| {
        [[x - 1, *y], [x + 1, *y], [*x, y - 1], [*x, y + 1]].iter().any(|it| !all.contains(it))
    };
    pixels.iter().copied().filter(is_edge).collect()
}

/// All that is inside of a line that goes from corner to corner and back to the first, and the
/// line itself.
pub fn polygon(corners: &[[i32; 2]]) -> Vec<[i32; 2]> {
    let Some(first) = corners.first() else { return Vec::new() };
    let around = || corners.iter().zip(corners.iter().skip(1).chain([first]));
    let mut pixels: HashSet<[i32; 2]> = around().flat_map(|(from, to)| line(*from, *to)).collect();
    let ends = pixels
        .iter()
        .fold((first[1], first[1]), |(least, most), at| (least.min(at[1]), most.max(at[1])));
    for y in ends.0..=ends.1 {
        let row = f64::from(y);
        let mut cuts: Vec<f64> = around()
            .filter(|(from, to)| (from[1] <= y) != (to[1] <= y))
            .map(|(from, to)| {
                let part = (row - f64::from(from[1])) / f64::from(to[1] - from[1]);
                f64::from(from[0]) + part * f64::from(to[0] - from[0])
            })
            .collect();
        cuts.sort_by(f64::total_cmp);
        for pair in cuts.as_chunks::<2>().0 {
            pixels.extend((pair[0].ceil() as i32..=pair[1].floor() as i32).map(|x| [x, y]));
        }
    }
    let mut pixels: Vec<_> = pixels.into_iter().collect();
    pixels.sort_unstable_by_key(|at| [at[1], at[0]]);
    pixels
}

/// The pixels of a curve that begins at the first place and ends at the last, and is pulled to
/// the two between them.
pub fn curve([from, one, other, to]: [[i32; 2]; 4]) -> Vec<[i32; 2]> {
    let far = |a: [i32; 2], b: [i32; 2]| (a[0] - b[0]).abs() + (a[1] - b[1]).abs();
    let steps = (far(from, one) + far(one, other) + far(other, to)).clamp(1, 4096);
    let at = |step: i32| {
        let t = f64::from(step) / f64::from(steps);
        let u = 1.0 - t;
        let part = |side: usize| {
            let [a, b, c, d] = [from, one, other, to].map(|it| f64::from(it[side]));
            u * u * u * a + 3.0 * u * u * t * b + 3.0 * u * t * t * c + t * t * t * d
        };
        [part(0).round() as i32, part(1).round() as i32]
    };
    let mut pixels: Vec<[i32; 2]> = Vec::new();
    for to in (0..=steps).map(at) {
        let from = *pixels.last().unwrap_or(&to);
        pixels.pop();
        for it in line(from, to) {
            // A pixel that only fills a corner makes a curve look thicker there.
            while pixels.len() > 1
                && is_corner(pixels[pixels.len() - 2], pixels[pixels.len() - 1], it)
            {
                pixels.pop();
            }
            pixels.push(it);
        }
    }
    pixels
}

/// Whether the middle one of three pixels only fills the corner between the others.
pub fn is_corner(before: [i32; 2], it: [i32; 2], after: [i32; 2]) -> bool {
    let beside = |a: [i32; 2], b: [i32; 2]| (a[0] - b[0]).abs() + (a[1] - b[1]).abs() == 1;
    beside(before, it) && beside(it, after) && before[0] != after[0] && before[1] != after[1]
}

/// Where a line ends that only goes in directions which look even: straight, slanted, and those
/// that go two pixels for every one.
pub fn even(from: [i32; 2], to: [i32; 2]) -> [i32; 2] {
    let (x, y) = (to[0] - from[0], to[1] - from[1]);
    let (across, down) = (x.abs(), y.abs());
    let long = across.max(down);
    let half = (long + 2) / 2;
    let [across, down] = match (across, down) {
        _ if down * 4 < across => [long, 0],
        _ if across * 4 < down => [0, long],
        _ if down * 4 < across * 3 => [2 * half - 1, half - 1],
        _ if across * 4 < down * 3 => [half - 1, 2 * half - 1],
        _ => [long, long],
    };
    [from[0] + across.max(0) * x.signum(), from[1] + down.max(0) * y.signum()]
}

/// The shape of what a brush leaves.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Tip {
    /// A disc.
    #[default]
    Round,
    /// A square, which can be turned.
    Square,
    /// A short line, which can be turned.
    Line,
    /// A picture, which was a part of a sprite.
    Picture(Rc<Image>),
}

/// What is drawn with.
#[derive(Clone, Debug, PartialEq)]
pub struct Brush {
    /// Its shape.
    pub tip: Tip,
    /// How many pixels it is across.
    pub size: i32,
    /// How far it is turned, in degrees.
    pub angle: i32,
}

/// How large a brush can be.
pub const MOST_SIZE: i32 = 128;

impl Default for Brush {
    fn default() -> Brush {
        Brush { tip: Tip::Round, size: 1, angle: 0 }
    }
}

impl Brush {
    /// The pixels it covers, seen from the one it is held at. A picture has those that are seen.
    pub fn pixels(&self) -> Vec<[i32; 2]> {
        let size = self.size.clamp(1, MOST_SIZE);
        let from = -(size / 2);
        let area = Area::new(from, from, size, size);
        match &self.tip {
            Tip::Picture(image) => {
                let from = [image.width() / 2, image.height() / 2];
                let seen = image.area().pixels().filter(|at| image.get(*at)[3] > 0);
                seen.map(|[x, y]| [x - from[0], y - from[1]]).collect()
            }
            Tip::Round => filled(&ellipse(area)),
            Tip::Square if self.angle % 90 == 0 => area.pixels().collect(),
            Tip::Square => {
                let (sin, cos) = f64::from(self.angle).to_radians().sin_cos();
                let half = f64::from(size) / 2.0;
                let middle = f64::from(from) + half;
                let is_in = |[x, y]: &[i32; 2]| {
                    let (x, y) = (f64::from(*x) + 0.5 - middle, f64::from(*y) + 0.5 - middle);
                    let (along, across) = (x * cos + y * sin, y * cos - x * sin);
                    along.abs() <= half && across.abs() <= half
                };
                area.grown(size / 2 + 1).pixels().filter(is_in).collect()
            }
            Tip::Line => {
                let (sin, cos) = f64::from(self.angle).to_radians().sin_cos();
                let half = f64::from(size - 1) / 2.0;
                let end = |by: f64| [(cos * by).round() as i32, (-sin * by).round() as i32];
                let first = end(-half.ceil());
                line(first, end(half.floor()))
            }
        }
    }

    /// The colour of one of its pixels, if it has colours of its own.
    pub fn color(&self, [x, y]: [i32; 2]) -> Option<Rgba> {
        match &self.tip {
            Tip::Picture(image) => Some(image.get([x + image.width() / 2, y + image.height() / 2])),
            _ => None,
        }
    }
}

/// How far two colours are apart: the most that any part of them is. Two that can't be seen are
/// the same.
pub fn apart(one: Rgba, other: Rgba) -> u8 {
    if one[3] == 0 && other[3] == 0 {
        return 0;
    }
    (0..4).map(|at| one[at].abs_diff(other[at])).max().unwrap_or(0)
}

/// Where paint goes that is poured on a pixel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Flood {
    /// How far a colour can be from the one that it is poured on.
    pub tolerance: u8,
    /// Whether it only goes to what touches, or everywhere there is this colour.
    pub is_joined: bool,
    /// Whether it goes through corners too.
    pub is_slanted: bool,
}

impl Default for Flood {
    fn default() -> Flood {
        Flood { tolerance: 0, is_joined: true, is_slanted: false }
    }
}

impl Flood {
    /// The pixels it gets to, in an area.
    pub fn from(self, at: [i32; 2], area: Area, color: impl Fn([i32; 2]) -> Rgba) -> Mask {
        if !area.has(at) {
            return Mask::all(Area::default());
        }
        let first = color(at);
        let is_like = |at: [i32; 2]| apart(color(at), first) <= self.tolerance;
        if !self.is_joined {
            return Mask::from_fn(area, is_like);
        }
        let place = |[x, y]: [i32; 2]| ((y - area.y) * area.w + x - area.x) as usize;
        let mut is_in = vec![false; (area.w * area.h) as usize];
        is_in[place(at)] = true;
        let mut left = vec![at];
        while let Some([x, y]) = left.pop() {
            for near in Area::new(x, y, 1, 1).grown(1).pixels() {
                let is_beside = near[0] == x || near[1] == y;
                if (is_beside || self.is_slanted)
                    && area.has(near)
                    && !is_in[place(near)]
                    && is_like(near)
                {
                    is_in[place(near)] = true;
                    left.push(near);
                }
            }
        }
        Mask::from_fn(area, |at| is_in[place(at)])
    }
}

/// The thresholds of an ordered pattern as Bryce Bayer made them, which is `size` on a side: 2, 4
/// or 8. They are from 0 to 1 and never one of the two.
pub fn pattern(size: i32, [x, y]: [i32; 2]) -> f64 {
    let (mut x, mut y, mut level, mut left) = (x.rem_euclid(size), y.rem_euclid(size), 0, size);
    while left > 1 {
        level = level * 4 + [[0, 2], [3, 1]][(y % 2) as usize][(x % 2) as usize];
        (x, y, left) = (x / 2, y / 2, left / 2);
    }
    (f64::from(level) + 0.5) / f64::from(size * size)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The pixels as rows of `#`, for somebody to read.
    fn drawn(pixels: &[[i32; 2]]) -> String {
        let area = pixels.iter().fold(Area::default(), |all, at| all.with(Area::between(*at, *at)));
        let dot = |at: [i32; 2]| if pixels.contains(&at) { '#' } else { '.' };
        let row = |y| (area.x..area.right()).map(|x| dot([x, y])).collect::<String>();
        (area.y..area.bottom()).map(row).collect::<Vec<_>>().join("\n")
    }

    #[test]
    fn a_line_goes_from_one_end_to_the_other() {
        assert_eq!(line([0, 0], [4, 2]), [[0, 0], [1, 1], [2, 1], [3, 2], [4, 2]]);
        assert_eq!(line([1, 1], [1, 1]), [[1, 1]]);
        let mut back = line([4, 2], [-3, 7]);
        assert_eq!((back[0], back.pop(), back.len()), ([4, 2], Some([-3, 7]), 7));
    }

    #[test]
    fn an_ellipse_fills_its_area() {
        let circle = |size| drawn(&ellipse(Area::new(3, 3, size, size)));
        assert_eq!(circle(1), "#");
        assert_eq!(circle(2), "##\n##");
        assert_eq!(circle(3), ".#.\n#.#\n.#.");
        assert_eq!(circle(5), ".###.\n#...#\n#...#\n#...#\n.###.");
        for (w, h) in (1..14).flat_map(|w| (1..14).map(move |h| (w, h))) {
            let area = Area::new(-2, 5, w, h);
            let pixels = ellipse(area);
            let all = pixels.iter().fold(Area::default(), |a, at| a.with(Area::between(*at, *at)));
            assert_eq!(all, area, "{w} by {h}");
        }
    }

    #[test]
    fn a_rectangle_can_have_round_corners() {
        assert_eq!(drawn(&rectangle(Area::new(0, 0, 3, 2), 0)), "###\n###");
        let round = rectangle(Area::new(0, 0, 8, 6), 2);
        assert_eq!(drawn(&round), ".######.\n########\n########\n########\n########\n.######.");
        assert_eq!(
            drawn(&outline(&round)),
            ".######.\n#......#\n#......#\n#......#\n#......#\n.######."
        );
        assert_eq!(
            drawn(&outline(&rectangle(Area::new(0, 0, 9, 9), 9))).lines().next(),
            Some("..#####..")
        );
    }

    #[test]
    fn a_polygon_is_filled() {
        assert_eq!(drawn(&polygon(&[[0, 0], [4, 0], [0, 4]])), "#####\n####.\n###..\n##...\n#....");
        // One that crosses itself has a hole where it is inside twice.
        let star = polygon(&[[0, 0], [8, 0], [8, 8], [2, 8], [2, 2], [6, 2], [6, 6], [0, 6]]);
        assert!(!star.contains(&[4, 4]) && star.contains(&[1, 3]) && star.contains(&[7, 4]));
        assert_eq!(polygon(&[[3, 3]]), [[3, 3]]);
        assert!(polygon(&[]).is_empty());
    }

    #[test]
    fn a_curve_is_as_thin_as_a_line() {
        let pixels = curve([[0, 0], [0, 8], [12, 8], [12, 0]]);
        assert_eq!((pixels.first(), pixels.last()), (Some(&[0, 0]), Some(&[12, 0])));
        assert!(pixels.windows(3).all(|it| !is_corner(it[0], it[1], it[2])));
        let is_next =
            |it: &[[i32; 2]]| (it[0][0] - it[1][0]).abs().max((it[0][1] - it[1][1]).abs()) == 1;
        assert!(pixels.windows(2).all(is_next));
        assert_eq!(curve([[0, 0], [1, 0], [2, 0], [3, 0]]), line([0, 0], [3, 0]));
    }

    #[test]
    fn a_line_is_made_even() {
        assert_eq!(even([0, 0], [10, 1]), [10, 0]);
        assert_eq!(even([0, 0], [10, -9]), [10, -10]);
        assert_eq!(even([0, 0], [-1, 12]), [0, 12]);
        assert_eq!(even([0, 0], [8, 4]), [9, 4], "each step is two pixels long");
        assert_eq!(even([0, 0], [2, 1]), [3, 1]);
        assert_eq!(even([2, 2], [2, 2]), [2, 2]);
    }

    #[test]
    fn a_brush_has_its_shape() {
        let brush = |tip, size, angle| Brush { tip, size, angle }.pixels();
        assert_eq!(brush(Tip::Round, 1, 0), [[0, 0]]);
        assert_eq!(drawn(&brush(Tip::Round, 4, 0)), ".##.\n####\n####\n.##.");
        assert_eq!(brush(Tip::Square, 3, 0).len(), 9);
        assert!(brush(Tip::Square, 5, 45).contains(&[0, -3]));
        assert_eq!(drawn(&brush(Tip::Line, 3, 0)), "###");
        assert_eq!(drawn(&brush(Tip::Line, 3, 90)), "#\n#\n#");
        assert_eq!(drawn(&brush(Tip::Line, 3, 45)), "..#\n.#.\n#..");
        let picture = Image::from_fn(2, 1, |[x, _]| [x as u8, 0, 0, 255]);
        let brush = Brush { tip: Tip::Picture(Rc::new(picture)), size: 1, angle: 0 };
        assert_eq!(brush.pixels(), [[-1, 0], [0, 0]]);
        assert_eq!(brush.color([0, 0]), Some([1, 0, 0, 255]));
    }

    #[test]
    fn paint_stays_inside_of_its_edges() {
        let rows = ["..#..", ".#...", "#...."];
        let image = Image::from_fn(5, 3, |[x, y]| {
            if rows[y as usize].as_bytes()[x as usize] == b'#' { [9, 9, 9, 255] } else { [0; 4] }
        });
        let count = |flood: Flood| flood.from([0, 0], image.area(), |at| image.get(at)).count();
        assert_eq!(count(Flood::default()), 3);
        assert_eq!(count(Flood { is_slanted: true, ..Flood::default() }), 12, "it gets through");
        assert_eq!(count(Flood { is_joined: false, ..Flood::default() }), 12);
        assert_eq!(count(Flood { tolerance: 255, ..Flood::default() }), 15);
        assert!(Flood::default().from([9, 9], image.area(), |_| [0; 4]).is_empty());
        let line = |is_slanted| {
            Flood { is_slanted, ..Flood::default() }.from([0, 2], image.area(), |at| image.get(at))
        };
        assert_eq!((line(false).count(), line(true).count()), (1, 3));
    }

    #[test]
    fn a_pattern_has_every_level_once() {
        for size in [2, 4, 8] {
            let mut levels: Vec<f64> =
                Area::new(0, 0, size, size).pixels().map(|at| pattern(size, at)).collect();
            levels.sort_by(f64::total_cmp);
            levels.dedup();
            assert_eq!(levels.len() as i32, size * size);
            assert!(levels[0] > 0.0 && levels[levels.len() - 1] < 1.0);
        }
        assert_eq!(pattern(4, [-1, -1]), pattern(4, [3, 3]));
    }
}
