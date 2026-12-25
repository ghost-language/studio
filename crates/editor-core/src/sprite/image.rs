//! Pixels, and which of them are chosen.
//!
//! A picture keeps each of its rows by itself, and a copy of it shares them until one is drawn on.
//! So a document can keep every state it was ever in, and pays only for the rows that changed.

use std::rc::Rc;

/// Red, green, blue and alpha of a pixel.
pub type Rgba = [u8; 4];

/// A pixel that nothing was drawn on.
pub const CLEAR: Rgba = [0; 4];

/// Some pixels in a rectangle: where it begins, and how many there are across and down.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Area {
    /// The first column.
    pub x: i32,
    /// The first row.
    pub y: i32,
    /// How many columns.
    pub w: i32,
    /// How many rows.
    pub h: i32,
}

impl Area {
    /// One that begins at a place.
    pub fn new(x: i32, y: i32, w: i32, h: i32) -> Area {
        Area { x, y, w: w.max(0), h: h.max(0) }
    }

    /// The one that has both of these pixels in its corners.
    pub fn between(one: [i32; 2], other: [i32; 2]) -> Area {
        let from = [one[0].min(other[0]), one[1].min(other[1])];
        let to = [one[0].max(other[0]), one[1].max(other[1])];
        Area::new(from[0], from[1], to[0] - from[0] + 1, to[1] - from[1] + 1)
    }

    /// Whether there is no pixel in it.
    pub fn is_empty(self) -> bool {
        self.w <= 0 || self.h <= 0
    }

    /// The column after the last.
    pub fn right(self) -> i32 {
        self.x + self.w
    }

    /// The row after the last.
    pub fn bottom(self) -> i32 {
        self.y + self.h
    }

    /// Whether a pixel is in it.
    pub fn has(self, [x, y]: [i32; 2]) -> bool {
        x >= self.x && y >= self.y && x < self.right() && y < self.bottom()
    }

    /// What is in both.
    pub fn and(self, other: Area) -> Area {
        let (x, y) = (self.x.max(other.x), self.y.max(other.y));
        Area::new(x, y, self.right().min(other.right()) - x, self.bottom().min(other.bottom()) - y)
    }

    /// The smallest one with both in it.
    pub fn with(self, other: Area) -> Area {
        if self.is_empty() {
            return other;
        }
        if other.is_empty() {
            return self;
        }
        let (x, y) = (self.x.min(other.x), self.y.min(other.y));
        Area::new(x, y, self.right().max(other.right()) - x, self.bottom().max(other.bottom()) - y)
    }

    /// It with so many more pixels on every side.
    pub fn grown(self, by: i32) -> Area {
        Area::new(self.x - by, self.y - by, self.w + 2 * by, self.h + 2 * by)
    }

    /// It somewhere else.
    pub fn moved(self, [x, y]: [i32; 2]) -> Area {
        Area { x: self.x + x, y: self.y + y, ..self }
    }

    /// Every pixel in it, row by row.
    pub fn pixels(self) -> impl Iterator<Item = [i32; 2]> {
        (self.y..self.bottom()).flat_map(move |y| (self.x..self.right()).map(move |x| [x, y]))
    }
}

/// A picture. What is outside of it is clear.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Image {
    width: i32,
    rows: Vec<Rc<[Rgba]>>,
}

impl Image {
    /// One with nothing on it.
    pub fn new(width: i32, height: i32) -> Image {
        let row: Rc<[Rgba]> = vec![CLEAR; width.max(0) as usize].into();
        Image { width: width.max(0), rows: vec![row; height.max(0) as usize] }
    }

    /// One where each pixel is what a function says.
    pub fn from_fn(width: i32, height: i32, pixel: impl Fn([i32; 2]) -> Rgba) -> Image {
        let row = |y| (0..width.max(0)).map(|x| pixel([x, y])).collect();
        Image { width: width.max(0), rows: (0..height.max(0)).map(row).collect() }
    }

    /// One from the bytes of its pixels, row by row.
    pub fn from_bytes(width: u32, height: u32, bytes: &[u8]) -> Image {
        let (pixels, _) = bytes.as_chunks::<4>();
        Image::from_fn(width as i32, height as i32, |[x, y]| {
            pixels.get(y as usize * width as usize + x as usize).copied().unwrap_or(CLEAR)
        })
    }

