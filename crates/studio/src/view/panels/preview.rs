//! The preview: what somebody works on as it is seen in the game, beside where they work. A
//! sprite plays, a tile is beside itself, a map is seen whole, a page is set, and for a program
//! it is what the program names.

use rune::{
    Align, Color, Cursor, Cx, Drag, El, ImageFilter, MagnifyEvent, Phase, Tx, WheelEvent, col, el,
    row, text,
};
use studio_core::Panel;
use studio_core::sprite::Area;

use super::Inside;
use crate::act::Act;
use crate::art::Editor;
use crate::camera::Camera;
use crate::files::Content;
use crate::icons;
use crate::maps::MapEditor;
use crate::parts::line;
use crate::previewing::Ground;
use crate::studio::Studio;
use crate::theme::*;
use crate::tiles::{Mark, TilesEditor};
use crate::view::sprite::act_button;
use crate::view::{auto, document, tiles};

/// What it is seen through.
const STAGE: &str = "preview-stage";
const PAD: f32 = 12.0;
/// How wide a button in the head is.
const BUTTON: f32 = 28.0;

pub fn preview(studio: &Studio, look: &Look, cx: &Cx<Studio>) -> Inside {
    let Some(opened) = studio.opened() else { return Inside::new(el()) };
    let path = opened.file.path.clone();
    match &opened.content {
        Content::Sprite(editor) if editor.sheet.is_some() => tile(studio, editor, &path, look, cx),
        Content::Sprite(editor) => sprite(studio, editor, &path, None, look, cx),
        Content::Map(editor) => map(studio, editor, &path, true, look, cx),
        Content::Tiles(editor) => of_sheet(studio, editor, &path, look, cx),
        Content::Text(editor) if editor.has_page() => {
            let known = editor.known();
            let wide = studio.panel_width(Panel::Preview);
            let page = known.page.as_ref().map(|it| document::beside(it, wide, studio, look));
            Inside::new(el().w_full().h_full().children(page))
        }
        Content::Text(_) => named(studio, look, cx),
        _ => Inside::new(el()),
    }
}

/// Says why there is nothing.
fn nothing(words: &str, look: &Look) -> Inside {
    let words = text(words.to_owned()).font(BODY).color(look.faint).wrap().align(Align::Center);
    Inside::new(col().key("no-preview").w_full().h_full().center().px(24.0).child(words))
}

/// The button that has something else be under what is seen.
fn ground(studio: &Studio, look: &Look) -> El {
    let help = format!("The ground: {}", studio.previewing.ground.name());
    look.icon_button("preview-ground", &icons::CONTRAST, &help, |studio, _| {
        let it = &mut studio.previewing;
        it.ground = it.ground.next();
    })
}

/// Something that is `size` large, on its ground, which can be moved and drawn larger.
fn stage(
    studio: &Studio,
    key: &str,
    size: [i32; 2],
    look: &Look,
    cx: &Cx<Studio>,
    drawn: impl FnOnce(f32) -> Vec<El>,
) -> El {
    let room = cx.layout_size(STAGE).unwrap_or_default();
    studio.previewing.look_at(key, size, |camera| {
        camera.set_room(room);
        let [left, top, across, down] = camera.place();
        let ground = el().absolute(0.0, 0.0).size(across, down);
        let ground = match studio.previewing.ground {
            Ground::Checks => {
                ground.pixels_tile(&look.checks, [16.0, 16.0]).image_filter(ImageFilter::Nearest)
            }
            Ground::Dark => ground.fill(Color::srgb(0x16_16_1a)),
            Ground::Light => ground.fill(Color::srgb(0xf4_f4_f2)),
        };
        let shown = el()
            .key("preview-shown")
            .role("image")
            .label(key.to_owned())
            .absolute(left, top)
            .size(across, down)
            .radius(3.0)
            .clip_rounded(3.0)
            .child(ground)
            .children(drawn(camera.zoom()));
        el().key(STAGE)
            .w_full()
            .grow(1.0)
            .min_h(0.0)
            .clip_rounded(0.0)
            .cursor(if camera.is_held() { Cursor::Grabbing } else { Cursor::Grab })
            .on_drag(pan)
            .on_wheel(wheel)
            .on_magnify(magnify)
            .child(shown)
    })
}

