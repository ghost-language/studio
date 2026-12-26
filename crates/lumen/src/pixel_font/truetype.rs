//! Makes a TrueType font of one that is made of pixels.

use super::{Glyph, PixelFont};

/// How many of the font's units a pixel is.
const UNIT: i32 = 128;
/// Says in a font that it is of Lumen.
const VENDOR: &[u8; 4] = b"LUMN";

/// The numbers of a table, as TrueType writes them.
#[derive(Default)]
struct Table(Vec<u8>);

impl Table {
    fn u8(&mut self, it: u8) -> &mut Table {
        self.0.push(it);
        self
    }

    fn u16(&mut self, it: impl TryInto<u16>) -> &mut Table {
        self.0.extend(it.try_into().unwrap_or(u16::MAX).to_be_bytes());
        self
    }

    fn i16(&mut self, it: i32) -> &mut Table {
        self.0.extend((it.clamp(i16::MIN.into(), i16::MAX.into()) as i16).to_be_bytes());
        self
    }

    fn u32(&mut self, it: u32) -> &mut Table {
        self.0.extend(it.to_be_bytes());
        self
    }
}

/// The corners of the outlines of a glyph, in pixels, with `y` going up from the line. What is
/// inside is at the right of every side.
fn outlines(glyph: &Glyph, ascent: i32) -> Vec<Vec<[i32; 2]>> {
    // The sides between a pixel and what isn't one, each from where it begins.
    let mut sides: std::collections::BTreeMap<[i32; 2], Vec<[i32; 2]>> = Default::default();
    for y in 0..glyph.rows.len() as i32 {
        for x in (0..glyph.width as i32).filter(|x| glyph.get([*x, y])) {
            let (top, low) = (ascent - y, ascent - y - 1);
            let mut side = |from: [i32; 2], to| sides.entry(from).or_default().push(to);
            if !glyph.get([x, y - 1]) {
                side([x, top], [x + 1, top]);
            }
            if !glyph.get([x + 1, y]) {
                side([x + 1, top], [x + 1, low]);
            }
            if !glyph.get([x, y + 1]) {
                side([x + 1, low], [x, low]);
            }
            if !glyph.get([x - 1, y]) {
                side([x, low], [x, top]);
            }
        }
    }
    let mut all = Vec::new();
    while let Some(start) = sides.keys().next().copied() {
        let (mut line, mut at, mut way) = (Vec::new(), start, [0, 0]);
        while let Some(next) = sides.get_mut(&at) {
            // Where two pixels only touch at a corner, it turns right and stays with its own.
            let right = [at[0] + way[1], at[1] - way[0]];
            let which = next.iter().position(|it| *it == right).unwrap_or(0);
            let to = next.swap_remove(which);
            if next.is_empty() {
                sides.remove(&at);
            }
            let new = [to[0] - at[0], to[1] - at[1]];
            if new != way {
                line.push(at);
            }
            (at, way) = (to, new);
            if at == start {
                break;
            }
        }
        // It began in the middle of a side.
        if let [first, second, ..] = line[..]
            && [(second[0] - first[0]).signum(), (second[1] - first[1]).signum()] == way
        {
            line.remove(0);
        }
        all.push(line);
    }
    all
}

/// The smallest and the largest place of some corners, in units.
fn bounds(outlines: &[Vec<[i32; 2]>]) -> [i32; 4] {
    let all = || outlines.iter().flatten();
    let least = |axis: usize| all().map(|it| it[axis]).min().unwrap_or(0) * UNIT;
    let most = |axis: usize| all().map(|it| it[axis]).max().unwrap_or(0) * UNIT;
    [least(0), least(1), most(0), most(1)]
}

/// A glyph as the table of glyphs has it.
fn glyf(outlines: &[Vec<[i32; 2]>]) -> Vec<u8> {
    if outlines.is_empty() {
        return Vec::new();
    }
    let mut out = Table::default();
    out.u16(outlines.len());
    bounds(outlines).iter().for_each(|it| _ = out.i16(*it));
    let mut last = 0;
    for line in outlines {
        last += line.len();
        out.u16(last - 1);
    }
    out.u16(0);
    // Every point is a corner, and none of them is written shorter than it could be.
    (0..last).for_each(|_| _ = out.u8(1));
    for axis in 0..2 {
        let mut from = 0;
        for point in outlines.iter().flatten() {
            out.i16((point[axis] - from) * UNIT);
            from = point[axis];
        }
    }
    while !out.0.len().is_multiple_of(4) {
        out.u8(0);
    }
    out.0
}