    /// The bytes of its pixels, row by row.
    pub fn bytes(&self) -> Vec<u8> {
        self.rows.iter().flat_map(|row| row.as_flattened()).copied().collect()
    }

    /// How many pixels there are across.
    pub fn width(&self) -> i32 {
        self.width
    }

    /// How many there are down.
    pub fn height(&self) -> i32 {
        self.rows.len() as i32
    }

    /// All of it.
    pub fn area(&self) -> Area {
        Area::new(0, 0, self.width, self.height())
    }

    /// A pixel, which is clear outside of the picture.
    pub fn get(&self, [x, y]: [i32; 2]) -> Rgba {
        let row = usize::try_from(y).ok().and_then(|y| self.rows.get(y));
        let pixel = |row: &Rc<[Rgba]>| row.get(usize::try_from(x).ok()?).copied();
        row.and_then(pixel).unwrap_or(CLEAR)
    }

    /// Changes a pixel, if there is one at this place.
    pub fn set(&mut self, [x, y]: [i32; 2], pixel: Rgba) {
        if self.area().has([x, y]) && self.rows[y as usize][x as usize] != pixel {
            Rc::make_mut(&mut self.rows[y as usize])[x as usize] = pixel;
        }
    }

    /// Changes every pixel of an area to what a function makes of it.
    pub fn change(&mut self, area: Area, pixel: impl Fn([i32; 2], Rgba) -> Rgba) {
        for at in area.and(self.area()).pixels() {
            self.set(at, pixel(at, self.get(at)));
        }
    }

    /// A part of it, which can reach over its edges.
    pub fn part(&self, area: Area) -> Image {
        if area == self.area() {
            return self.clone();
        }
        if area.x == 0 && area.w == self.width {
            // The rows are as long as they were, so they can be shared.
            let mut part = Image::new(area.w, area.h);
            for y in area.and(self.area()).y..area.and(self.area()).bottom() {
                part.rows[(y - area.y) as usize] = Rc::clone(&self.rows[y as usize]);
            }
            return part;
        }
        Image::from_fn(area.w, area.h, |[x, y]| self.get([x + area.x, y + area.y]))
    }

    /// The smallest area with everything that can be seen in it.
    pub fn bounds(&self) -> Area {
        let mut bounds = Area::default();
        for (y, row) in self.rows.iter().enumerate() {
            let seen = |pixel: &Rgba| pixel[3] > 0;
            if let Some(first) = row.iter().position(seen) {
                let last = row.iter().rposition(seen).unwrap_or(first);
                let part = Area::between([first as i32, y as i32], [last as i32, y as i32]);
                bounds = bounds.with(part);
            }
        }
        bounds
    }

    /// Whether nothing of it can be seen.
    pub fn is_clear(&self) -> bool {
        self.rows.iter().all(|row| row.iter().all(|pixel| pixel[3] == 0))
    }

    /// It with left and right the other way around.
    pub fn flipped_across(&self) -> Image {
        Image::from_fn(self.width, self.height(), |[x, y]| self.get([self.width - 1 - x, y]))
    }

    /// It upside down.
    pub fn flipped_down(&self) -> Image {
        Image { width: self.width, rows: self.rows.iter().rev().cloned().collect() }
    }

    /// It turned by a quarter, clockwise.
    pub fn turned(&self) -> Image {
        let height = self.height();
        Image::from_fn(height, self.width, |[x, y]| self.get([y, height - 1 - x]))
    }

    /// It in another size, with every pixel taken from the nearest.
    pub fn scaled(&self, width: i32, height: i32) -> Image {
        let near = |at: i32, size: i32, whole: i32| {
            (((at as f64 + 0.5) * f64::from(whole) / f64::from(size)) as i32).min(whole - 1)
        };
        Image::from_fn(width, height, |[x, y]| {
            self.get([near(x, width, self.width), near(y, height, self.height())])
        })
    }

    /// It twice as large, with its slanted edges made smooth and no colour that wasn't there. It
    /// is the well known rule that is called Scale2x.
    pub fn doubled(&self) -> Image {
        Image::from_fn(self.width * 2, self.height() * 2, |[x, y]| {
            let [at_x, at_y] = [x / 2, y / 2];
            // Around it is nothing, so that a corner of the picture isn't taken for a slanted edge.
            let near = |x: i32, y: i32| self.get([at_x + x, at_y + y]);
            let [up, down, left, right] = [near(0, -1), near(0, 1), near(-1, 0), near(1, 0)];
            if up == down || left == right {
                return near(0, 0);
            }
            let across = if x % 2 == 0 { left } else { right };
            let along = if y % 2 == 0 { up } else { down };
            if across == along { across } else { near(0, 0) }
        })
    }
}