fn pan(studio: &mut Studio, drag: &mut Drag, _: &mut Tx) {
    studio.previewing.change(|camera| crate::view::preview::pull(camera, drag));
}

fn wheel(studio: &mut Studio, wheel: WheelEvent, _: &mut Tx) -> bool {
    studio.previewing.change(|camera| crate::view::preview::turn(camera, wheel)).is_some()
}

fn magnify(studio: &mut Studio, pinch: MagnifyEvent, _: &mut Tx) -> bool {
    studio.previewing.change(|camera| crate::view::preview::pinch(camera, pinch)).is_some()
}

/// What is seen, and how large. The buttons for that are what the page has in the toolbar.
fn foot(studio: &Studio, key: &str, size: [i32; 2], words: El, look: &Look) -> El {
    let zoom = studio.previewing.look_at(key, size, |camera| camera.zoom()) * 100.0;
    let zoom = if zoom < 10.0 { format!("{zoom:.1}%") } else { format!("{zoom:.0}%") };
    let button = |key: &'static str, image, name: &str, act: fn(&mut Camera)| {
        look.icon_button(key, image, name, move |studio, _| _ = studio.previewing.change(act))
    };
    let fit = row()
        .key("preview-fit")
        .role("button")
        .label("Fit the preview")
        .help("Fit")
        .min_w(40.0)
        .h(24.0)
        .center()
        .radius(CONTROL)
        .hover(look.hover)
        .child(text(zoom).font(SMALL).color(look.muted))
        .on_press(|studio: &mut Studio| _ = studio.previewing.change(Camera::fit));
    row()
        .w_full()
        .h(34.0)
        .pl(PAD)
        .pr(4.0)
        .items_center()
        .border_sides([1.0, 0.0, 0.0, 0.0], look.line)
        .child(row().grow(1.0).w(0.0).gap(7.0).items_center().child(words))
        .child(button("preview-further", &icons::MINUS, "Smaller", |it| it.further(None)))
        .child(fit)
        .child(button("preview-closer", &icons::PLUS, "Larger", |it| it.closer(None)))
}

fn whole(stage: El, foot: El) -> El {
    col().key("preview").w_full().h_full().child(stage).child(foot)
}

/// A sprite, which plays the animation that is worked on.
fn sprite(
    studio: &Studio,
    editor: &Editor,
    key: &str,
    title: Option<&str>,
    look: &Look,
    cx: &Cx<Studio>,
) -> Inside {
    let Some((play, pixels)) = &editor.preview else { return Inside::new(el()) };
    let sprite = editor.sprite();
    let size = [sprite.area().w, sprite.area().h];
    let stage = stage(studio, key, size, look, cx, |zoom| {
        let filter = if zoom >= 1.0 { ImageFilter::Nearest } else { ImageFilter::Linear };
        let [across, down] = size.map(|it| it as f32 * zoom);
        vec![el().absolute(0.0, 0.0).size(across, down).pixels(pixels).image_filter(filter)]
    });
    let animation = sprite.animation_at(play.frame).map(|it| &sprite.animations[it]);
    let count = sprite.frames.len();
    let words = match (title, animation) {
        (Some(title), Some(it)) => format!("{title} · {}", it.name),
        (Some(title), None) => title.to_owned(),
        (None, Some(it)) => {
            format!("{}  {}/{}", it.name, play.frame + 1 - it.from, it.to + 1 - it.from)
        }
        (None, None) if count > 1 => format!("Frame {} of {count}", play.frame + 1),
        (None, None) => format!("{} × {}", size[0], size[1]),
    };
    let foot = foot(studio, key, size, line(&words, SMALL, look.soft), look);
    let is_still = studio.art.is_still;
    let still = (count > 1).then(|| {
        let (image, name) =
            if is_still { (&icons::PLAY, "Play") } else { (&icons::PAUSE, "Hold it still") };
        look.icon_button("preview-play", image, name, |studio, _| {
            studio.art.is_still = !studio.art.is_still;
        })
    });
    let buttons: Vec<El> = still.into_iter().chain([ground(studio, look)]).collect();
    Inside { wide: buttons.len() as f32 * BUTTON, buttons, body: whole(stage, foot) }
}

