//! The tiles, under the map. A drag over them takes a block of them.

use rune::{
    Color, Cursor, Drag, El, ImageFilter, LineCap, MagnifyEvent, Phase, Shape, Tx, col, el, icon,
    row, text,
};
use studio_core::map::{Cell, MapTool, Sheet, Stamp};
use studio_core::sprite::{Area, Mask};

use super::layers::of_object;
use super::{act_button, popup_menu, swatch, tile_items};
use crate::icons;
use crate::map_act::MapAct;
use crate::maps::{MapEditor, MapPopup};
use crate::parts::line;
use crate::studio::Studio;
use crate::theme::*;
use crate::view::marks::{Seen, blocker, grid, over};
use crate::view::sprite::{divider, drop_down, srgb};

/// How tall the band with the buttons is.
const HEAD: f32 = 34.0;
/// How tall it is at least, and how far the tiles are from its edge.
const LEAST: f32 = 110.0;
const PAD: f32 = 10.0;
/// How large they can be drawn.
const ZOOMS: [f32; 7] = [0.5, 1.0, 1.5, 2.0, 3.0, 4.0, 6.0];

pub fn sheet(
    studio: &Studio,
    editor: &MapEditor,
    look: &Look,
    most: f32,
    layer: &mut Vec<El>,
) -> El {
    let body = match editor.sheet() {
        Some((path, Ok(sheet))) => tiles(studio, editor, path, sheet, look),
        Some((_, Err(why))) => empty("The tiles can't be shown", why, look),
        None if editor.map().layers.is_empty() => empty(
            "No layer yet",
            "Add one for tiles or for objects with the plus above them.",
            look,
        ),
        None => {
            empty("No tiles on this layer", "Choose a layer with tiles to draw with them.", look)
        }
    };
    let objects = editor.document.at_layer().filter(|it| !it.has_tiles());
    let body = match (objects, editor.document.at_object()) {
        (None, _) => body,
        (_, Some(it)) => of_object(studio, look, it),
        (Some(_), None) => empty(
            "No object is chosen",
            "Click one on the map, or take the object tool and drag to make one.",
            look,
        ),
    };
    col()
        .key("tiles-dock")
        .w_full()
        .h(studio.map_art.tall.clamp(LEAST, most.max(LEAST)))
        .fill(look.page)
        .border_sides([1.0, 0.0, 0.0, 0.0], look.line)
        .child(head(studio, editor, look, layer))
        .child(body)
        .child(edge(most))
}

fn empty(title: &str, more: &str, look: &Look) -> El {
    col()
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .center()
        .gap(3.0)
        .child(text(title.to_owned()).font(HEADING).color(look.soft))
        .child(text(more.to_owned()).font(SMALL).color(look.muted))
}

/// Its upper edge, which makes it taller.
fn edge(most: f32) -> El {
    el().key("tiles-edge")
        .pin(Some(0.0), Some(-3.0), Some(0.0), None)
        .h(6.0)
        .cursor(Cursor::ResizeNs)
        .hit()
        .on_drag(move |studio: &mut Studio, drag: &mut Drag, _: &mut Tx| {
            let tall = &mut studio.map_art.tall;
            if matches!(drag.phase, Phase::Down) {
                drag.data = *tall;
            }
            *tall = (drag.data - drag.dy).clamp(LEAST, most.max(LEAST));
        })
}