/// Which pixels are chosen. None is outside of its area.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mask {
    area: Area,
    /// Each pixel of the area, row by row.
    is_in: Rc<[bool]>,
}

/// What a new choice does with the one before.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Join {
    /// Takes its place.
    #[default]
    Replace,
    /// Is chosen too.
    Add,
    /// Isn't chosen any more.
    Take,
    /// Only what is in both stays.
    Both,
}

impl Mask {
    /// The pixels of an area for which a function says so.
    pub fn from_fn(area: Area, is_in: impl Fn([i32; 2]) -> bool) -> Mask {
        Mask { area, is_in: area.pixels().map(is_in).collect() }.trimmed()
    }

    /// All of an area.
    pub fn all(area: Area) -> Mask {
        Mask::from_fn(area, |_| true)
    }

    /// The smallest area that has all of it.
    pub fn area(&self) -> Area {
        self.area
    }

    /// Whether nothing is chosen.
    pub fn is_empty(&self) -> bool {
        self.area.is_empty()
    }

    /// Whether a pixel is.
    pub fn has(&self, at: [i32; 2]) -> bool {
        self.area.has(at)
            && self.is_in[((at[1] - self.area.y) * self.area.w + at[0] - self.area.x) as usize]
    }

    /// How many are.
    pub fn count(&self) -> usize {
        self.is_in.iter().filter(|it| **it).count()
    }

    fn trimmed(self) -> Mask {
        let mut area = Area::default();
        for (at, _) in self.area.pixels().zip(self.is_in.iter()).filter(|(_, is_in)| **is_in) {
            area = area.with(Area::new(at[0], at[1], 1, 1));
        }
        if area == self.area {
            return self;
        }
        Mask { area, is_in: area.pixels().map(|at| self.has(at)).collect() }
    }

    /// It together with a new one.
    pub fn joined(&self, other: &Mask, how: Join) -> Mask {
        match how {
            Join::Replace => other.clone(),
            Join::Add => {
                Mask::from_fn(self.area.with(other.area), |at| self.has(at) || other.has(at))
            }
            Join::Take => Mask::from_fn(self.area, |at| self.has(at) && !other.has(at)),
            Join::Both => {
                Mask::from_fn(self.area.and(other.area), |at| self.has(at) && other.has(at))
            }
        }
    }

    /// What isn't chosen of an area.
    pub fn inverted(&self, whole: Area) -> Mask {
        Mask::from_fn(whole, |at| !self.has(at))
    }

    /// It somewhere else.
    pub fn moved(&self, by: [i32; 2]) -> Mask {
        Mask { area: self.area.moved(by), is_in: Rc::clone(&self.is_in) }
    }

    /// It with so many more pixels around it, or fewer.
    pub fn grown(&self, by: i32) -> Mask {
        let near = |at: [i32; 2], is_in: &dyn Fn([i32; 2]) -> bool| {
            Area::new(at[0], at[1], 1, 1).grown(1).pixels().any(is_in)
        };
        let mut mask = self.clone();
        for _ in 0..by.abs() {
            let before = mask.clone();
            mask = if by > 0 {
                Mask::from_fn(before.area.grown(1), |at| near(at, &|it| before.has(it)))
            } else {
                Mask::from_fn(before.area, |at| !near(at, &|it| !before.has(it)))
            };
        }
        mask
    }

    /// Only its outermost pixels, so many deep.
    pub fn border(&self, deep: i32) -> Mask {
        self.joined(&self.grown(-deep), Join::Take)
    }

