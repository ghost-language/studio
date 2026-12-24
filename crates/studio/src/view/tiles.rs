//! The page of a sheet: which of its tiles are in the way, which find their own edges, which
//! move, and what else is to be known of them.

use std::time::Duration;

use rune::{
    Color, Cursor, Cx, Drag, El, ImageFilter, LineCap, Phase, PointerButton, PointerEvent,
    ScrollSpec, Shape, Tx, col, el, icon, row, text,
};
use rune_kit::SegmentedControl;
use studio_core::map::{Flag, MOST_CORNERS, Ready, Terrain, TileSet, TileShape};
use studio_core::sprite::{Area, Rgba};

use super::field::field;
use super::map::grip;
use super::map::{act_button, values};
use super::marks::{blocker, over, seen_line};
use super::preview;
use super::sprite::{FIELD, Number, bar, divider, number, srgb};
use crate::camera::Camera;
use crate::commands::Command;
use crate::icons;
use crate::map_act::MapAct;
use crate::maps::MapArt;
use crate::parts::line;
use crate::saving::Work;
use crate::studio::Studio;
use crate::theme::*;
use crate::tiles::{By, Mark, Marking, TilesEditor};

const WIDE: f32 = 204.0;
const PAD: f32 = 10.0;
/// From when on tiles have lines between them.
const GRID_FROM: f32 = 7.0;

pub fn page(
    studio: &Studio,
    editor: &TilesEditor,
    camera: &Camera,
    look: &Look,
    cx: &Cx<Studio>,
) -> El {
    let middle = match &editor.picture {
        Ok(_) => canvas(studio, editor, camera, look, cx),
        Err(why) => {
            let empty = look.empty(&icons::PICTURE, "No picture", why);
            col().key("no-picture").w_full().h_full().center().child(empty)
        }
    };
    col()
        .key("tiles-page")
        .w_full()
        .h_full()
        .children(editor.upkeep().bar.as_ref().map(|it| bar(it, look)))
        .child(options(studio, look))
        .child(
            row()
                .w_full()
                .grow(1.0)
                .min_h(0.0)
                .child(side(studio, editor, look))
                .child(el().key("canvas-room").grow(1.0).w(0.0).h_full().child(middle)),
        )
        .child(status(studio, editor, look))
}

fn options(studio: &Studio, look: &Look) -> El {
    let marks = Mark::ALL.map(|it| it.1);
    let at = Mark::ALL.iter().position(|it| it.0 == studio.map_art.mark);
    let marks = SegmentedControl::new(&marks, at)
        .key("marks")
        .label("What a press on a tile says")
        .fit()
        .on_pick(|studio: &mut Studio, at, _| {
            studio.map_art.mark = Mark::ALL[at].0;
            studio.art.typing = None;
        })
        .build(&look.kit);
    let draw = look.icon_button("draw-tiles", &icons::PENCIL, "Draw on the tiles", |studio, _| {
        studio.draw_tiles();
    });
    let right = row()
        .key("options-right")
        .items_center()
        .child(draw)
        .child(divider(look))
        .child(
            look.icon_button("save", &icons::SAVE, "Save", |studio, _| studio.save_shown())
                .help_keys(Command::Save.keys())
                .disabled(!studio.is_changed()),
        )
        .child(act_button(studio, look, "undo", MapAct::Undo, false))
        .child(act_button(studio, look, "redo", MapAct::Redo, false))
        .child(divider(look))
        .child(act_button(studio, look, "map-grid", MapAct::Grid, studio.map_art.has_grid));
    row()
        .key("options")
        .w_full()
        .h(38.0)
        .pl(8.0)
        .pr(5.0)
        .gap(8.0)
        .items_center()
        .fill(look.page)
        .border_sides([0.0, 0.0, 1.0, 0.0], look.line)
        .child(row().grow(1.0).w(0.0).child(marks))
        .child(right)
}

fn part(look: &Look, name: &str) -> El {
    col()
        .key(name.to_owned())
        .w_full()
        .px(PAD)
        .pt(10.0)
        .pb(PAD)
        .gap(7.0)
        .border_sides([0.0, 0.0, 1.0, 0.0], look.line)
        .child(line(name, HEADING, look.muted).pl(2.0))
}

fn words(look: &Look, words: impl Into<String>) -> El {
    text(words.into()).font(SMALL).color(look.muted).wrap().px(2.0)
}