fn head(studio: &Studio, editor: &MapEditor, look: &Look, layer: &mut Vec<El>) -> El {
    let mut left = row().gap(6.0).items_center().grow(1.0).w(0.0).scroll_x();
    let close = look.icon_button("tiles-close", &icons::CLOSE, "Hide this", |studio, tx| {
        MapAct::Tiles.run(studio, tx);
    });
    let band = row()
        .w_full()
        .h(HEAD)
        .px(6.0)
        .gap(6.0)
        .items_center()
        .fill(look.shell)
        .border_sides([0.0, 0.0, 1.0, 0.0], look.line);
    if editor.document.at_layer().is_some_and(|it| !it.has_tiles()) {
        let name = text("Object").font(HEADING).color(look.muted).pl(4.0).grow(1.0);
        return band
            .child(name)
            .child(act_button(studio, look, "copy-object", MapAct::CopyObject, false))
            .child(act_button(studio, look, "delete-object", MapAct::Delete, false))
            .child(divider(look))
            .child(close);
    }
    left = left.child(text("Tiles").font(HEADING).color(look.muted).pl(4.0).pr(2.0));
    if let Some((path, sheet)) = editor.sheet() {
        let name = path.rsplit_once('/').map_or(path, |it| it.1);
        let trigger = drop_down(look, name, "Where the layer has its tiles from").key("sheet");
        let menu = popup_menu(studio, "sheet-menu", MapPopup::Sheet, trigger).min_width(200.0);
        let menu = tile_items(studio, menu, Studio::change_sheet);
        left = left.child(menu.build(&look.kit, layer));
        if let Ok(sheet) = sheet {
            left = left.children(terrains(studio, editor, sheet, look));
        }
    }
    let zoom = studio.map_art.zoom;
    let step = |is_in: bool| {
        move |studio: &mut Studio, _: &mut Tx| {
            let zoom = studio.map_art.zoom;
            let next = if is_in {
                ZOOMS.iter().find(|it| **it > zoom + 0.01)
            } else {
                ZOOMS.iter().rev().find(|it| **it < zoom - 0.01)
            };
            studio.map_art.zoom = next.copied().unwrap_or(zoom);
        }
    };
    let right = row()
        .items_center()
        .child(act_button(studio, look, "open-tiles", MapAct::OpenTiles, false))
        .child(divider(look))
        .child(
            look.icon_button("tiles-out", &icons::MINUS, "Smaller tiles", step(false))
                .disabled(zoom <= ZOOMS[0]),
        )
        .child(
            row()
                .w(40.0)
                .center()
                .child(text(format!("{:.0}%", zoom * 100.0)).font(SMALL).color(look.muted)),
        )
        .child(
            look.icon_button("tiles-in", &icons::PLUS, "Larger tiles", step(true))
                .disabled(zoom >= ZOOMS[ZOOMS.len() - 1]),
        )
        .child(divider(look))
        .child(close);
    band.child(left).child(right)
}

/// What finds its own edges, to be drawn with.
fn terrains(studio: &Studio, editor: &MapEditor, sheet: &Sheet, look: &Look) -> Option<El> {
    let all = &sheet.set.terrains;
    let chip = |(at, it): (usize, &studio_core::map::Terrain)| {
        let is_taken = studio.map_art.tools.terrain == Some(at);
        // The tile that is seen the most of it: one that goes on to every side.
        let tile = it.tiles.iter().max_by_key(|it| it.1.count()).map(|it| *it.0);
        let shown = tile.and_then(|it| swatch(editor, &Stamp::one(Cell::new(it)), look, 16.0));
        let spot = shown.unwrap_or_else(|| el().size(10.0, 10.0).radius(3.0).fill(srgb(it.color)));
        let chip = row()
            .key(format!("terrain {at}"))
            .role("button")
            .label(format!("Draw with {}", it.name))
            .help(format!("Draw with {}: it finds its own edges", it.name))
            .checked(is_taken)
            .h(24.0)
            .px(6.0)
            .gap(5.0)
            .items_center()
            .radius(6.0)
            .child(spot)
            .child(text(it.name.clone()).font(SMALL).color(if is_taken {
                look.ink
            } else {
                look.soft
            }))
            .on_press(move |studio: &mut Studio| {
                let tools = &mut studio.map_art.tools;
                tools.terrain = (tools.terrain != Some(at)).then_some(at);
                if !tools.tool.draws() || tools.tool == MapTool::Eraser {
                    studio.take_map_tool(MapTool::Stamp);
                }
            });
        if is_taken { look.raise(chip, 6.0) } else { chip.hover(look.hover) }
    };
    (!all.is_empty()).then(|| {
        row()
            .key("terrains")
            .items_center()
            .gap(2.0)
            .child(divider(look))
            .children(all.iter().enumerate().map(chip))
    })
}

