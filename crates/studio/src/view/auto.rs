//! The part of the page of a sheet that is about tiles that find their own edges: how they are
//! placed in the picture, which shapes there are, and a place to try them.

use rune::{
    Color, Cursor, Drag, El, ImageFilter, Phase, PointerButton, Shape, Tx, col, el, row, text,
};
use studio_core::map::{Layout, Sides, Terrain};

use super::marks::over;
use super::sprite::{Number, number, srgb};
use super::tiles::{Named, adds, named, part, tile_picture, words};
use crate::parts::line;
use crate::studio::Studio;
use crate::theme::*;
use crate::tiles::{TRIAL, TilesEditor};

/// How the tiles can be placed, with what that is called and what one does then.
const LAYOUTS: [(Layout, &str, &str); 9] = [
    (Layout::Full, "5 × 3", "A border around a middle, and the four inner corners on its right."),
    (Layout::Border, "3 × 3", "A border around a middle, such as a pond."),
    (
        Layout::Corners,
        "Corners",
        "The four inner corners, which are around something else, such as an island in the pond.",
    ),
    (Layout::Lines, "4 × 4", "A border around a middle, and single rows and columns beside it."),
    (Layout::Blob, "12 × 4", "All 47 shapes, as in Godot's template."),
    (Layout::Loop, "7 × 7", "All 47 shapes, where each goes on in the one beside it."),
    (
        Layout::Maker,
        "RPG Maker",
        "2 × 3 tiles, whose quarters make up all the others. They are made below.",
    ),
    (
        Layout::Middle,
        "Middle",
        "Drag over tiles that are all in the middle. Chance picks among them.",
    ),
    (
        Layout::Sides,
        "By hand",
        "Press the parts of a tile where it goes on. The middle says that it is one.",
    ),
];

/// Draws a shape: what goes on, and a border where it ends. `strong` is how much it is seen.
pub fn sketch(
    shape: Shape,
    [x, y, w, h]: [f32; 4],
    sides: Sides,
    color: Color,
    strong: f32,
) -> Shape {
    let deep = [(w * 0.24).max(1.5), (h * 0.24).max(1.5)];
    let mut shape = shape.rect([x, y, w, h], color.alpha(0.3 * strong));
    let edge = color.alpha(0.85 * strong);
    let has = |to| sides.has(to);
    // The borders on the left and right go all the way, and those between them don't lie on them.
    let (left, right) = (!has([-1, 0]), !has([1, 0]));
    let from = x + if left { deep[0] } else { 0.0 };
    let to = x + w - if right { deep[0] } else { 0.0 };
    if left {
        shape = shape.rect([x, y, deep[0], h], edge);
    }
    if right {
        shape = shape.rect([x + w - deep[0], y, deep[0], h], edge);
    }
    for (side, top) in [(-1, y), (1, y + h - deep[1])] {
        if !has([0, side]) {
            shape = shape.rect([from, top, to - from, deep[1]], edge);
            continue;
        }
        for (across, corner) in [(-1, x), (1, x + w - deep[0])] {
            if has([across, 0]) && !has([across, side]) {
                shape = shape.rect([corner, top, deep[0], deep[1]], edge);
            }
        }
    }
    shape
}

/// What a layout looks like, as large as it can be in a square.
fn picture(layout: Layout, side: f32, color: Color, strong: f32) -> El {
    let [wide, tall] = layout.size().unwrap_or([2, 2]);
    let one = side / wide.max(tall) as f32;
    let gap = if one > 8.0 { 1.0 } else { 0.5 };
    let from = [(side - one * wide as f32) / 2.0, (side - one * tall as f32) / 2.0];
    let mut shape = Shape::new();
    for y in 0..tall {
        for x in 0..wide {
            let sides = match (layout, [x, y]) {
                (Layout::Maker, [0, 0]) => Some(Sides::default()),
                (Layout::Maker, [1, 0]) => Some(Sides::named("n e s w")),
                (Layout::Maker, _) => {
                    let to = [if x == 0 { 1 } else { -1 }, if y == 1 { 1 } else { -1 }];
                    let is_on = |it: [i32; 2]| (0..2).all(|at| it[at] == 0 || it[at] == to[at]);
                    Some(Sides::from_fn(is_on))
                }
                (Layout::Sides, [x, y]) => Some(
                    [Sides::named("e se s"), Sides::ALL, Sides::named("n s"), Sides::named("w")]
                        [(y * 2 + x) as usize],
                ),
                _ => layout.sides([x, y]),
            };
            let Some(sides) = sides else { continue };
            let at = [from[0] + x as f32 * one, from[1] + y as f32 * one];
            let size = one - gap;
            shape = sketch(shape, [at[0], at[1], size, size], sides, color, strong);
        }
    }
    el().size(side, side).child(over(shape))
}

