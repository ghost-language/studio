//! Changes to colours, and outlines.

use super::draw::apart;
use super::image::{Area, CLEAR, Rgba};
use super::model::{Cel, Sprite};

/// A colour as its hue in degrees, and its saturation and brightness from 0 to 1.
pub fn to_hsv([r, g, b, _]: Rgba) -> [f32; 3] {
    let [r, g, b] = [r, g, b].map(|it| f32::from(it) / 255.0);
    let (most, least) = (r.max(g).max(b), r.min(g).min(b));
    let wide = most - least;
    let hue = if wide == 0.0 {
        0.0
    } else if most == r {
        60.0 * ((g - b) / wide).rem_euclid(6.0)
    } else if most == g {
        60.0 * ((b - r) / wide + 2.0)
    } else {
        60.0 * ((r - g) / wide + 4.0)
    };
    [hue, if most == 0.0 { 0.0 } else { wide / most }, most]
}

/// The solid colour of a hue, a saturation and a brightness.
pub fn from_hsv([hue, saturation, value]: [f32; 3]) -> Rgba {
    let part = |by: f32| {
        let at = (by + hue / 60.0).rem_euclid(6.0);
        let least = at.min(4.0 - at).clamp(0.0, 1.0);
        ((value - value * saturation * least) * 255.0).round() as u8
    };
    [part(5.0), part(3.0), part(1.0), 255]
}

/// How bright a colour looks, from 0 to 1.
pub fn light([r, g, b, _]: Rgba) -> f32 {
    (0.299 * f32::from(r) + 0.587 * f32::from(g) + 0.114 * f32::from(b)) / 255.0
}

/// How colours are changed: each is 0 for no change. The hue is in degrees, and the others from
/// -1 to 1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Adjust {
    /// Goes around the wheel of colours.
    pub hue: f32,
    /// Up to twice as colourful, or down to grey.
    pub saturation: f32,
    /// Up to white, or down to black.
    pub light: f32,
    /// Away from the middle, or towards it.
    pub contrast: f32,
}

impl Adjust {
    /// What becomes of a colour.
    pub fn apply(self, was: Rgba) -> Rgba {
        if was[3] == 0 || self == Adjust::default() {
            return was;
        }
        let [hue, saturation, value] = to_hsv(was);
        let saturation = (saturation * (1.0 + self.saturation)).clamp(0.0, 1.0);
        let color = from_hsv([hue + self.hue, saturation, value]);
        let steep = if self.contrast > 0.0 {
            1.0 / (1.0 - self.contrast.min(0.99))
        } else {
            1.0 + self.contrast
        };
        let part = |it: u8| {
            let it = (f32::from(it) / 255.0 - 0.5) * steep + 0.5;
            let to = if self.light > 0.0 { 1.0 } else { 0.0 };
            let it = it.clamp(0.0, 1.0);
            ((it + (to - it) * self.light.abs()) * 255.0).round() as u8
        };
        [part(color[0]), part(color[1]), part(color[2]), was[3]]
    }
}

/// The opposite of a colour.
pub fn inverted([r, g, b, a]: Rgba) -> Rgba {
    if a == 0 { CLEAR } else { [255 - r, 255 - g, 255 - b, a] }
}

/// Another colour in the place of one, and of those that are close to it.
pub fn replaced(was: Rgba, old: Rgba, new: Rgba, tolerance: u8) -> Rgba {
    if apart(was, old) <= tolerance { new } else { was }
}

/// An outline around what is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Outline {
    /// Its colour.
    pub color: Rgba,
    /// Whether it goes on the pixels at the edge, and not around them.
    pub is_inside: bool,
    /// Whether it goes around corners too.
    pub is_square: bool,
}

impl Outline {
    /// Draws it on a cel.
    pub fn draw(self, sprite: &mut Sprite, layer: usize, frame: usize) {
        let Some(cel) = sprite.cel(layer, frame).cloned() else { return };
        let bounds = cel.bounds();
        if bounds.is_empty() {
            return;
        }
        let mut new: Cel = cel.over(bounds.grown(1).and(sprite.area()));
        let [x, y] = new.at;
        let is_there = |at: [i32; 2]| cel.get(at)[3] > 0;
        new.image.change(new.image.area(), |at, was| {
            let at = [at[0] + x, at[1] + y];
            let mut near = Area::new(at[0], at[1], 1, 1)
                .grown(1)
                .pixels()
                .filter(|it| *it != at && (self.is_square || it[0] == at[0] || it[1] == at[1]));
            let is_edge = if self.is_inside {
                is_there(at) && near.any(|it| !is_there(it))
            } else {
                !is_there(at) && near.any(is_there)
            };
            if is_edge { self.color } else { was }
        });
        sprite.put(layer, frame, new);
    }
}

#[cfg(test)]
mod tests {
    use super::super::image::Image;
    use super::*;

    #[test]
    fn hues_go_there_and_back() {
        assert_eq!(to_hsv([255, 0, 0, 255]), [0.0, 1.0, 1.0]);
        assert_eq!(to_hsv([0, 0, 128, 255])[0], 240.0);
        for color in [[12, 200, 77, 255], [255, 255, 255, 255], [0; 4], [200, 3, 190, 255]] {
            assert_eq!(from_hsv(to_hsv(color))[..3], color[..3]);
        }
    }

    #[test]
    fn colors_are_adjusted() {
        let red = [200, 0, 0, 90];
        let on = |adjust: Adjust| adjust.apply(red);
        let none = Adjust::default();
        assert_eq!(on(none), red);
        assert_eq!(on(Adjust { hue: 120.0, ..none }), [0, 200, 0, 90]);
        assert_eq!(on(Adjust { saturation: -1.0, ..none }), [200, 200, 200, 90]);
        assert_eq!(on(Adjust { light: 1.0, ..none }), [255, 255, 255, 90]);
        assert_eq!(on(Adjust { light: -0.5, ..none }), [100, 0, 0, 90]);
        assert_eq!(on(Adjust { contrast: -1.0, ..none }), [128, 128, 128, 90]);
        assert_eq!(on(Adjust { contrast: 1.0, ..none }), [255, 0, 0, 90]);
        assert_eq!(inverted(red), [55, 255, 255, 90]);
        assert_eq!(replaced(red, [198, 0, 0, 90], [1; 4], 2), [1; 4]);
        assert_eq!(replaced(red, [198, 0, 0, 90], [1; 4], 1), red);
    }

    #[test]
    fn an_outline_goes_around_or_along_the_edge() {
        let color = [1, 1, 1, 255];
        let draw = |is_inside, is_square| {
            let mut sprite = Sprite::new(5, 5);
            let image = Image::from_fn(3, 3, |_| [9, 9, 9, 255]);
            sprite.put(0, 0, Cel { at: [1, 1], image, opacity: 255 });
            Outline { color, is_inside, is_square }.draw(&mut sprite, 0, 0);
            let image = sprite.flatten(0, sprite.area());
            image.area().pixels().filter(|at| image.get(*at) == color).count()
        };
        assert_eq!((draw(false, false), draw(false, true)), (12, 16));
        assert_eq!((draw(true, false), draw(true, true)), (8, 8));
    }
}
