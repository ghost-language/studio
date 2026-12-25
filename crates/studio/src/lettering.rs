//! Text on a sprite, in the font that comes with Lumen or in one of the game.

use std::borrow::Cow;

use lumen::glyphs::Face;
use lumen::text::{SILVER, SILVER_SIZE};
use studio_core::Project;
use studio_core::sprite::{Area, Blend, Cel, Clip, Image, Mask, Rgba};

/// The largest text, in pixels.
pub const MOST_SIZE: i32 = 256;

/// A font that can be written with.
pub struct Font {
    pub name: String,
    data: Cow<'static, [u8]>,
}

/// How a text is written.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lettering {
    /// Where its upper left corner is.
    pub at: [i32; 2],
    pub size: i32,
    /// Which of the fonts it is in.
    pub font: usize,
    /// Whether it has soft edges.
    pub is_smooth: bool,
}

impl Lettering {
    pub fn new(at: [i32; 2]) -> Lettering {
        Lettering { at, size: SILVER_SIZE as i32, font: 0, is_smooth: false }
    }
}

/// The font of Lumen, and those in the folder of the game.
pub fn fonts(project: Option<&Project>) -> Vec<Font> {
    let mut all = vec![Font { name: "Silver".to_owned(), data: Cow::Borrowed(SILVER) }];
    let Some(project) = project else { return all };
    let is_font = |path: &str| {
        let path = path.to_lowercase();
        path.ends_with(".ttf") || path.ends_with(".otf")
    };
    for file in project.files.iter().filter(|it| is_font(&it.path)) {
        let data = std::fs::read(project.place(file)).ok();
        // One that can't be read is of no use here.
        let Some(data) = data.filter(|it| Face::new(Cow::Owned(it.clone()), 16.0).is_ok()) else {
            continue;
        };
        let name = file.path.rsplit('/').next().unwrap_or(&file.path);
        let name = name.rsplit_once('.').map_or(name, |it| it.0);
        all.push(Font { name: name.to_owned(), data: Cow::Owned(data) });
    }
    all
}

/// A text as pixels, or nothing if there is nothing to be seen of it.
pub fn written(words: &str, it: Lettering, fonts: &[Font], color: Rgba) -> Option<Clip> {
    let font = fonts.get(it.font).or(fonts.first())?;
    let face = Face::new(font.data.clone(), it.size as f32).ok()?;
    let mut pixels: Vec<([i32; 2], u8)> = Vec::new();
    for (row, line) in words.lines().enumerate() {
        let base = face.ascent + row as i32 * face.line_height;
        let (mut right, mut last) = (0, None);
        for character in line.chars() {
            if let Some(last) = last {
                right += face.kerning(last, character).round() as i32;
            }
            let glyph = face.glyph(character, it.is_smooth);
            let wide = glyph.width.max(1) as usize;
            for (y, line) in glyph.coverage.chunks(wide).enumerate() {
                for (x, much) in line.iter().enumerate().filter(|it| *it.1 > 0) {
                    let at = [right + glyph.left + x as i32, base - glyph.top + y as i32];
                    pixels.push((at, *much));
                }
            }
            right += glyph.advance;
            last = Some(character);
        }
    }
    let area =
        pixels.iter().fold(Area::default(), |area, ([x, y], _)| area.with(Area::new(*x, *y, 1, 1)));
    if area.is_empty() {
        return None;
    }
    let mut image = Image::new(area.w, area.h);
    for ([x, y], much) in pixels {
        let [r, g, b, a] = color;
        let much = (u16::from(a) * u16::from(much) / 255) as u8;
        let at = [x - area.x, y - area.y];
        if image.get(at)[3] < much {
            image.set(at, [r, g, b, much]);
        }
    }
    let mask = Mask::from_fn(image.area(), |at| image.get(at)[3] > 0);
    Some(Clip { image, mask, at: [it.at[0] + area.x, it.at[1] + area.y] })
}

/// A cel with a text over it.
pub fn over(cel: Option<&Cel>, clip: &Clip, whole: Area) -> Cel {
    let none = Cel { at: [0, 0], image: Image::new(0, 0), opacity: 255 };
    let mut cel = cel.cloned().unwrap_or(none).over(whole);
    let (from, at) = (cel.at, clip.at);
    let area = clip.image.area().moved(at).and(whole);
    cel.image.change(area.moved([-from[0], -from[1]]), |[x, y], was| {
        let pixel = clip.image.get([x + from[0] - at[0], y + from[1] - at[1]]);
        Blend::Normal.over(was, pixel, 255)
    });
    cel
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_text_is_as_large_as_its_letters() {
        let write = |words: &str, it: Lettering| written(words, it, &fonts(None), [9, 8, 7, 255]);
        let one = write("Hi", Lettering::new([3, 4])).unwrap();
        assert!(one.at[0] >= 3 && one.at[1] > 4, "{:?}", one.at);
        let pixels: Vec<_> = one.image.area().pixels().map(|at| one.image.get(at)).collect();
        assert!(pixels.iter().all(|it| it[3] == 0 || *it == [9, 8, 7, 255]));
        let two = write("Hi\nHi", Lettering::new([3, 4])).unwrap();
        assert_eq!(one.image.width(), two.image.width());
        assert!(two.image.height() > one.image.height() * 2);
        assert_eq!(write("  ", Lettering::new([0, 0])), None);
        let whole = Area::new(0, 0, 8, 12);
        let cel = over(None, &one, whole);
        assert_eq!(cel.get([one.at[0], one.at[1]]), one.image.get([0, 0]));
    }
}