fn side(studio: &Studio, editor: &TilesEditor, look: &Look) -> El {
    let set = editor.document.set();
    let mark = match studio.map_art.mark {
        Mark::Solid => collision(studio, editor, look),
        Mark::Flags => flags(studio, editor, look),
        Mark::Terrain => terrains(studio, editor, look),
        Mark::Moving => moving(studio, editor, look),
        Mark::Values => of_tile(studio, editor, look),
    };
    col()
        .key("tiles-side")
        .w(WIDE)
        .h_full()
        .fill(look.page)
        .border_sides([0.0, 1.0, 0.0, 0.0], look.line)
        .scroll(ScrollSpec::default())
        .child(mark)
        .child(sizes(studio, set, look))
}

/// How large the tiles are, and what is between them.
fn sizes(studio: &Studio, set: &TileSet, look: &Look) -> El {
    let side = |key: &'static str,
                name: &'static str,
                value: i32,
                least: i32,
                change: fn(&mut TileSet, i32)| {
        let it = Number { key, name, value, range: [least, 1024], wide: 76.0, unit: "px" };
        let field = number(studio, look, it, move |studio, value| {
            studio.change_tiles(|it, _, _| {
                it.document.edit("Size of the tiles", |set| change(set, value));
            });
        });
        row()
            .w_full()
            .items_center()
            .child(text(name).font(SMALL).color(look.soft).pl(2.0).grow(1.0))
            .child(field)
    };
    part(look, "The tiles")
        .child(side("tile-width", "Width", set.tile[0], 1, |set, to| set.tile[0] = to))
        .child(side("tile-height", "Height", set.tile[1], 1, |set, to| set.tile[1] = to))
        .child(side("tile-margin", "Around them", set.margin, 0, |set, to| set.margin = to))
        .child(side("tile-spacing", "Between them", set.spacing, 0, |set, to| set.spacing = to))
}

/// Something with a name and a colour that tiles are marked with.
struct Named<'a> {
    kind: &'static str,
    at: usize,
    name: &'a str,
    color: Rgba,
    count: usize,
    is_taken: bool,
}

fn named(
    studio: &Studio,
    look: &Look,
    it: &Named,
    take: fn(&mut TilesEditor, usize),
    rename: fn(&mut TileSet, usize, String),
    delete: fn(&mut TilesEditor, usize),
) -> El {
    let Named { kind, at, is_taken, .. } = *it;
    let name =
        field(studio, look, &format!("{kind}-name {at}"), "Name", it.name, move |studio, words| {
            let words = words.to_owned();
            if !words.is_empty() {
                studio.change_tiles(|it, _, _| {
                    it.document.edit("Rename", |set| rename(set, at, words));
                });
            }
        });
    let gone = row()
        .key(format!("{kind}-gone"))
        .role("button")
        .label(format!("Delete {}", it.name))
        .help(format!("Delete {}", it.name))
        .size(20.0, 24.0)
        .center()
        .child(icon(&icons::DELETE, 12.0).color(look.muted))
        .on_press(move |studio: &mut Studio| {
            studio.change_tiles(|it, _, _| delete(it, at));
        });
    let count = text(it.count.to_string()).font(SMALL).color(look.faint).px(4.0);
    row()
        .key(format!("{kind} {at}"))
        .role("button")
        .label(format!("Mark {}", it.name))
        .checked(is_taken)
        .w_full()
        .h(32.0)
        .pl(8.0)
        .pr(4.0)
        .gap(7.0)
        .items_center()
        .radius(CONTROL)
        .fill(if is_taken { look.select } else { Color::TRANSPARENT })
        .hover(if is_taken { look.select } else { look.hover })
        .child(el().size(12.0, 12.0).radius(3.5).fill(srgb(it.color)))
        .child(if is_taken {
            row().grow(1.0).w(0.0).child(name)
        } else {
            line(it.name, SMALL, look.soft).grow(1.0)
        })
        .child(if is_taken { gone } else { count })
        .on_press(move |studio: &mut Studio| {
            studio.change_tiles(|it, _, _| take(it, at));
        })
}

/// What adds another of them, whose name can be typed at once. `add` answers which one it is.
fn adds(
    look: &Look,
    kind: &'static str,
    name: &'static str,
    add: fn(&mut TilesEditor) -> (usize, String),
) -> El {
    let button = row()
        .key(format!("add-{kind}"))
        .role("button")
        .label(name)
        .h(26.0)
        .px(8.0)
        .gap(6.0)
        .items_center()
        .radius(6.0)
        .hover(look.hover)
        .child(icon(&icons::PLUS, 12.0).color(look.muted))
        .child(text(name).font(SMALL).color(look.soft))
        .on_press(move |studio: &mut Studio, tx: &mut Tx| {
            let mut added = None;
            studio.change_tiles(|it, _, _| added = Some(add(it)));
            if let Some((at, name)) = added {
                studio.art.begin_typing(&format!("{kind}-name {at}"), &name);
                tx.focus_when_shown("typed-field", true);
            }
        });
    row().child(button)
}

