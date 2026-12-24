//! The page of a sheet: which of its tiles are in the way, which find their own edges, which
//! move, and what else is to be known of them.

use std::time::Duration;

use rune::{
    Color, Cursor, Cx, Drag, El, ImageFilter, LineCap, Phase, PointerButton, PointerEvent,
    ScrollSpec, Shape, Tx, col, el, icon, row, text,
};
use rune_kit::SegmentedControl;
use studio_core::map::TileSet;
use studio_core::sprite::Area;

use super::field::field;
use super::map::{act_button, values};
use super::marks::{over, seen_line};
use super::preview;
use super::sprite::{FIELD, Number, bar, divider, number, srgb};
use crate::camera::Camera;
use crate::commands::Command;
use crate::icons;
use crate::map_act::MapAct;
use crate::parts::line;
use crate::saving::Work;
use crate::studio::Studio;
use crate::theme::*;
use crate::tiles::{Mark, Marking, TilesEditor};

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
    let right = row()
        .key("options-right")
        .items_center()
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
        Mark::Solid => part(look, "In the way")
            .child(words(look, "Press the tiles that nobody can go through, or drag over them. A map asks for it with isSolid()."))
            .child(words(look, match set.solid.len() {
                0 => "None is yet.".to_owned(),
                1 => "One tile is.".to_owned(),
                count => format!("{count} tiles are."),
            })),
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

fn terrains(studio: &Studio, editor: &TilesEditor, look: &Look) -> El {
    let set = editor.document.set();
    let entry = |(at, it): (usize, &studio_core::map::Terrain)| {
        let is_taken = editor.terrain == at;
        let name = field(
            studio,
            look,
            &format!("terrain-name {at}"),
            "Name",
            &it.name,
            move |studio, words| {
                let words = words.to_owned();
                if !words.is_empty() {
                    studio.change_tiles(|it, _, _| {
                        it.document.edit("Rename the terrain", |set| set.terrains[at].name = words);
                    });
                }
            },
        );
        let gone = row()
            .key("terrain-gone")
            .role("button")
            .label("Delete the terrain")
            .help("Delete the terrain")
            .size(20.0, 24.0)
            .center()
            .child(icon(&icons::DELETE, 12.0).color(look.muted))
            .on_press(move |studio: &mut Studio| {
                studio.change_tiles(|it, _, _| it.document.delete_terrain(at));
            });
        row()
            .key(format!("terrain {at}"))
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
                line(&it.name, SMALL, look.soft).grow(1.0)
            })
            .children(is_taken.then_some(gone))
            .on_press(move |studio: &mut Studio| {
                studio.change_tiles(|it, _, _| it.terrain = at);
            })
    };
    let add = row()
        .key("add-terrain")
        .role("button")
        .label("New terrain")
        .h(26.0)
        .px(8.0)
        .gap(6.0)
        .items_center()
        .radius(6.0)
        .hover(look.hover)
        .child(icon(&icons::PLUS, 12.0).color(look.muted))
        .child(text("New terrain").font(SMALL).color(look.soft))
        .on_press(|studio: &mut Studio| {
            studio.change_tiles(|it, _, _| it.terrain = it.document.add_terrain());
        });
    let at = usize::from(studio.map_art.is_by_side);
    let by = SegmentedControl::new(&["Blocks", "Single sides"], Some(at))
        .key("by-side")
        .label("How tiles are marked")
        .on_pick(|studio: &mut Studio, at, _| studio.map_art.is_by_side = at == 1)
        .build(&look.kit);
    let how = if studio.map_art.is_by_side {
        "Press the parts of a tile where it goes on. The middle says that it is one."
    } else {
        "Drag over a whole block, such as 3 × 3 tiles with a border: which sides go on is seen from where each is."
    };
    part(look, "Terrains")
        .child(words(look, "Tiles that find their own edges, such as water or a path."))
        .child(col().w_full().gap(1.0).children(set.terrains.iter().enumerate().map(entry)))
        .child(row().child(add))
        .child(by.w_full())
        .child(words(look, how))
}

