//! Moving pictures to show to others, as GIFs.

use std::collections::HashMap;

use super::image::{Image, Rgba};
use super::palette::nearest;

/// Writes frames, each with how long it is seen in thousandths of a second. A GIF has 256
/// colours and one of them is none, so with more than 255 the rest become the nearest.
pub fn write(frames: &[(Image, u32)]) -> Vec<u8> {
    let Some((first, _)) = frames.first() else { return Vec::new() };
    let (colors, places) = colors(frames);
    // As many as a power of two says, and at least four.
    let bits = (usize::BITS - colors.len().leading_zeros()).max(2) as u8;
    let mut file = b"GIF89a".to_vec();
    let size = |file: &mut Vec<u8>, image: &Image| {
        file.extend((image.width() as u16).to_le_bytes());
        file.extend((image.height() as u16).to_le_bytes());
    };
    size(&mut file, first);
    file.extend([0x80 | (bits - 1), 0, 0]);
    for at in 0..1 << bits {
        // The first is the one that can't be seen.
        let color = usize::checked_sub(at, 1).and_then(|at| colors.get(at));
        file.extend(&color.unwrap_or(&[0; 4])[..3]);
    }
    // Begins again forever.
    file.extend(b"\x21\xff\x0bNETSCAPE2.0\x03\x01\x00\x00\x00");
    for (image, time) in frames {
        let time = ((time + 5) / 10).clamp(2, 65535) as u16;
        file.extend([0x21, 0xf9, 4, 0b1001]);
        file.extend(time.to_le_bytes());
        file.extend([0, 0, 0x2c, 0, 0, 0, 0]);
        size(&mut file, image);
        file.extend([0, bits]);
        let pixels = image.area().pixels().map(|at| places.get(&image.get(at)).copied());
        for block in packed(pixels.map(Option::unwrap_or_default), bits).chunks(255) {
            file.push(block.len() as u8);
            file.extend(block);
        }
        file.push(0);
    }
    file.push(0x3b);
    file
}

/// The colours that are used most, and the place of every colour among them.
fn colors(frames: &[(Image, u32)]) -> (Vec<Rgba>, HashMap<Rgba, u8>) {
    let mut uses: HashMap<Rgba, usize> = HashMap::new();
    for (image, _) in frames {
        for color in image.area().pixels().map(|at| image.get(at)).filter(|it| it[3] >= 128) {
            *uses.entry(color).or_default() += 1;
        }
    }
    let mut all: Vec<(Rgba, usize)> = uses.into_iter().collect();
    all.sort_by_key(|(color, count)| (std::cmp::Reverse(*count), *color));
    let solid = |it: Rgba| [it[0], it[1], it[2], 255];
    let mut colors: Vec<Rgba> = Vec::new();
    for (color, _) in &all {
        if colors.len() < 255 && !colors.contains(&solid(*color)) {
            colors.push(solid(*color));
        }
    }
    let place = |color: Rgba| {
        let near = nearest(&colors, solid(color));
        colors.iter().position(|it| *it == near).map_or(0, |at| at as u8 + 1)
    };
    let places = all.iter().map(|(color, _)| (*color, place(*color))).collect();
    (colors, places)
}

/// Packs places in the way of Lempel, Ziv and Welch.
fn packed(places: impl Iterator<Item = u8>, bits: u8) -> Vec<u8> {
    let (clear, end) = (1_u16 << bits, (1 << bits) + 1);
    let (mut out, mut held, mut count) = (Vec::new(), 0_u32, 0_u32);
    let mut put = |code: u16, wide: u32| {
        held |= u32::from(code) << count;
        count += wide;
        while count >= 8 {
            out.push(held as u8);
            held >>= 8;
            count -= 8;
        }
    };
    let mut known: HashMap<(u16, u8), u16> = HashMap::new();
    let (mut wide, mut next) = (u32::from(bits) + 1, end + 1);
    put(clear, wide);
    let mut row: Option<u16> = None;
    for place in places {
        let Some(code) = row else {
            row = Some(u16::from(place));
            continue;
        };
        if let Some(longer) = known.get(&(code, place)) {
            row = Some(*longer);
            continue;
        }
        put(code, wide);
        if next < 4096 {
            known.insert((code, place), next);
            if next == 1 << wide {
                wide += 1;
            }
            next += 1;
        } else {
            put(clear, wide);
            known.clear();
            (wide, next) = (u32::from(bits) + 1, end + 1);
        }
        row = Some(u16::from(place));
    }
    if let Some(code) = row {
        put(code, wide);
    }
    put(end, wide);
    put(0, 7);
    out
}

#[cfg(test)]
mod tests {
    use super::super::stroke::Chance;
    use super::*;

    /// Takes apart what was packed.
    fn unpacked(bytes: &[u8], bits: u8) -> Vec<u8> {
        let (clear, end) = (1_usize << bits, (1_usize << bits) + 1);
        let (mut at, mut wide, mut out) = (0, usize::from(bits) + 1, Vec::new());
        let mut known: Vec<Vec<u8>> = Vec::new();
        let mut last: Option<usize> = None;
        loop {
            let bit = |it: usize| usize::from(bytes[it / 8] >> (it % 8) & 1);
            let code = (0..wide).map(|it| bit(at + it) << it).sum::<usize>();
            at += wide;
            if code == clear {
                known = (0..clear).map(|it| vec![it as u8]).chain([vec![], vec![]]).collect();
                (wide, last) = (usize::from(bits) + 1, None);
                continue;
            }
            if code == end {
                return out;
            }
            if let Some(last) = last.filter(|_| known.len() < 4096) {
                let first = known.get(code).unwrap_or(&known[last])[0];
                known.push([&known[last][..], &[first]].concat());
            }
            out.extend(&known[code]);
            last = Some(code);
            if known.len() == 1 << wide && wide < 12 {
                wide += 1;
            }
        }
    }

    #[test]
    fn what_is_packed_comes_out_again() {
        let mut chance = Chance::new(5);
        for (bits, count) in [(2, 0), (2, 1), (2, 9000), (4, 5000), (8, 20_000)] {
            let places: Vec<u8> = (0..count).map(|_| chance.below(1 << bits) as u8).collect();
            assert!(unpacked(&packed(places.iter().copied(), bits), bits) == places, "{bits}");
        }
        assert!(unpacked(&packed([3; 9000].into_iter(), 2), 2) == [3; 9000]);
    }

    #[test]
    fn a_file_has_its_frames() {
        let frame =
            |by: i32| {
                Image::from_fn(3, 2, |[x, y]| {
                    if x == y { [0; 4] } else { [(x + by) as u8, y as u8, 0, 255] }
                })
            };
        let file = write(&[(frame(0), 100), (frame(5), 45)]);
        assert_eq!(&file[..10], b"GIF89a\x03\0\x02\0");
        assert_eq!(file.last(), Some(&0x3b));
        let read =
            rune_codecs::gif::decode_first_frame_rgba8(&file, rune_codecs::DecodeLimits::default());
        assert_eq!(read.unwrap().1.pixels, frame(0).bytes());
        assert!(write(&[]).is_empty());
    }

    #[test]
    fn too_many_colors_become_the_nearest() {
        let image = Image::from_fn(40, 40, |[x, y]| [x as u8 * 6, y as u8 * 6, 9, 255]);
        let (colors, places) = colors(&[(image, 1)]);
        assert_eq!((colors.len(), places.len()), (255, 1600));
        assert!(places.values().all(|it| *it > 0));
    }
}
