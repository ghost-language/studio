//! The pixels of a picture, and what can be told from them.

use std::collections::HashMap;

/// A picture that was read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Picture {
    /// How many pixels there are across.
    pub width: u32,
    /// How many there are down.
    pub height: u32,
    /// Red, green, blue and alpha of each, row by row from the top.
    pub pixels: Vec<u8>,
}

/// The colours a picture uses, the ones it uses most first. A pixel that can't be seen has
/// none.
pub fn palette(picture: &Picture) -> Vec<[u8; 4]> {
    // How often each is used, and where it was first, so that the order is always the same.
    let mut uses: HashMap<[u8; 4], (usize, usize)> = HashMap::new();
    let (pixels, _) = picture.pixels.as_chunks::<4>();
    for (place, &pixel) in pixels.iter().enumerate() {
        if pixel[3] > 0 {
            uses.entry(pixel).or_insert((0, place)).0 += 1;
        }
    }
    let mut colors: Vec<_> = uses.into_iter().collect();
    colors.sort_by_key(|&(_, (count, first))| (std::cmp::Reverse(count), first));
    colors.into_iter().map(|(color, _)| color).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_colors_by_how_much_they_are_used() {
        let [red, blue, green, none] =
            [[255, 0, 0, 255], [0, 0, 255, 255], [0, 255, 0, 128], [9, 9, 9, 0]];
        let pixels = [green, blue, none, red, red, none].concat();
        let picture = Picture { width: 3, height: 2, pixels };
        assert_eq!(palette(&picture), [red, green, blue]);
    }
}