fn flags(studio: &Studio, editor: &TilesEditor, look: &Look) -> El {
    let entry = |(at, it): (usize, &Flag)| {
        let (kind, is_taken) = ("flag", editor.flag == at);
        let it =
            Named { kind, at, name: &it.name, color: it.color, count: it.tiles.len(), is_taken };
        named(
            studio,
            look,
            &it,
            |it, at| it.flag = at,
            |set, at, name| set.flags[at].name = name,
            |it, at| it.document.delete_flag(at),
        )
    };
    let all = &editor.document.set().flags;
    let how = match all.get(editor.flag) {
        Some(it) => format!("In a game: map.hasFlag(\"{}\", x, y)", it.name),
        None => "Press a tile to begin with one.".to_owned(),
    };
    part(look, "Flags")
        .child(words(look, "What a tile is, for the game to ask: water, a ladder, something that hurts. Press tiles or drag over them."))
        .child(col().w_full().gap(1.0).children(all.iter().enumerate().map(entry)))
        .child(adds(look, "flag", "New flag", |it| {
            it.flag = it.document.add_flag();
            (it.flag, it.document.set().flags[it.flag].name.clone())
        }))
        .child(words(look, how))
}

/// How large the tile is whose shape is changed.
const LARGE: f32 = 168.0;
/// The room around it.
const AROUND: f32 = 8.0;

fn collision(studio: &Studio, editor: &TilesEditor, look: &Look) -> El {
    let set = editor.document.set();
    let shape = &studio.map_art.shape;
    let ready = |it: Ready| {
        const SIZE: f32 = 18.0;
        let corners = it.corners(set.tile);
        let is_it = corners == shape.corners;
        let color = if is_it { look.red.ink } else { look.muted };
        let outline = TileShape { corners, is_platform: false }.outline(set.tile);
        let on = |[x, y]: [i32; 2]| {
            [x as f32 / set.tile[0] as f32 * SIZE, y as f32 / set.tile[1] as f32 * SIZE]
        };
        let box_ = vec![[0.5, 0.5], [SIZE - 0.5, 0.5], [SIZE - 0.5, SIZE - 0.5], [0.5, SIZE - 0.5]];
        let drawn = Shape::new()
            .stroke_with(box_, true, 1.0, LineCap::Butt, look.edge)
            .fill(outline.into_iter().map(on).collect::<Vec<_>>(), color);
        el().key(format!("ready {it:?}"))
            .role("radio")
            .label(it.title())
            .help(it.title())
            .checked(is_it)
            .size(30.0, 30.0)
            .center()
            .radius(6.0)
            .fill(if is_it { look.red.back } else { Color::TRANSPARENT })
            .hover(if is_it { look.red.back } else { look.hover })
            .child(el().size(SIZE, SIZE).shape(drawn))
            .on_press(move |studio: &mut Studio| {
                studio.change_tiles(|editor, tools, _| {
                    tools.shape.corners = it.corners(editor.document.set().tile);
                });
            })
    };
    let platform = look.switch(shape.is_platform, "Only from above", |studio| {
        studio.change_tiles(|editor, tools, _| {
            reshape(editor, tools, |it, _| it.is_platform = !it.is_platform);
        });
    });
    let platform = row()
        .w_full()
        .items_center()
        .help("It can be jumped through from below, and stood on")
        .child(text("Only from above").font(SMALL).color(look.soft).pl(2.0).grow(1.0))
        .child(platform.key("platform"));
    let count = match set.solid.len() {
        0 => "No tile is in the way yet.".to_owned(),
        1 => "One tile is in the way.".to_owned(),
        count => format!("{count} tiles are in the way."),
    };
    part(look, "Collision")
        .child(words(
            look,
            "Choose what part of a tile is in the way, and press the tiles or drag over them.",
        ))
        .children(
            Ready::ALL
                .chunks(5)
                .map(|some| row().gap(5.0).children(some.iter().copied().map(ready))),
        )
        .child(large(editor, shape, look))
        .child(words(
            look,
            "Pull the corners. The dots between them make more, and a right click takes one away.",
        ))
        .child(platform)
        .child(words(look, count))
}

/// Changes the shape that tiles get, and the tile that is seen with it if it has that one.
fn reshape(
    editor: &mut TilesEditor,
    tools: &mut MapArt,
    change: impl FnOnce(&mut TileShape, [i32; 2]),
) {
    let is_it = editor.is_shaped(&tools.shape);
    change(&mut tools.shape, editor.document.set().tile);
    if let Some(tile) = editor.chosen.filter(|_| is_it) {
        let shape = &tools.shape;
        if editor.document.is_busy() {
            editor.document.change(|set| set.set_shape(tile, Some(shape)));
        } else {
            editor.document.edit("Collision", |set| set.set_shape(tile, Some(shape)));
        }
    }
}