/// How large the picture of a layout is.
const PICTURE: f32 = 30.0;

fn layouts(studio: &Studio, color: Color, look: &Look) -> El {
    let taken = studio.map_art.layout;
    let entry = |(layout, name, _): &(Layout, &'static str, &'static str)| {
        let (layout, is_taken) = (*layout, *layout == taken);
        let (color, strong) = if is_taken { (color, 1.0) } else { (look.ink, 0.45) };
        let it = row()
            .key(format!("layout {name}"))
            .role("radio")
            .label(*name)
            .help(*name)
            .checked(is_taken)
            .grow(1.0)
            .w(0.0)
            .h(41.0)
            .center()
            .radius(CONTROL)
            .child(picture(layout, PICTURE, color, strong))
            .on_press(move |studio: &mut Studio| studio.map_art.layout = layout);
        if is_taken { look.raise(it, CONTROL) } else { it.hover(look.hover) }
    };
    let rows = LAYOUTS.chunks(5).map(|all| {
        let empty = (all.len()..5).map(|_| el().grow(1.0).w(0.0));
        row().w_full().gap(2.0).children(all.iter().map(entry)).children(empty)
    });
    col().key("layouts").role("radiogroup").label("Layout").w_full().gap(2.0).children(rows)
}

/// Which of the 47 shapes there are, and what makes the others.
fn shapes(editor: &TilesEditor, at: usize, terrain: &Terrain, look: &Look) -> El {
    let missing = editor.document.set().missing(at).len();
    let count = terrain.made.iter().filter(|it| terrain.tiles.contains_key(it)).count();
    let size = [INNER, INNER / 3.0];
    let one = INNER / 12.0;
    let mut marks = Shape::new();
    for (at, sides) in crate::tiles::chart() {
        let place = at.map(|it| it as f32 * one);
        if terrain.with_shape(sides).is_none() {
            let place = [place[0] + 0.5, place[1] + 0.5, one - 1.0, one - 1.0];
            marks = sketch(marks, place, sides, look.ink, 0.3);
        }
    }
    let seen = editor.trial.chart.as_ref().map(|it| {
        el().absolute(0.0, 0.0).size(size[0], size[1]).pixels(it).image_filter(ImageFilter::Nearest)
    });
    let chart = el()
        .key("shapes-chart")
        .role("image")
        .label(format!("{} of 47 shapes", 47 - missing + count))
        .size(size[0], size[1])
        .radius(4.0)
        .clip_rounded(4.0)
        .children(seen)
        .child(over(marks));
    let how = match (missing, count) {
        (0, _) => "Every shape is drawn.".to_owned(),
        (_, 0) => format!(
            "{} of 47 shapes are drawn. The others can be made from quarters of these, and go into the picture.",
            47 - missing
        ),
        _ => format!(
            "{count} of the 47 are made from the others. After drawing on those, make them again."
        ),
    };
    let name = match (missing, count) {
        (0, _) => None,
        (47, 0) => Some("Make all 47".to_owned()),
        (_, 0) => Some(format!("Make the other {missing}")),
        _ => Some("Make them again".to_owned()),
    };
    let make = name.map(|name| {
        let button = row()
            .key("make-tiles")
            .role("button")
            .label(name.clone())
            .w_full()
            .h(28.0)
            .center()
            .child(text(name).font(SMALL).color(look.ink))
            .on_press(|studio: &mut Studio| studio.make_auto_tiles());
        look.raise(button, CONTROL)
    });
    col().w_full().gap(8.0).child(chart).children(make).child(words(look, how))
}

/// How wide what is in the column is.
pub const INNER: f32 = 216.0;

