//! How the room for pages is shared: which are beside each other, and which under each other.

use std::fmt::Write;

/// The least part of the room that one of two has.
const LEAST: f32 = 0.1;

/// The room for pages. It is that of one page, or it is split between two, each of which can be
/// split again. A page is known by its number, and what is on it is known elsewhere.
#[derive(Clone, Debug, PartialEq)]
pub enum Pages {
    /// One page has all of it.
    One(u32),
    /// Two share it.
    Two {
        /// Whether the second is under the first, and not on its right.
        is_down: bool,
        /// How much of it the first has, from 0 to 1.
        share: f32,
        /// What is on the left and on the right, or over and under.
        parts: Box<[Pages; 2]>,
    },
}

/// A side of a page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Edge {
    /// The left one.
    Left,
    /// The right one.
    Right,
    /// The upper one.
    Top,
    /// The lower one.
    Bottom,
}

/// Where two parts meet.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Gap {
    /// Whether the parts are over each other.
    pub is_down: bool,
    /// How much the first has of what both share.
    pub share: f32,
    /// What both share: from the left, from the top, how wide and how tall, all of it as parts of
    /// the whole room.
    pub place: [f32; 4],
}

impl Default for Pages {
    fn default() -> Pages {
        Pages::One(0)
    }
}

impl Pages {
    /// Every page, with its place: from the left, from the top, how wide and how tall. The whole
    /// room is 1 wide and 1 tall. Those on the left and those over others come first.
    pub fn places(&self) -> Vec<(u32, [f32; 4])> {
        let mut all = Vec::new();
        self.walk([0.0, 0.0, 1.0, 1.0], &mut |it, place| {
            if let Pages::One(page) = it {
                all.push((*page, place));
            }
        });
        all
    }

    /// The numbers of the pages, in the same order.
    pub fn all(&self) -> Vec<u32> {
        self.places().into_iter().map(|it| it.0).collect()
    }

    /// Every place where two parts meet. [`share`](Pages::share) knows them by their order.
    pub fn gaps(&self) -> Vec<Gap> {
        let mut all = Vec::new();
        self.walk([0.0, 0.0, 1.0, 1.0], &mut |it, place| {
            if let Pages::Two { is_down, share, .. } = it {
                all.push(Gap { is_down: *is_down, share: *share, place });
            }
        });
        all
    }

    fn walk(&self, place: [f32; 4], each: &mut impl FnMut(&Pages, [f32; 4])) {
        each(self, place);
        if let Pages::Two { is_down, share, parts } = self {
            let [x, y, wide, tall] = place;
            let [first, second] = if *is_down {
                [[x, y, wide, tall * share], [x, y + tall * share, wide, tall * (1.0 - share)]]
            } else {
                [[x, y, wide * share, tall], [x + wide * share, y, wide * (1.0 - share), tall]]
            };
            parts[0].walk(first, each);
            parts[1].walk(second, each);
        }
    }

    /// Has the first of two that meet have so much of what they share.
    pub fn share(&mut self, gap: usize, share: f32) {
        self.find_gap(&mut gap.clone(), share);
    }

    fn find_gap(&mut self, left: &mut usize, new: f32) -> bool {
        let Pages::Two { share, parts, .. } = self else { return false };
        if *left == 0 {
            *share = new.clamp(LEAST, 1.0 - LEAST);
            return true;
        }
        *left -= 1;
        parts.iter_mut().any(|it| it.find_gap(left, new))
    }

    /// Puts a new page at a side of another, which gives it half of its room.
    pub fn split(&mut self, page: u32, edge: Edge, new: u32) {
        match self {
            Pages::One(it) if *it == page => {
                let mut parts = [Pages::One(page), Pages::One(new)];
                if matches!(edge, Edge::Left | Edge::Top) {
                    parts.reverse();
                }
                let is_down = matches!(edge, Edge::Top | Edge::Bottom);
                *self = Pages::Two { is_down, share: 0.5, parts: Box::new(parts) };
            }
            Pages::One(_) => {}
            Pages::Two { parts, .. } => {
                parts.iter_mut().for_each(|it| it.split(page, edge, new));
            }
        }
    }

    /// Takes a page out. What it shared its room with has all of it then. The last one stays.
    pub fn remove(&mut self, page: u32) {
        let Pages::Two { parts, .. } = self else { return };
        let is_it = |it: &Pages| *it == Pages::One(page);
        match parts.iter().position(is_it) {
            Some(at) => *self = std::mem::take(&mut parts[1 - at]),
            None => parts.iter_mut().for_each(|it| it.remove(page)),
        }
    }