/// The tile, large, with the shape whose corners are pulled.
fn large(editor: &TilesEditor, shape: &TileShape, look: &Look) -> El {
    let size = editor.document.set().tile;
    let zoom = LARGE / size[0].max(size[1]).max(1) as f32;
    let on = move |[x, y]: [i32; 2]| [x as f32 * zoom, y as f32 * zoom];
    let corners: Vec<_> = shape.outline(size).into_iter().map(on).collect();
    let mut marks = blocker(Shape::new(), corners.clone(), shape.is_platform, look);
    marks = seen_line(marks, corners.clone(), true);
    if corners.len() < MOST_CORNERS {
        for middle in middles(&corners) {
            let dot = |size: f32| [middle[0] - size, middle[1] - size, 2.0 * size, 2.0 * size];
            marks = marks.rounded_rect(dot(3.0), 3.0, Color::BLACK.alpha(0.5)).rounded_rect(
                dot(2.0),
                2.0,
                Color::WHITE,
            );
        }
    }
    marks = corners.iter().fold(marks, |marks, it| grip(marks, *it));
    let picture = editor.chosen.and_then(|it| tile_picture(editor, it, zoom));
    let [wide, tall] = on(size);
    let picture = el()
        .absolute(AROUND, AROUND)
        .size(wide, tall)
        .fill(look.block)
        .children(picture)
        .child(over(marks));
    // Corners at the edge can be taken hold of from outside too.
    let stage = el()
        .key("shape-stage")
        .role("image")
        .label("The part that is in the way")
        .size(wide + 2.0 * AROUND, tall + 2.0 * AROUND)
        .cursor(Cursor::Crosshair)
        .child(picture)
        .pointer_buttons([PointerButton::Secondary])
        .on_drag(move |studio: &mut Studio, drag: &mut Drag, tx: &mut Tx| {
            pull(studio, drag, zoom, tx.button() == PointerButton::Secondary);
        });
    row().w_full().justify_center().child(stage)
}

fn middles(corners: &[[f32; 2]]) -> impl Iterator<Item = [f32; 2]> {
    let next = corners.iter().cycle().skip(1);
    corners.iter().zip(next).map(|(a, b)| [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0])
}

/// The corner that a place is at.
fn nearest(corners: &[[i32; 2]], at: [f32; 2], zoom: f32) -> Option<usize> {
    let far = |it: &[i32; 2]| (it[0] as f32 * zoom - at[0]).hypot(it[1] as f32 * zoom - at[1]);
    let all = corners.iter().map(far).enumerate().filter(|it| it.1 < 11.0);
    all.min_by(|a, b| a.1.total_cmp(&b.1)).map(|it| it.0)
}

/// Pulls a corner of the shape, or makes one between two.
fn pull(studio: &mut Studio, drag: &mut Drag, zoom: f32, is_other: bool) {
    let to = [drag.x - AROUND, drag.y - AROUND];
    let place = to.map(|it| (it / zoom).round() as i32);
    studio.change_tiles(|editor, tools, _| {
        let tile = editor.document.set().tile;
        match drag.phase {
            Phase::Down => {
                editor.document.begin("Collision");
                let corners = tools.shape.outline(tile);
                if is_other {
                    drag.data = -1.0;
                    if let Some(at) = nearest(&corners, to, zoom) {
                        reshape(editor, tools, |it, tile| it.remove_corner(at, tile));
                    }
                    return;
                }
                let on: Vec<_> = corners.iter().map(|it| it.map(|it| it as f32 * zoom)).collect();
                let between = || {
                    let far = |it: [f32; 2]| (it[0] - to[0]).hypot(it[1] - to[1]);
                    middles(&on).position(|it| far(it) < 9.0)
                };
                let at = nearest(&corners, to, zoom).or_else(|| {
                    let after = between()?;
                    let mut is_made = false;
                    reshape(editor, tools, |it, tile| is_made = it.add_corner(after, place, tile));
                    is_made.then_some(after + 1)
                });
                drag.data = at.map_or(-1.0, |it| it as f32);
            }
            Phase::Up => editor.release(!drag.cancelled()),
            _ if drag.data >= 0.0 => {
                let at = drag.data as usize;
                reshape(editor, tools, |it, tile| it.move_corner(at, place, tile));
            }
            _ => {}
        }
    });
}