/// Where the terrain is drawn to see how it looks, as wide as there is room.
pub fn tried(editor: &TilesEditor, wide: f32, look: &Look) -> El {
    let [columns, rows] = TRIAL;
    let one = (wide / columns as f32).floor();
    let tile = editor.document.set().tile;
    let tall = one * tile[1] as f32 / tile[0] as f32;
    let size = [one * columns as f32, tall * rows as f32];
    let seen = editor.trial.seen.as_ref().map(|it| {
        el().absolute(0.0, 0.0).size(size[0], size[1]).pixels(it).image_filter(ImageFilter::Nearest)
    });
    let stage = el()
        .key("trial")
        .role("image")
        .label("A place to try it")
        .size(size[0], size[1])
        .radius(6.0)
        .clip_rounded(6.0)
        .fill(look.block)
        .cursor(Cursor::Crosshair)
        .pointer_buttons([PointerButton::Secondary])
        .on_drag(move |studio: &mut Studio, drag: &mut Drag, tx: &mut Tx| {
            let is_other = tx.button() == PointerButton::Secondary;
            let at = [(drag.x / one).floor() as i32, (drag.y / tall).floor() as i32];
            studio.change_tiles(|editor, _, _| match drag.phase {
                Phase::Down => editor.trial.begin(at, is_other),
                Phase::Up => editor.trial.brush = None,
                _ => editor.trial.go_over(at),
            });
        })
        .children(seen);
    col()
        .w_full()
        .gap(8.0)
        .items_center()
        .child(stage)
        .child(words(look, "Press or drag to draw, and again to erase."))
}

/// The tile that stands for all of them, and how another one is chosen.
fn face(editor: &TilesEditor, terrain: &Terrain, look: &Look) -> El {
    let is_picking = editor.is_picking;
    let large = editor.document.set().tile;
    let zoom = FACE / large[0].max(large[1]).max(1) as f32;
    let picture = terrain.face().and_then(|it| tile_picture(editor, it, zoom));
    let picture = el()
        .key("face")
        .role("image")
        .label("The tile that is shown")
        .size(FACE, FACE)
        .radius(5.0)
        .clip_rounded(5.0)
        .fill(look.block)
        .center()
        .children(picture);
    let button = |key: &'static str, name: &'static str, is_on: bool| {
        let it = row()
            .key(key)
            .role("button")
            .label(name)
            .checked(is_on)
            .h(24.0)
            .px(9.0)
            .center()
            .child(text(name).font(SMALL).color(if is_on { look.blue.ink } else { look.ink }));
        look.raise(it, 6.0)
    };
    let choose = button("choose-face", if is_picking { "Cancel" } else { "Choose…" }, is_picking)
        .on_press(|studio: &mut Studio| {
            studio.change_tiles(|it, _, _| it.is_picking = !it.is_picking);
        });
    let back = terrain.shown.is_some().then(|| {
        button("middle-face", "Use the middle", false).on_press(|studio: &mut Studio| {
            studio.change_tiles(|it, _, _| {
                let at = it.terrain;
                it.document.edit("Shown as", |set| set.terrains[at].shown = None);
            });
        })
    });
    let about = if is_picking {
        "Press a tile in the picture."
    } else {
        "The tile at the pointer, and wherever these are chosen."
    };
    let buttons = row().gap(6.0).child(choose).children(back);
    let beside = col().grow(1.0).w(0.0).gap(5.0).child(words(look, about)).child(buttons);
    part(look, "Shown as")
        .child(row().w_full().gap(10.0).items_start().pl(2.0).child(picture).child(beside))
}

/// How large that is seen.
const FACE: f32 = 48.0;

/// The others that a terrain goes on into.
fn joins(all: &[Terrain], at: usize, look: &Look) -> El {
    let taken = &all[at].joins;
    let chip = |it: &Terrain| {
        let (name, is_on) = (it.name.clone(), taken.contains(&it.name));
        let chip = row()
            .key(format!("joins {name}"))
            .role("checkbox")
            .label(name.clone())
            .checked(is_on)
            .h(24.0)
            .px(7.0)
            .gap(6.0)
            .items_center()
            .radius(6.0)
            .child(el().size(9.0, 9.0).radius(3.0).fill(srgb(it.color)))
            .child(text(name.clone()).font(SMALL).color(if is_on { look.ink } else { look.muted }))
            .on_press(move |studio: &mut Studio| {
                let name = name.clone();
                studio.change_tiles(|it, _, _| {
                    let at = it.terrain;
                    it.document.edit("Goes on into", |set| {
                        let joins = &mut set.terrains[at].joins;
                        if joins.contains(&name) {
                            joins.retain(|it| *it != name);
                        } else {
                            joins.push(name);
                        }
                    });
                });
            });
        if is_on { look.raise(chip, 6.0) } else { chip.hover(look.hover) }
    };
    let others = all.iter().enumerate().filter(|it| it.0 != at).map(|it| chip(it.1));
    part(look, "Goes on into")
        .child(words(look, "It has no edge towards these, as a path has none towards its bridge."))
        .child(row().w_full().flex_wrap().gap(3.0).children(others))
}