    /// Its edges, each as long as it goes straight on: where it begins and where it ends. A pixel
    /// is one long, and its top left corner is at its place.
    pub fn edges(&self) -> Vec<[[i32; 2]; 2]> {
        let mut edges = Vec::new();
        let area = self.area;
        let mut run =
            |is_edge: &dyn Fn(i32) -> bool, from: i32, to: i32, at: &dyn Fn(i32) -> [i32; 2]| {
                let mut begun = None;
                for it in from..=to {
                    match (begun, it < to && is_edge(it)) {
                        (None, true) => begun = Some(it),
                        (Some(first), false) => {
                            edges.push([at(first), at(it)]);
                            begun = None;
                        }
                        _ => {}
                    }
                }
            };
        // Those on one side and on the other are kept apart, or two that only touch at a corner
        // would be one.
        for y in area.y..=area.bottom() {
            for side in [true, false] {
                let is_edge = |x| self.has([x, y]) == side && self.has([x, y - 1]) != side;
                run(&is_edge, area.x, area.right(), &|x| [x, y]);
            }
        }
        for x in area.x..=area.right() {
            for side in [true, false] {
                let is_edge = |y| self.has([x, y]) == side && self.has([x - 1, y]) != side;
                run(&is_edge, area.y, area.bottom(), &|y| [x, y]);
            }
        }
        edges
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const INK: Rgba = [1, 2, 3, 255];

    fn drawn(rows: &[&str]) -> Image {
        Image::from_fn(rows[0].len() as i32, rows.len() as i32, |[x, y]| {
            if rows[y as usize].as_bytes()[x as usize] == b'#' { INK } else { CLEAR }
        })
    }

    fn mask(rows: &[&str]) -> Mask {
        let image = drawn(rows);
        Mask::from_fn(image.area(), |at| image.get(at)[3] > 0)
    }

    #[test]
    fn a_copy_shares_the_rows_that_are_the_same() {
        let mut image = Image::new(4, 3);
        let copy = image.clone();
        image.set([1, 2], INK);
        image.set([9, 9], INK);
        assert_eq!((copy.get([1, 2]), image.get([1, 2])), (CLEAR, INK));
        assert!(Rc::ptr_eq(&copy.rows[0], &image.rows[0]));
        assert!(!Rc::ptr_eq(&copy.rows[2], &image.rows[2]));
        assert_eq!(image.bounds(), Area::new(1, 2, 1, 1));
        assert_eq!(Image::from_bytes(4, 3, &image.bytes()), image);
    }

    #[test]
    fn a_picture_is_flipped_and_turned() {
        let image = drawn(&["##.", "#.."]);
        assert_eq!(image.flipped_across(), drawn(&[".##", "..#"]));
        assert_eq!(image.flipped_down(), drawn(&["#..", "##."]));
        assert_eq!(image.turned(), drawn(&["##", ".#", ".."]));
        assert_eq!((0..4).fold(image.clone(), |it, _| it.turned()), image);
        assert_eq!(image.scaled(6, 4).scaled(3, 2), image);
        assert_eq!(image.part(Area::new(-1, 0, 3, 1)), drawn(&[".##"]));
        assert_eq!(image.part(Area::new(0, 1, 3, 2)), drawn(&["#..", "..."]));
    }

    #[test]
    fn doubling_makes_a_slanted_edge_smooth() {
        let image = drawn(&["#..", ".#.", "..#"]);
        assert_eq!(
            image.doubled(),
            drawn(&["##....", "###...", ".###..", "..###.", "...###", "....##"])
        );
    }

    #[test]
    fn choices_are_joined() {
        let (one, other) = (mask(&["##..", "##.."]), mask(&[".##.", "...."]));
        assert_eq!(one.joined(&other, Join::Add), mask(&["###.", "##.."]));
        assert_eq!(one.joined(&other, Join::Take), mask(&["#...", "##.."]));
        assert_eq!(one.joined(&other, Join::Both), mask(&[".#..", "...."]));
        assert_eq!(other.inverted(Area::new(0, 0, 4, 1)), mask(&["#..#"]));
        assert!(one.joined(&one, Join::Take).is_empty());
        let dot = mask(&["...", ".#.", "..."]);
        assert_eq!(dot.grown(1), mask(&["###", "###", "###"]));
        assert_eq!(dot.grown(1).grown(-1), dot);
        assert_eq!(dot.grown(1).border(1), mask(&["###", "#.#", "###"]));
    }

    #[test]
    fn the_edges_go_all_the_way_around() {
        let mut edges = mask(&["##"]).edges();
        edges.sort();
        assert_eq!(edges, [[[0, 0], [0, 1]], [[0, 0], [2, 0]], [[0, 1], [2, 1]], [[2, 0], [2, 1]]]);
        // Two that touch at a corner have four edges each.
        assert_eq!(mask(&["#.", ".#"]).edges().len(), 8);
    }
}