fn terrains(studio: &Studio, editor: &TilesEditor, look: &Look) -> El {
    let set = editor.document.set();
    let entry = |(at, it): (usize, &Terrain)| {
        let (kind, is_taken) = ("terrain", editor.terrain == at);
        let it =
            Named { kind, at, name: &it.name, color: it.color, count: it.tiles.len(), is_taken };
        named(
            studio,
            look,
            &it,
            |it, at| it.terrain = at,
            |set, at, name| set.terrains[at].name = name,
            |it, at| it.document.delete_terrain(at),
        )
    };
    let names = By::ALL.map(|it| it.1);
    let at = By::ALL.iter().position(|it| it.0 == studio.map_art.by);
    let by = SegmentedControl::new(&names, at)
        .key("by-side")
        .label("How tiles are marked")
        .on_pick(|studio: &mut Studio, at, _| studio.map_art.by = By::ALL[at].0)
        .build(&look.kit);
    let how = match studio.map_art.by {
        By::Block => {
            "Drag over a whole block, such as 3 × 3 tiles with a border: which sides go on is seen from where each is."
        }
        By::Hole => {
            "Drag over 2 × 2 tiles with something else in their middle. They are the inner corners."
        }
        By::Side => "Press the parts of a tile where it goes on. The middle says that it is one.",
    };
    part(look, "Terrains")
        .child(words(look, "Tiles that find their own edges, such as water or a path."))
        .child(col().w_full().gap(1.0).children(set.terrains.iter().enumerate().map(entry)))
        .child(adds(look, "terrain", "New terrain", |it| {
            it.terrain = it.document.add_terrain();
            (it.terrain, it.document.set().terrains[it.terrain].name.clone())
        }))
        .child(by.w_full())
        .child(words(look, how))
}

/// How large a tile is shown in the column.
const SHOWN: f32 = 72.0;

/// A tile, large.
fn tile(editor: &TilesEditor, tile: u32, look: &Look) -> Option<El> {
    let area = editor.area(tile);
    let zoom = SHOWN / area.w.max(area.h).max(1) as f32;
    Some(tile_picture(editor, tile, zoom)?.fill(look.block).radius(6.0).clip_rounded(6.0))
}

fn tile_picture(editor: &TilesEditor, tile: u32, zoom: f32) -> Option<El> {
    let ([wide, tall], pixels) = editor.picture.as_ref().ok()?;
    let area = editor.area(tile);
    let picture = el()
        .absolute(-area.x as f32 * zoom, -area.y as f32 * zoom)
        .size(*wide as f32 * zoom, *tall as f32 * zoom)
        .pixels(pixels)
        .image_filter(ImageFilter::Nearest);
    let size = [area.w, area.h].map(|it| it as f32 * zoom);
    Some(el().size(size[0], size[1]).clip_rounded(0.0).child(picture))
}

fn moving(studio: &Studio, editor: &TilesEditor, look: &Look) -> El {
    let size = studio.map_art.together;
    let side = |at: usize| {
        let it = Number {
            key: ["together-across", "together-down"][at],
            name: ["Tiles across", "Tiles down"][at],
            value: size[at],
            range: [1, 16],
            wide: 52.0,
            unit: "",
        };
        number(studio, look, it, move |studio, value| studio.map_art.together[at] = value)
    };
    let sizes = row()
        .w_full()
        .gap(5.0)
        .items_center()
        .child(text("Size").font(SMALL).color(look.soft).pl(2.0).grow(1.0))
        .child(side(0))
        .child(text("×").font(SMALL).color(look.muted))
        .child(side(1));
    let how = if size == [1, 1] {
        "Drag over the tiles that one shows after the other. The first is the one to draw with."
    } else {
        "Drag from the first picture to the last one. All of their tiles move together, and the first ones are those to draw with."
    };
    let part = part(look, "Animations").child(sizes).child(words(look, how));
    let Some(chosen) = editor.chosen else { return part };
    let set = editor.document.set();
    let time = editor.since.elapsed().as_millis() as u64;
    let shown = together(editor, size, time, look);
    let Some(it) = set.moving.get(&chosen) else {
        return part.children(shown).child(words(look, "It doesn't move."));
    };
    let time = Number {
        key: "tile-time",
        name: "How long each is seen",
        value: it.time as i32,
        range: [10, 10_000],
        wide: 76.0,
        unit: "ms",
    };
    let time = number(studio, look, time, move |studio, value| {
        studio.change_tiles(|editor, tools, _| {
            let tiles = editor.together(tools.together);
            editor.document.edit("Time of the animation", |set| {
                for it in tiles {
                    if let Some(it) = set.moving.get_mut(&it) {
                        it.time = value as u32;
                    }
                }
            });
        });
    });
    let gone = row()
        .key("moving-gone")
        .role("button")
        .label("Stop the animation")
        .h(24.0)
        .px(6.0)
        .gap(5.0)
        .items_center()
        .radius(6.0)
        .hover(look.hover)
        .child(icon(&icons::DELETE, 12.0).color(look.muted))
        .child(text("Take it away").font(SMALL).color(look.soft))
        .on_press(move |studio: &mut Studio| {
            studio.change_tiles(|editor, tools, _| {
                let tiles = editor.together(tools.together);
                editor.document.edit("Animation", |set| {
                    tiles.iter().for_each(|it| _ = set.moving.remove(it));
                });
            });
        });
    part.children(shown)
        .child(
            row()
                .w_full()
                .items_center()
                .child(text("Each for").font(SMALL).color(look.soft).pl(2.0).grow(1.0))
                .child(time),
        )
        .child(words(look, format!("{} pictures, from tile {chosen}.", it.frames.len())))
        .child(row().child(gone))
}