pub fn terrains(studio: &Studio, editor: &TilesEditor, look: &Look) -> El {
    let set = editor.document.set();
    let entry = |(at, it): (usize, &Terrain)| {
        let (kind, is_taken) = ("terrain", editor.terrain == at);
        let it =
            Named { kind, at, name: &it.name, color: it.color, count: it.tiles.len(), is_taken };
        named(
            studio,
            look,
            &it,
            |it, at| (it.terrain, it.is_picking) = (at, false),
            |set, at, name| set.rename_terrain(at, name),
            |it, at| it.document.delete_terrain(at),
        )
    };
    let terrain = set.terrains.get(editor.terrain);
    let color = terrain.map_or(look.blue.ink, |it| srgb(it.color));
    let (name, how) =
        LAYOUTS.iter().find(|it| it.0 == studio.map_art.layout).map_or(("", ""), |it| (it.1, it.2));
    let begin = if studio.map_art.layout.size().is_some() {
        "Press its first tile in the picture. "
    } else {
        ""
    };
    let list = part(look, "Auto tiles")
        .child(words(look, "Tiles that find their own edges, such as water or a path."))
        .child(col().w_full().gap(1.0).children(set.terrains.iter().enumerate().map(entry)))
        .child(adds(look, "terrain", "New auto tiles", |it| {
            it.terrain = it.document.add_terrain();
            (it.terrain, it.document.set().terrains[it.terrain].name.clone())
        }));
    let layout = part(look, "Layout")
        .child(layouts(studio, color, look))
        .child(line(name, SMALL, look.ink).pl(2.0))
        .child(words(look, format!("{how} {begin}")));
    let all = col().w_full().child(list).child(layout);
    let Some(terrain) = terrain.filter(|it| !it.tiles.is_empty() || it.maker.is_some()) else {
        return all;
    };
    let like = editor.chosen.map(|it| (it, terrain.like(it))).filter(|it| it.1.len() > 1);
    let often = like.map(|(tile, like)| {
        let it = Number {
            key: "tile-often",
            name: "How often it comes up",
            value: terrain.often(tile) as i32,
            range: [1, 100],
            wide: 62.0,
            unit: "×",
        };
        let field = number(studio, look, it, move |studio, value| {
            studio.change_tiles(|it, _, _| {
                let at = it.terrain;
                it.document.edit("How often", |set| {
                    let often = &mut set.terrains[at].often;
                    if value > 1 {
                        often.insert(tile, value as u32);
                    } else {
                        often.remove(&tile);
                    }
                });
            });
        });
        let of: u32 = like.iter().map(|it| terrain.often(*it)).sum();
        let part_of = 100.0 * terrain.often(tile) as f32 / of.max(1) as f32;
        part(look, "Chance")
            .child(
                row()
                    .w_full()
                    .items_center()
                    .child(line(&format!("Tile {tile}"), SMALL, look.soft).pl(2.0).grow(1.0))
                    .child(field),
            )
            .child(words(
                look,
                format!("{} tiles have this shape. It is {part_of:.0} % of them.", like.len()),
            ))
    });
    // It is larger in the preview, if that is seen.
    let is_here = !terrain.tiles.is_empty() && !studio.art.is_previewed;
    let drawn = is_here.then(|| part(look, "Try it").child(tried(editor, INNER, look)));
    all.children(drawn)
        .child(part(look, "Shapes").child(shapes(editor, editor.terrain, terrain, look)))
        .child(face(editor, terrain, look))
        .children(often)
        .children((set.terrains.len() > 1).then(|| joins(&set.terrains, editor.terrain, look)))
}