    /// It in a line: a number for a page, and for two that share how they do, how much the first
    /// has, and both. `across 0.5 0 down 0.3 1 2` has one page on the left, and two on the right.
    pub fn text(&self) -> String {
        let mut text = String::new();
        self.write(&mut text);
        text
    }

    fn write(&self, text: &mut String) {
        if !text.is_empty() {
            text.push(' ');
        }
        // Writing to a string can't fail.
        match self {
            Pages::One(page) => _ = write!(text, "{page}"),
            Pages::Two { is_down, share, parts } => {
                let way = if *is_down { "down" } else { "across" };
                _ = write!(text, "{way} {}", (share * 1000.0).round() / 1000.0);
                parts.iter().for_each(|it| it.write(text));
            }
        }
    }

    /// Reads what [`text`](Pages::text) writes. Nothing if it isn't that, or has a page twice.
    pub fn parse(text: &str) -> Option<Pages> {
        let mut words = text.split_whitespace();
        let read = Pages::read(&mut words, 0)?;
        let mut all = read.all();
        all.sort_unstable();
        let is_whole = words.next().is_none() && all.windows(2).all(|it| it[0] != it[1]);
        is_whole.then_some(read)
    }

    fn read<'a>(words: &mut impl Iterator<Item = &'a str>, deep: usize) -> Option<Pages> {
        // Nobody has as many, and a file with more is no file of ours.
        const DEEPEST: usize = 16;
        let word = words.next().filter(|_| deep < DEEPEST)?;
        let is_down = match word {
            "down" => true,
            "across" => false,
            page => return page.parse().ok().map(Pages::One),
        };
        let share: f32 = words.next()?.parse().ok()?;
        let share = share.is_finite().then(|| share.clamp(LEAST, 1.0 - LEAST))?;
        let first = Pages::read(words, deep + 1)?;
        let second = Pages::read(words, deep + 1)?;
        Some(Pages::Two { is_down, share, parts: Box::new([first, second]) })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One on the left, and two over each other on the right.
    fn three() -> Pages {
        let mut pages = Pages::default();
        pages.split(0, Edge::Right, 1);
        pages.split(1, Edge::Bottom, 2);
        pages
    }

    #[test]
    fn a_page_is_split_to_every_side() {
        assert_eq!(three().text(), "across 0.5 0 down 0.5 1 2");
        assert_eq!(
            three().places(),
            [(0, [0.0, 0.0, 0.5, 1.0]), (1, [0.5, 0.0, 0.5, 0.5]), (2, [0.5, 0.5, 0.5, 0.5]),]
        );
        let mut pages = Pages::default();
        pages.split(0, Edge::Left, 1);
        pages.split(0, Edge::Top, 2);
        assert_eq!(pages.text(), "across 0.5 1 down 0.5 2 0");
        // One that isn't there can't be split.
        pages.split(7, Edge::Top, 8);
        assert_eq!(pages.all(), [1, 2, 0]);
    }

    #[test]
    fn what_a_page_had_goes_to_what_it_shared_with() {
        let mut pages = three();
        pages.share(0, 0.7);
        pages.remove(1);
        assert_eq!(pages.text(), "across 0.7 0 2");
        pages.remove(0);
        assert_eq!(pages, Pages::One(2));
        pages.remove(2);
        assert_eq!(pages, Pages::One(2));
        let mut pages = three();
        pages.remove(0);
        assert_eq!(pages.text(), "down 0.5 1 2");
    }

    #[test]
    fn a_gap_is_moved_and_never_too_far() {
        let mut pages = three();
        let gaps = pages.gaps();
        assert_eq!(gaps.len(), 2);
        assert_eq!(gaps[1], Gap { is_down: true, share: 0.5, place: [0.5, 0.0, 0.5, 1.0] });
        pages.share(1, 0.25);
        pages.share(0, -3.0);
        pages.share(9, 0.4);
        assert_eq!(pages.text(), "across 0.1 0 down 0.25 1 2");
    }

    #[test]
    fn it_is_read_as_it_was_written() {
        let mut pages = three();
        pages.share(1, 1.0 / 3.0);
        let read = Pages::parse(&pages.text()).unwrap();
        assert_eq!(read.text(), pages.text());
        for wrong in [
            "",
            "x",
            "across",
            "across 0.5 1",
            "across 0.5 1 1",
            "0 1",
            "down no 1 2",
            "down NaN 1 2",
        ] {
            assert_eq!(Pages::parse(wrong), None, "{wrong}");
        }
        assert_eq!(Pages::parse(&"down 0.5 1 ".repeat(9_000)), None);
    }
}