/// The tiles that move together as they are at a time, large.
fn together(editor: &TilesEditor, size: [i32; 2], time: u64, look: &Look) -> Option<El> {
    let set = editor.document.set();
    let chosen = editor.chosen? as i32;
    let columns = editor.grid()[0].max(1);
    let [wide, tall] = set.tile;
    let most = (wide * size[0]).max(tall * size[1]).max(1) as f32;
    let zoom = if size == [1, 1] { SHOWN } else { LARGE * 0.7 } / most;
    // Whole pixels, or there would be seams between the tiles.
    let zoom = if zoom >= 1.0 { zoom.floor() } else { zoom };
    let [across, down] = [wide as f32 * zoom, tall as f32 * zoom];
    let one = |[x, y]: [i32; 2]| {
        let tile = set.shown((chosen + y * columns + x) as u32, time);
        let picture = tile_picture(editor, tile, zoom)?;
        Some(picture.absolute(x as f32 * across, y as f32 * down))
    };
    editor.picture.as_ref().ok()?;
    Some(
        el().size(across * size[0] as f32, down * size[1] as f32)
            .fill(look.block)
            .radius(6.0)
            .clip_rounded(6.0)
            .children(Area::new(0, 0, size[0], size[1]).pixels().filter_map(one)),
    )
}

fn of_tile(studio: &Studio, editor: &TilesEditor, look: &Look) -> El {
    let part = part(look, "Values");
    let Some(chosen) = editor.chosen else {
        return part.child(words(
            look,
            "Press a tile to say more about it, such as how much damage it does. A map answers them with tile.values.",
        ));
    };
    let none = Vec::new();
    let all = editor.document.set().values.get(&chosen).unwrap_or(&none);
    let list = values(studio, look, &format!("tile {chosen}"), all, move |studio, edit| {
        studio.change_tiles(|editor, _, _| {
            editor.document.edit("Values", |set| {
                let all = set.values.entry(chosen).or_default();
                edit(all);
                if all.is_empty() {
                    set.values.remove(&chosen);
                }
            });
        });
    });
    part.children(tile(editor, chosen, look))
        .child(line(&format!("Tile {chosen}"), SMALL, look.soft).pl(2.0))
        .child(list)
}

/// Where something in the picture is on the canvas.
fn on(camera: &Camera, area: Area) -> [f32; 4] {
    let ([left, top, ..], zoom) = (camera.place(), camera.zoom());
    let [x, y, w, h] = [area.x, area.y, area.w, area.h].map(|it| it as f32 * zoom);
    [left + x, top + y, w, h]
}

fn ring(shape: Shape, [x, y, w, h]: [f32; 4]) -> Shape {
    seen_line(shape, vec![[x, y], [x + w, y], [x + w, y + h], [x, y + h]], true)
}