/// How large a tile is shown in the column.
const SHOWN: f32 = 72.0;

/// A tile, large.
fn tile(editor: &TilesEditor, tile: u32, look: &Look) -> Option<El> {
    let ([wide, tall], pixels) = editor.picture.as_ref().ok()?;
    let area = editor.area(tile);
    let zoom = SHOWN / area.w.max(area.h).max(1) as f32;
    let picture = el()
        .absolute(-area.x as f32 * zoom, -area.y as f32 * zoom)
        .size(*wide as f32 * zoom, *tall as f32 * zoom)
        .pixels(pixels)
        .image_filter(ImageFilter::Nearest);
    Some(
        el().size(area.w as f32 * zoom, area.h as f32 * zoom)
            .fill(look.block)
            .radius(6.0)
            .clip_rounded(6.0)
            .child(picture),
    )
}

fn moving(studio: &Studio, editor: &TilesEditor, look: &Look) -> El {
    let part = part(look, "Animations").child(words(
        look,
        "Drag over the tiles that one shows after the other. The first is the one to draw with.",
    ));
    let Some(chosen) = editor.chosen else { return part };
    let set = editor.document.set();
    let Some(it) = set.moving.get(&chosen) else {
        return part.children(tile(editor, chosen, look)).child(words(look, "It doesn't move."));
    };
    let now = set.shown(chosen, editor.since.elapsed().as_millis() as u64);
    let time = Number {
        key: "tile-time",
        name: "How long each is seen",
        value: it.time as i32,
        range: [10, 10_000],
        wide: 76.0,
        unit: "ms",
    };
    let time = number(studio, look, time, move |studio, value| {
        studio.change_tiles(|editor, _, _| {
            editor.document.edit("Time of the animation", |set| {
                if let Some(it) = set.moving.get_mut(&chosen) {
                    it.time = value as u32;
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
            studio.change_tiles(|editor, _, _| {
                editor.document.edit("Animation", |set| _ = set.moving.remove(&chosen));
            });
        });
    part.children(tile(editor, now, look))
        .child(
            row()
                .w_full()
                .items_center()
                .child(text("Each for").font(SMALL).color(look.soft).pl(2.0).grow(1.0))
                .child(time),
        )
        .child(words(look, format!("{} tiles, from tile {chosen}.", it.frames.len())))
        .child(row().child(gone))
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
            let all = set.solid.iter().map(|it| place(*it)).filter(in_sight);
            all.fold(marks, |shape, it| shape.rect(it, look.red.ink.alpha(0.42)))
        }
        Mark::Terrain => sides(marks, editor, &place),
        Mark::Moving => {
            for (first, it) in &set.moving {
                let color = look.purple.ink;
                let is_it = editor.chosen == Some(*first);
                for frame in it.frames.iter().filter(|_| is_it) {
                    marks = marks.rect(place(*frame), color.alpha(0.25));
                }
                marks = marks.rect(place(*first), color.alpha(if is_it { 0.35 } else { 0.5 }));
            }
            marks
        }
        Mark::Values => set.values.keys().fold(marks, |shape, it| {
            let [x, y, w, _] = place(*it);
            let side = (w * 0.3).clamp(4.0, 10.0);
            shape.rounded_rect([x + w - side - 2.0, y + 2.0, side, side], side / 2.0, look.blue.ink)
        }),
    };
    if matches!(art.mark, Mark::Moving | Mark::Values)
        && let Some(it) = editor.chosen
    {
        marks = ring(marks, place(it));
    }
    if let Some(Marking::Block { from, .. } | Marking::Moving { from }) = editor.marking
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
                editor.go_over(to);
                editor.release(!drag.cancelled());
            }
            _ => editor.go_over(to),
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