/// Which glyph a character is, in the form that every program reads and the one that has more
/// than 65,536 of them. The glyphs are in the order of the characters, after the first.
fn cmap(characters: &[char]) -> Table {
    let mut runs: Vec<[u32; 3]> = Vec::new();
    for (at, it) in characters.iter().enumerate() {
        let (it, glyph) = (*it as u32, at as u32 + 1);
        match runs.last_mut() {
            Some([_, last, _]) if *last + 1 == it && it != 0x1_0000 => *last = it,
            _ => runs.push([it, it, glyph]),
        }
    }
    let mut small: Vec<[u32; 3]> = runs.iter().copied().filter(|it| it[1] < 0xffff).collect();
    small.push([0xffff, 0xffff, 0]);
    let count = small.len();
    let mut four = Table::default();
    let half = 1 << count.ilog2();
    four.u16(4u16).u16(16 + count * 8).u16(0).u16(count * 2);
    four.u16(half * 2).u16(count.ilog2()).u16((count - half) * 2);
    small.iter().for_each(|it| _ = four.u16(it[1]));
    four.u16(0);
    small.iter().for_each(|it| _ = four.u16(it[0]));
    for [first, _, glyph] in &small {
        // The last one has to come out as the glyph for what isn't there.
        four.u16(glyph.wrapping_sub(*first) & 0xffff);
    }
    small.iter().for_each(|_| _ = four.u16(0));

    let mut out = Table::default();
    out.u16(0).u16(2);
    out.u16(3).u16(1).u32(20);
    out.u16(3).u16(10).u32(20 + four.0.len() as u32);
    out.0.extend(four.0);
    out.u16(12).u16(0).u32(16 + runs.len() as u32 * 12).u32(0).u32(runs.len() as u32);
    runs.iter().flatten().for_each(|it| _ = out.u32(*it));
    out
}

/// What a font says about itself.
fn name(font: &PixelFont) -> Table {
    let family = if font.name.is_empty() { "Untitled" } else { &font.name };
    // The last name can only have some of the letters.
    let plain: String = family.chars().filter(char::is_ascii_alphanumeric).collect();
    let plain = if plain.is_empty() { "Untitled".to_owned() } else { plain };
    let mut all = vec![
        (1, family.to_owned()),
        (2, "Regular".to_owned()),
        (3, format!("{plain}-Regular")),
        (4, family.to_owned()),
        (5, "Version 1.000".to_owned()),
        (6, format!("{plain}-Regular")),
    ];
    if !font.author.is_empty() {
        all.push((9, font.author.clone()));
    }
    let (mut out, mut texts) = (Table::default(), Table::default());
    out.u16(0).u16(all.len()).u16(6 + all.len() * 12);
    for (which, text) in all {
        let at = texts.0.len();
        text.encode_utf16().for_each(|it| _ = texts.u16(it));
        out.u16(3).u16(1).u16(0x409).u16(which).u16(texts.0.len() - at).u16(at);
    }
    out.0.extend(texts.0);
    out
}

fn kern(font: &PixelFont, characters: &[char]) -> Option<Table> {
    let glyph = |it: &char| characters.binary_search(it).ok().map(|at| at as u32 + 1);
    let pairs = font.kerning.iter().filter(|it| *it.1 != 0);
    let pairs = pairs.filter_map(|((a, b), by)| Some((glyph(a)?, glyph(b)?, *by)));
    // There is no room for the length of more.
    let pairs: Vec<_> = pairs.take(10_000).collect();
    let half = 1usize << pairs.len().checked_ilog2()?;
    let mut out = Table::default();
    out.u16(0).u16(1);
    out.u16(0).u16(14 + pairs.len() * 6).u16(1);
    out.u16(pairs.len()).u16(half * 6).u16(half.ilog2()).u16((pairs.len() - half) * 6);
    for (a, b, by) in pairs {
        out.u16(a).u16(b).i16(by * UNIT);
    }
    Some(out)
}

fn sum(bytes: &[u8]) -> u32 {
    let word = |it: &[u8]| {
        let mut word = [0; 4];
        word[..it.len()].copy_from_slice(it);
        u32::from_be_bytes(word)
    };
    bytes.chunks(4).fold(0, |sum: u32, it| sum.wrapping_add(word(it)))
}

/// Whether the bytes of a TrueType font were written here.
pub fn is_ours(bytes: &[u8]) -> bool {
    bytes.windows(VENDOR.len()).any(|it| it == VENDOR)
}