fn canvas(
    studio: &Studio,
    editor: &TilesEditor,
    camera: &Camera,
    look: &Look,
    cx: &Cx<Studio>,
) -> El {
    let ([left, top, across, down], zoom) = (camera.place(), camera.zoom());
    let room = cx.layout_size("stage").unwrap_or_default();
    let (art, set) = (&studio.map_art, editor.document.set());
    let filter = if zoom >= 1.0 { ImageFilter::Nearest } else { ImageFilter::Linear };
    let picture = editor.picture.as_ref().ok().map(|(_, pixels)| {
        el().absolute(left, top).size(across, down).pixels(pixels).image_filter(filter)
    });
    let [columns, rows] = editor.grid();
    let in_sight =
        |[x, y, w, h]: &[f32; 4]| x + w > 0.0 && y + h > 0.0 && *x < room[0] && *y < room[1];
    let tiles = || 0..(columns * rows).max(0) as u32;
    let place = |tile: u32| on(camera, editor.area(tile));
    let mut marks = Shape::new();
    if art.has_grid && set.tile[0].min(set.tile[1]) as f32 * zoom >= GRID_FROM {
        let color = Color::srgb(0x80_80_88).alpha(0.35);
        for [x, y, w, h] in tiles().map(place).filter(in_sight) {
            let corners = vec![[x, y], [x + w, y], [x + w, y + h], [x, y + h]];
            marks = marks.stroke_with(corners, true, 0.5, LineCap::Butt, color);
        }
    }
    marks = match art.mark {
        Mark::Solid => {
            let all = set.solid.iter().map(|it| (*it, place(*it))).filter(|it| in_sight(&it.1));
            all.fold(marks, |marks, (tile, [x, y, ..])| {
                let Some(it) = set.shape(tile) else { return marks };
                let on = |at: [i32; 2]| [x + at[0] as f32 * zoom, y + at[1] as f32 * zoom];
                let corners = it.outline(set.tile).into_iter().map(on).collect();
                blocker(marks, corners, it.is_platform, look)
            })
        }
        Mark::Flags => flagged(marks, editor, zoom, &place),
        Mark::Terrain => sides(marks, editor, &place),
        Mark::Moving => {
            let taken = editor.together(art.together);
            for (first, it) in &set.moving {
                let color = look.purple.ink;
                let is_it = taken.contains(first);
                for frame in it.frames.iter().filter(|_| is_it) {
                    marks = marks.rect(place(*frame), color.alpha(0.25));
                }
                marks = marks.rect(place(*first), color.alpha(if is_it { 0.35 } else { 0.5 }));
            }
            taken
                .iter()
                .fold(None, |all: Option<Area>, it| {
                    let area = editor.area(*it);
                    Some(all.map_or(area, |all| all.with(area)))
                })
                .map_or(marks.clone(), |all| ring(marks, on(camera, all)))
        }
        Mark::Values => set.values.keys().fold(marks, |shape, it| {
            let [x, y, w, _] = place(*it);
            let side = (w * 0.3).clamp(4.0, 10.0);
            shape.rounded_rect([x + w - side - 2.0, y + 2.0, side, side], side / 2.0, look.blue.ink)
        }),
    };
    if matches!(art.mark, Mark::Solid | Mark::Values)
        && let Some(it) = editor.chosen
    {
        marks = ring(marks, place(it));
    }
    if let Some(Marking::Block { from, .. } | Marking::Moving { from, .. }) = editor.marking
        && let Some(at) = editor.hover
    {
        let block = Area::between(from, editor.place(at));
        let [one, other] = [[block.x, block.y], [block.right() - 1, block.bottom() - 1]];
        let area = editor.area(editor.tile(one)).with(editor.area(editor.tile(other)));
        if matches!(editor.marking, Some(Marking::Block { .. })) {
            marks = ring(marks, on(camera, area));
        }
    } else if let Some(tile) = editor.hovered() {
        marks = ring(marks, place(tile));
    }
    let ground = el().absolute(left, top).size(across, down).pixels_tile(&look.checks, [16.0; 2]);
    let cursor = if camera.is_held() {
        Cursor::Grabbing
    } else if studio.art.is_space {
        Cursor::Grab
    } else {
        Cursor::Crosshair
    };
    let stage = el()
        .key("stage")
        .role("image")
        .label("The tiles")
        .w_full()
        .h_full()
        .fill(look.block)
        .clip_rounded(0.0)
        .cursor(cursor)
        .pointer_buttons([PointerButton::Middle, PointerButton::Secondary])
        .on_drag(drag)
        .on_pointer_move_local(|studio: &mut Studio, event: PointerEvent, _: &mut Tx| {
            let at = studio.camera().map(|it| at(it, [event.x, event.y]));
            studio.change_tiles(|it, _, _| it.hover = at);
        })
        .on_hover_change(|studio: &mut Studio, is_over, _| {
            if !is_over {
                studio.change_tiles(|it, _, _| it.hover = None);
            }
        })
        .on_wheel(preview::wheel)
        .on_magnify(preview::magnify)
        .child(ground.image_filter(ImageFilter::Nearest).key("picture"))
        .children(picture)
        .child(over(marks));
    el().key(format!("canvas {}", studio.shown_path())).w_full().h_full().child(stage)
}

fn at(camera: &Camera, [x, y]: [f32; 2]) -> [f32; 2] {
    let ([left, top, ..], zoom) = (camera.place(), camera.zoom());
    [(x - left) / zoom, (y - top) / zoom]
}