/// The tile that is drawn in: beside itself if it is repeated, and moving.
fn tile(studio: &Studio, editor: &Editor, key: &str, look: &Look, cx: &Cx<Studio>) -> Inside {
    let Some(sheet) = &editor.sheet else { return Inside::new(el()) };
    let all = editor.sprite().area();
    let area = sheet.set.place(sheet.shown(all.w), sheet.set.grid([all.w, all.h])[0]);
    let again = &studio.art.tools.again;
    let times = [again.tiles_across, again.tiles_down].map(|it| if it { 3 } else { 1 });
    let size = [area.w * times[0], area.h * times[1]];
    let stage = stage(studio, key, size, look, cx, |zoom| {
        let one = |[x, y]: [i32; 2]| {
            let picture = el()
                .absolute(-area.x as f32 * zoom, -area.y as f32 * zoom)
                .size(all.w as f32 * zoom, all.h as f32 * zoom)
                .pixels(&editor.pixels)
                .image_filter(ImageFilter::Nearest);
            let [across, down] = [area.w, area.h].map(|it| it as f32 * zoom);
            el().absolute(x as f32 * across, y as f32 * down)
                .size(across, down)
                .clip_rounded(0.0)
                .child(picture)
        };
        Area::new(0, 0, times[0], times[1]).pixels().map(one).collect()
    });
    let words = line(&format!("Tile {}", sheet.number(all.w)), SMALL, look.soft);
    let is_on = again.tiles_across || again.tiles_down;
    let buttons =
        vec![act_button(studio, look, "tile-again", Act::Tiles, is_on), ground(studio, look)];
    let body = whole(stage, foot(studio, key, size, words, look));
    Inside { wide: 2.0 * BUTTON, buttons, body }
}

/// All of a map, with the part of it that the page shows. Pressing somewhere goes there.
fn map(
    studio: &Studio,
    editor: &MapEditor,
    key: &str,
    is_open: bool,
    look: &Look,
    cx: &Cx<Studio>,
) -> Inside {
    let (size, pixels) = (editor.map().pixels(), editor.overview());
    let sight = studio.camera().filter(|it| is_open && !it.is_fitting()).map(Camera::sight);
    let stage = stage(studio, key, size, look, cx, |zoom| {
        let [across, down] = size.map(|it| it as f32 * zoom);
        let filter = if zoom >= 1.0 { ImageFilter::Nearest } else { ImageFilter::Linear };
        let picture =
            el().absolute(0.0, 0.0).size(across, down).pixels(&pixels).image_filter(filter);
        let sight = sight.map(|[x, y, w, h]| {
            let (left, top) = ((x * zoom).max(0.0), (y * zoom).max(0.0));
            let (right, bottom) = (((x + w) * zoom).min(across), ((y + h) * zoom).min(down));
            el().key("sight")
                .absolute(left, top)
                .size((right - left).max(2.0), (bottom - top).max(2.0))
                .radius(2.0)
                .border(1.5, Color::WHITE)
                .shadow(0.0, 3.0, Color::BLACK.alpha(0.7))
        });
        [Some(picture), sight].into_iter().flatten().collect()
    });
    let stage = if is_open {
        stage.cursor(Cursor::Crosshair).on_drag(
            |studio: &mut Studio, drag: &mut Drag, _: &mut Tx| {
                let at = studio.previewing.change(|it| {
                    let ([left, top, ..], zoom) = (it.place(), it.zoom());
                    [(drag.x - left) / zoom, (drag.y - top) / zoom]
                });
                if let Some((at, camera)) = at.zip(studio.camera_mut())
                    && !matches!(drag.phase, Phase::Up)
                    && !camera.is_fitting()
                {
                    camera.look_at(at);
                }
            },
        )
    } else {
        stage
    };
    let [wide, tall] = editor.map().size;
    let words = line(&format!("{wide} × {tall} tiles"), SMALL, look.soft);
    let body = whole(stage, foot(studio, key, size, words, look));
    Inside { wide: BUTTON, buttons: vec![ground(studio, look)], body }
}