/// The font as the bytes of a TrueType file.
pub fn write(font: &PixelFont) -> Vec<u8> {
    let (ascent, descent) = (font.ascent as i32, font.descent as i32);
    let characters: Vec<char> = font.glyphs.keys().copied().take(65_534).collect();
    // What isn't there is seen as a box.
    let mut none = Glyph::new((font.ascent / 2 + 1).max(3), font.height());
    let box_wide = none.width as i32;
    for y in 0..ascent {
        for x in 0..box_wide {
            let is_edge = x == 0 || y == 0 || x == box_wide - 1 || y == ascent - 1;
            none.set([x, y], is_edge);
        }
    }
    let glyphs = || std::iter::once(&none).chain(font.glyphs.values().take(65_534));

    let (mut glyf_table, mut loca, mut hmtx) = <(Table, Table, Table)>::default();
    let (mut most_points, mut most_lines, mut widest, mut wide_sum) = (0, 0, 0, 0);
    let mut whole = [0i32; 4];
    let mut sides = [i32::MAX, i32::MAX];
    for glyph in glyphs() {
        let lines = outlines(glyph, ascent);
        let [left, low, right, top] = bounds(&lines);
        let advance = ((glyph.width as i32 + font.letter_spacing) * UNIT).max(0);
        loca.u32(glyf_table.0.len() as u32);
        glyf_table.0.extend(glyf(&lines));
        hmtx.u16(advance).i16(left);
        most_points = most_points.max(lines.iter().map(Vec::len).sum());
        most_lines = most_lines.max(lines.len());
        widest = widest.max(advance);
        wide_sum += i64::from(advance);
        if !lines.is_empty() {
            whole = [whole[0].min(left), whole[1].min(low), whole[2].max(right), whole[3].max(top)];
            sides = [sides[0].min(left), sides[1].min(advance - right)];
        }
    }
    loca.u32(glyf_table.0.len() as u32);
    let count = characters.len() + 1;
    let [up, down, gap] = [ascent * UNIT, descent * UNIT, font.line_spacing as i32 * UNIT];

    let mut head = Table::default();
    head.u32(0x0001_0000).u32(0x0001_0000).u32(0).u32(0x5f0f_3cf5);
    // The line is at 0, and it isn't meant for sizes that are no whole number.
    head.u16(0b1011).u16(up + down).u32(0).u32(0).u32(0).u32(0);
    whole.iter().for_each(|it| _ = head.i16(*it));
    head.u16(0).u16(font.height()).i16(2).i16(1).i16(0);

    let mut hhea = Table::default();
    hhea.u32(0x0001_0000).i16(up).i16(-down).i16(gap).u16(widest);
    hhea.i16(sides[0]).i16(sides[1]).i16(whole[2]).i16(1).i16(0).i16(0);
    (0..5).for_each(|_| _ = hhea.i16(0));
    hhea.u16(count);

    let mut maxp = Table::default();
    maxp.u32(0x0001_0000).u16(count).u16(most_points).u16(most_lines);
    maxp.u16(0).u16(0).u16(2);
    (0..8).for_each(|_| _ = maxp.u16(0));

    let tall_of = |it: char| {
        let rows = font.glyphs.get(&it).and_then(|it| it.rows.iter().position(|row| *row != 0));
        rows.map_or(0, |row| (ascent - row as i32) * UNIT)
    };
    let mut os2 = Table::default();
    os2.u16(4).i16((wide_sum / count as i64) as i32).u16(400).u16(5).u16(0);
    // How small letters above and below the line are, and the line through a text.
    for it in [up / 2, up / 2, 0, down, up / 2, up / 2, 0, up / 2, UNIT, up / 3] {
        os2.i16(it);
    }
    os2.i16(0);
    (0..10).for_each(|_| _ = os2.u8(0));
    os2.u32(1).u32(0).u32(0).u32(0);
    os2.0.extend(VENDOR);
    let first = characters.first().map_or(0, |it| *it as u32);
    let last = characters.last().map_or(0, |it| *it as u32);
    // It is a regular one, and its lines are as far apart as said next.
    os2.u16(0x40 | 0x80).u16(first).u16(last);
    os2.i16(up).i16(-down).i16(gap).u16(up).u16(down);
    os2.u32(1).u32(0);
    os2.i16(tall_of('x')).i16(tall_of('H')).u16(0).u16(32).u16(1);

    let mut post = Table::default();
    post.u32(0x0003_0000).u32(0).i16(-UNIT).i16(UNIT).u32(0).u32(0).u32(0).u32(0).u32(0);

    let mut tables = vec![
        (*b"OS/2", os2),
        (*b"cmap", cmap(&characters)),
        (*b"glyf", glyf_table),
        (*b"head", head),
        (*b"hhea", hhea),
        (*b"hmtx", hmtx),
    ];
    tables.extend(kern(font, &characters).map(|it| (*b"kern", it)));
    tables.extend([(*b"loca", loca), (*b"maxp", maxp), (*b"name", name(font)), (*b"post", post)]);

    let half = 1usize << tables.len().ilog2();
    let mut out = Table::default();
    out.u32(0x0001_0000).u16(tables.len());
    out.u16(half * 16).u16(half.ilog2()).u16((tables.len() - half) * 16);
    let mut at = 12 + tables.len() * 16;
    let mut head_at = 0;
    for (tag, table) in &tables {
        out.0.extend(tag);
        out.u32(sum(&table.0)).u32(at as u32).u32(table.0.len() as u32);
        if tag == b"head" {
            head_at = at;
        }
        at += table.0.len().next_multiple_of(4);
    }
    for (_, table) in tables {
        out.0.extend(table.0);
        out.0.resize(out.0.len().next_multiple_of(4), 0);
    }
    let rest = 0xb1b0_afba_u32.wrapping_sub(sum(&out.0));
    out.0[head_at + 8..head_at + 12].copy_from_slice(&rest.to_be_bytes());
    out.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::glyphs::Face;

    #[test]
    fn an_outline_goes_around_what_belongs_together() {
        let lines = |rows: &[&str]| {
            let mut lines = outlines(&Glyph::of(rows), rows.len() as i32);
            lines.iter_mut().for_each(|it| it.sort_unstable());
            lines.sort_unstable();
            lines
        };
        assert_eq!(lines(&["##", "##"]), [[[0, 0], [0, 2], [2, 0], [2, 2]]]);
        assert_eq!(lines(&["###", "#.#", "###"]).len(), 2, "around, and around the hole");
        assert_eq!(lines(&["#.", ".#"]).iter().map(Vec::len).collect::<Vec<_>>(), [4, 4]);
        assert_eq!(lines(&["##", "#."])[0].len(), 6);
        assert!(lines(&["..", ".."]).is_empty());
    }

    #[test]
    fn it_is_read_as_any_other_font() {
        let mut font = PixelFont { ascent: 3, descent: 1, ..PixelFont::default() };
        font.name = "Tiny Moth".to_owned();
        font.author = "Ada".to_owned();
        let drawn = [
            ('!', Glyph::of(&["#", "#", ".", "#"])),
            ('A', Glyph::of(&[".#.", "###", "#.#", "..."])),
            ('B', Glyph::of(&["##.", "#.#", "###", "..."])),
            ('é', Glyph::of(&["..#", "##.", "#.#", "#.."])),
            ('🙂', Glyph::of(&["#.#", "...", "###", "..."])),
        ];
        font.glyphs.extend(drawn);
        font.glyphs.insert(' ', Glyph::new(2, 4));
        font.kerning.insert(('A', 'B'), -2);
        for size in [4, 12] {
            let face = Face::new(write(&font).into(), size as f32).unwrap();
            let times = size / 4;
            assert_eq!(
                (face.ascent, face.descent, face.line_height),
                (3 * times, -times, 5 * times)
            );
            assert_eq!(face.kerning('A', 'B'), -2.0 * times as f32);
            assert_eq!(face.kerning('B', 'A'), 0.0);
            for (it, glyph) in &font.glyphs {
                let drawn = face.glyph(*it, true);
                assert_eq!(drawn.advance, (glyph.width as i32 + 1) * times, "{it}");
                for y in 0..size {
                    for x in 0..glyph.width as i32 * times {
                        let [at, row] = [x - drawn.left, y - (face.ascent - drawn.top)];
                        let is_in =
                            (0..drawn.width).contains(&at) && (0..drawn.height).contains(&row);
                        let much = if is_in {
                            drawn.coverage[(row * drawn.width + at) as usize]
                        } else {
                            0
                        };
                        let is_on = glyph.get([x / times, y / times]);
                        assert_eq!(much, if is_on { 255 } else { 0 }, "{it} at {x}, {y}");
                    }
                }
            }
            assert!(!face.has('Z') && face.glyph('Z', true).width > 0);
            assert_eq!(
                (face.about().family, face.about().designer),
                ("Tiny Moth".into(), "Ada".into())
            );
            assert_eq!(face.characters().len(), 6);
        }
    }

    #[test]
    fn one_without_characters_can_be_read_too() {
        let face = Face::new(write(&PixelFont::default()).into(), 9.0).unwrap();
        assert_eq!((face.characters().len(), face.height), (0, 9));
        assert!(is_ours(&write(&PixelFont::default())) && !is_ours(crate::text::SILVER));
    }
}