/// Marks the tiles with the flag that is taken, and those of the others with a dot.
fn flagged(
    mut shape: Shape,
    editor: &TilesEditor,
    zoom: f32,
    place: &impl Fn(u32) -> [f32; 4],
) -> Shape {
    let set = editor.document.set();
    if let Some(it) = set.flags.get(editor.flag) {
        for tile in &it.tiles {
            shape = shape.rect(place(*tile), srgb(it.color).alpha(0.4));
        }
    }
    let size = (set.tile[0] as f32 * zoom / 7.0).clamp(3.0, 8.0);
    let mut before = std::collections::BTreeMap::new();
    for it in &set.flags {
        for tile in &it.tiles {
            let [x, y, _, h] = place(*tile);
            let at = before.entry(*tile).or_insert(0.0);
            let dot = |more: f32| {
                let side = size + 2.0 * more;
                [x + 3.0 + *at - more, y + h - size - 3.0 - more, side, side]
            };
            shape = shape
                .rounded_rect(dot(1.0), size / 2.0 + 1.0, Color::BLACK.alpha(0.55))
                .rounded_rect(dot(0.0), size / 2.0, srgb(it.color));
            *at += size + 2.0;
        }
    }
    shape
}

/// Marks the tiles of terrains, on the sides that each goes on.
fn sides(mut shape: Shape, editor: &TilesEditor, place: &impl Fn(u32) -> [f32; 4]) -> Shape {
    for (at, terrain) in editor.document.set().terrains.iter().enumerate() {
        let color = srgb(terrain.color).alpha(if at == editor.terrain { 0.62 } else { 0.28 });
        for (tile, sides) in &terrain.tiles {
            let [x, y, w, h] = place(*tile);
            for down in 0..3 {
                for across in 0..3 {
                    let to = [across - 1, down - 1];
                    if to == [0, 0] || sides.has(to) {
                        let (left, top) = (across as f32 * w / 3.0, down as f32 * h / 3.0);
                        shape = shape.rect([x + left, y + top, w / 3.0, h / 3.0], color);
                    }
                }
            }
        }
    }
    shape
}

fn drag(studio: &mut Studio, drag: &mut Drag, tx: &mut Tx) {
    let button = tx.button();
    let is_space = studio.art.is_space;
    let Some(camera) = studio.camera_mut() else { return };
    if matches!(drag.phase, Phase::Down) {
        drag.data = f32::from(u8::from(button == PointerButton::Middle || is_space));
    }
    if drag.data > 0.0 {
        match drag.phase {
            Phase::Down => camera.hold(),
            Phase::Up => {
                camera.pull(if drag.cancelled() { [0.0; 2] } else { [drag.dx, drag.dy] });
                camera.let_go();
            }
            _ => camera.pull([drag.dx, drag.dy]),
        }
        return;
    }
    let to = at(camera, [drag.x, drag.y]);
    studio.change_tiles(|editor, tools, _| {
        editor.hover = Some(to);
        match drag.phase {
            Phase::Down => editor.press(tools, to, button == PointerButton::Secondary),
            Phase::Up => {
                editor.go_over(tools, to);
                editor.release(!drag.cancelled());
            }
            _ => editor.go_over(tools, to),
        }
    });
}

fn status(studio: &Studio, editor: &TilesEditor, look: &Look) -> El {
    let set = editor.document.set();
    let word = |words: String| text(words).font(SMALL).color(look.muted);
    let mut left = row().grow(1.0).w(0.0).gap(12.0).items_center();
    if let Some(note) = &studio.art.note {
        left = left.child(line(note, SMALL, look.red.ink).key("note").role("alert"));
    } else if let Some(tile) = editor.hovered() {
        left = left.child(word(format!("Tile {tile}")));
        if set.solid.contains(&tile) {
            left = left.child(word("In the way".to_owned()));
        }
        left = left.children(set.flags_of(tile).map(|it| word(it.to_owned())));
        let terrain = set.terrain_of(tile).map(|it| set.terrains[it.0].name.clone());
        left = left.children(terrain.map(word));
    }
    let [columns, rows] = editor.grid();
    row()
        .key("status")
        .w_full()
        .h(FIELD)
        .px(12.0)
        .gap(14.0)
        .items_center()
        .fill(look.shell)
        .border_sides([1.0, 0.0, 0.0, 0.0], look.line)
        .child(left)
        .child(word(set.picture.clone()))
        .child(word(format!("{columns} × {rows} tiles")))
}

impl Studio {
    /// Goes on with the tile whose animation is seen.
    pub fn go_on_with_tiles(&self, tx: &mut Tx) -> bool {
        let is_seen = self.map_art.mark == Mark::Moving;
        let Some(editor) = self.tiles().filter(|_| is_seen) else { return false };
        let set = editor.document.set();
        let is_moving = editor.chosen.is_some_and(|it| set.moving.contains_key(&it));
        if is_moving {
            tx.wake_after(Duration::from_millis(50));
        }
        is_moving
    }
}