/// Of a sheet: a place to try the terrain, or else the tile that is chosen or pointed at.
fn of_sheet(
    studio: &Studio,
    editor: &TilesEditor,
    key: &str,
    look: &Look,
    cx: &Cx<Studio>,
) -> Inside {
    let (set, mark) = (editor.document.set(), studio.map_art.mark);
    if mark == Mark::Terrain {
        let has_some = set.terrains.get(editor.terrain).is_some_and(|it| !it.tiles.is_empty());
        if !has_some {
            return nothing("Mark some tiles of a terrain, and it can be tried out here.", look);
        }
        let wide = studio.panel_width(Panel::Preview) - 2.0 * (PAD + crate::view::EDGE + 1.0);
        let tried = auto::tried(editor, wide.min(420.0), look);
        return Inside::new(super::sheet(Panel::Preview, tried));
    }
    let chosen = editor.chosen.filter(|_| matches!(mark, Mark::Moving | Mark::Values));
    let Some(at) = chosen.or(editor.hovered()) else {
        return nothing("Point at a tile to see it large.", look);
    };
    let times =
        if mark == Mark::Moving && chosen.is_some() { studio.map_art.together } else { [1, 1] };
    let time = editor.since.elapsed().as_millis() as u64;
    let size = [set.tile[0] * times[0], set.tile[1] * times[1]];
    let stage =
        stage(studio, key, size, look, cx, |zoom| tiles::block(editor, at, times, time, zoom));
    let moves = set.moving.get(&at).map(|it| format!(" · {} pictures", it.frames.len()));
    let words = format!("Tile {at}{}", moves.unwrap_or_default());
    let foot = foot(studio, key, size, line(&words, SMALL, look.soft), look);
    Inside { wide: BUTTON, buttons: vec![ground(studio, look)], body: whole(stage, foot) }
}

/// What a program names: the picture or the map of the line that the caret is in, and the others
/// under it.
fn named(studio: &Studio, look: &Look, cx: &Cx<Studio>) -> Inside {
    let Some(beside) = &studio.previewing.beside else { return Inside::new(el()) };
    let path = beside.file.path.as_str();
    let name = beside.file.name();
    let mut inside = match &beside.content {
        Content::Sprite(editor) => sprite(studio, editor, path, Some(name), look, cx),
        Content::Map(editor) => map(studio, editor, path, false, look, cx),
        Content::Picture { pixels, width, height, .. } => {
            let size = [*width as i32, *height as i32];
            let stage = stage(studio, path, size, look, cx, |zoom| {
                let [across, down] = size.map(|it| it as f32 * zoom);
                vec![el().absolute(0.0, 0.0).size(across, down).pixels(pixels)]
            });
            let foot = foot(studio, path, size, line(name, SMALL, look.soft), look);
            let buttons = vec![ground(studio, look)];
            Inside { wide: BUTTON, buttons, body: whole(stage, foot) }
        }
        Content::Nothing(why) => nothing(why, look),
        _ => Inside::new(el()),
    };
    let mut others: Vec<String> = Vec::new();
    for (_, it) in &*studio.named() {
        if !others.contains(it) {
            others.push(it.clone());
        }
    }
    if others.len() > 1 {
        let chip = |to: String| {
            let is_it = to == path;
            let name = to.rsplit('/').next().unwrap_or(&to).to_owned();
            let chip = row()
                .key(format!("named {to}"))
                .role("tab")
                .label(name.clone())
                .checked(is_it)
                .h(22.0)
                .px(8.0)
                .radius(6.0)
                .items_center()
                .child(text(name).font(SMALL).color(if is_it { look.ink } else { look.muted }))
                .on_press(move |studio: &mut Studio| studio.choose_named(to.clone()));
            if is_it { chip.fill(look.select) } else { chip.hover(look.hover) }
        };
        let chips =
            row().w_full().px(6.0).py(6.0).gap(2.0).wrap().children(others.into_iter().map(chip));
        let chips =
            chips.key("named").role("tablist").border_sides([1.0, 0.0, 0.0, 0.0], look.line);
        inside.body = col()
            .w_full()
            .h_full()
            .child(el().w_full().grow(1.0).min_h(0.0).child(inside.body))
            .child(chips);
    }
    let to = beside.file.clone();
    let open =
        look.icon_button("preview-open", &icons::OPEN_OUTSIDE, "Open it", move |studio, _| {
            studio.open_file(&to);
        });
    inside.buttons.insert(0, open);
    inside.wide += BUTTON;
    inside
}