fn tiles(studio: &Studio, editor: &MapEditor, path: &str, sheet: &Sheet, look: &Look) -> El {
    let (art, set) = (&studio.map_art, &sheet.set);
    let zoom = art.zoom;
    let [wide, tall] = [sheet.picture.width(), sheet.picture.height()].map(|it| it as f32 * zoom);
    let filter = if zoom >= 1.0 { ImageFilter::Nearest } else { ImageFilter::Linear };
    let columns = sheet.grid();
    let step = [set.tile[0] + set.spacing, set.tile[1] + set.spacing].map(|it| it as f32 * zoom);
    let margin = set.margin as f32 * zoom;
    let seen = Seen { left: margin, top: margin, zoom: step, room: [wide, tall] };
    let mut picture =
        el().key(format!("sheet {path}"))
            .role("image")
            .label("The tiles")
            .size(wide, tall)
            .fill(look.block)
            .cursor(Cursor::Crosshair)
            .children(editor.pictures.get(path).map(|it| {
                el().absolute(0.0, 0.0).size(wide, tall).pixels(it).image_filter(filter)
            }));
    if art.shows_solid {
        let marks = set.solid.iter().fold(Shape::new(), |shape, tile| {
            let place = set.place(*tile, columns[0]);
            let Some(it) = set.shape(*tile) else { return shape };
            let on = |[x, y]: [i32; 2]| [place.x + x, place.y + y].map(|it| it as f32 * zoom);
            blocker(shape, it.outline(set.tile).into_iter().map(on).collect(), it.is_platform, look)
        });
        picture = picture.child(over(marks));
    }
    if set.spacing == 0 && step[0] >= 8.0 {
        picture = picture.child(over(grid(seen, Area::new(0, 0, columns[0], columns[1]), false)));
    }
    let chosen = &art.tools.stamp;
    let is_in = |[x, y]: [i32; 2]| {
        let tile = (y * columns[0] + x) as u32;
        chosen.cells.iter().any(|it| it.tile() == Some(tile))
    };
    let has_stamp = art.tools.terrain.is_none() && chosen.cells.len() <= 1024;
    if has_stamp && !chosen.is_empty() {
        // Only the rows that something is in have to be looked at.
        let places = chosen.cells.iter().filter_map(|it| it.tile()).map(|it| {
            Area::new(it as i32 % columns[0].max(1), it as i32 / columns[0].max(1), 1, 1)
        });
        let area = places.reduce(Area::with).unwrap_or_default();
        let edges = Mask::from_fn(area, is_in).edges();
        let mut marks = Shape::new();
        for [from, to] in &edges {
            let (from, to) = (seen.pixel(*from), seen.pixel(*to));
            marks = marks.segment(from, to, 4.0, LineCap::Square, Color::BLACK.alpha(0.55));
        }
        for [from, to] in &edges {
            let (from, to) = (seen.pixel(*from), seen.pixel(*to));
            marks = marks.segment(from, to, 2.0, LineCap::Square, look.blue.ink);
        }
        picture = picture.child(over(marks));
    }
    let place = move |[x, y]: [f32; 2]| {
        let part = |at: f32, side: usize| {
            (((at - margin) / step[side]).floor() as i32).clamp(0, (columns[side] - 1).max(0))
        };
        [part(x, 0), part(y, 1)]
    };
    let picture = picture.on_drag(move |studio: &mut Studio, drag: &mut Drag, _: &mut Tx| {
        if columns[0] == 0 || columns[1] == 0 {
            return;
        }
        let to = place([drag.x, drag.y]);
        let from = place([drag.x - drag.dx, drag.y - drag.dy]);
        let area = Area::between(from, to);
        let cells = area.pixels().map(|[x, y]| Cell::new((y * columns[0] + x) as u32)).collect();
        let tools = &mut studio.map_art.tools;
        (tools.stamp, tools.terrain) = (Stamp { w: area.w, h: area.h, cells }, None);
        if matches!(drag.phase, Phase::Down)
            && matches!(
                tools.tool,
                MapTool::Eraser
                    | MapTool::Pick
                    | MapTool::Select
                    | MapTool::Hand
                    | MapTool::Zoom
                    | MapTool::Object
            )
        {
            studio.take_map_tool(MapTool::Stamp);
        }
    });
    let none = (columns[0] == 0 || columns[1] == 0).then(|| {
        row().gap(6.0).items_center().child(icon(&icons::HELP, 12.0).color(look.red.ink)).child(
            line(
                "The picture is smaller than a tile. Edit the tiles to say how large they are.",
                SMALL,
                look.muted,
            ),
        )
    });
    el().key("tiles-scroll")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .scroll_xy()
        .on_magnify(|studio: &mut Studio, pinch: MagnifyEvent, _: &mut Tx| {
            let zoom = &mut studio.map_art.zoom;
            *zoom = (*zoom * (1.0 + pinch.delta)).clamp(ZOOMS[0], ZOOMS[ZOOMS.len() - 1]);
            true
        })
        .child(col().padding(PAD).gap(8.0).children(none).child(picture))
}

impl Studio {
    /// Takes the tiles of the layer from another sheet, or from a picture.
    fn change_sheet(&mut self, path: &str) {
        self.map_art.popup = None;
        let tile = self.map().map_or([16, 16], |it| it.map().tile);
        let folder = self.opened().map(|it| it.file.folder().to_owned()).unwrap_or_default();
        let path = match self.sheet_for(path, tile) {
            Ok(path) => studio_core::map::path_from(&folder, &path),
            Err(why) => return self.art.note = Some(why),
        };
        self.change_map(|it| {
            let at = it.editor.document.layer();
            it.editor.document.edit_layer("Tiles", at, |layer| {
                if let studio_core::map::Content::Tiles { tiles, .. } = &mut layer.content {
                    *tiles = path;
                }
            });
        });
    }
}
