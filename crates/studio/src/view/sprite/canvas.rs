//! The canvas: the sprite, and what is drawn over it to work on it.

use std::cell::RefCell;
use std::rc::Rc;

use rune::{
    Color, Cursor, Cx, Drag, El, ImageFilter, LineCap, Phase, Pixels, PointerButton, PointerEvent,
    Shape, Tx, col, el, row,
};
use studio_core::sprite::{Area, Brush, Grip, Lattice, Mask, Rgba, Tip, Tool};

use super::srgb;
use crate::act::Act;
use crate::art::{Editor, touch, touch_of};
use crate::camera::Camera;
use crate::icons;
use crate::studio::Studio;
use crate::theme::*;
use crate::view::marks::{Seen, ants, grid, over, seen_line};
use crate::view::preview;

/// From when on the pixels have lines between them.
const GRID_FROM: f32 = 8.0;
/// How large a grip is that a piece is pulled by.
const GRIP: f32 = 7.0;
/// How large the small window is at most.
const PREVIEW: f32 = 132.0;

/// What a press on the canvas has begun, as it is kept in the drag.
const DRAWS: f32 = 0.0;
const PANS: f32 = 1.0;
const PICKS: f32 = 2.0;
const ZOOMS: f32 = 3.0;

pub fn canvas(
    studio: &Studio,
    editor: &Editor,
    camera: &Camera,
    look: &Look,
    cx: &Cx<Studio>,
) -> El {
    let ([left, top, across, down], zoom) = (camera.place(), camera.zoom());
    let room = cx.layout_size("stage").unwrap_or_default();
    let seen = Seen { left, top, zoom: [zoom, zoom], room };
    let (art, sprite) = (&studio.art, editor.sprite());
    let filter = if zoom >= 1.0 { ImageFilter::Nearest } else { ImageFilter::Linear };
    let picture = |pixels: &Pixels, x: f32, y: f32| {
        el().absolute(x, y).size(across, down).pixels(pixels).image_filter(filter)
    };
    let ground = el()
        .absolute(left, top)
        .size(across, down)
        .pixels_tile(&look.checks, [16.0, 16.0])
        .image_filter(ImageFilter::Nearest);
    let mut stage = el()
        .key("stage")
        .role("image")
        .label("The sprite")
        .w_full()
        .h_full()
        .fill(look.block)
        .clip_rounded(0.0)
        .cursor(cursor(studio, editor, camera))
        .pointer_buttons([PointerButton::Middle, PointerButton::Secondary])
        .on_drag(drag)
        .on_pointer_move_local(hover)
        .on_hover_change(|studio: &mut Studio, is_over, _| {
            if let Some(editor) = studio.sprite_mut().filter(|_| !is_over) {
                editor.hover = None;
            }
        })
        .on_wheel(preview::wheel)
        .on_magnify(preview::magnify);
    // The tiles around it are the same picture.
    let again = &art.tools.again;
    // In a sheet each tile goes on by itself, which is seen in the corner.
    let by_tile = editor.document.lattice().filter(|_| art.tools.is_in_tile);
    let [wide, tall] = [again.tiles_across, again.tiles_down]
        .map(|it| if it && by_tile.is_none() { 1 } else { 0 });
    for (x, y) in (-tall..=tall).flat_map(|y| (-wide..=wide).map(move |x| (x, y))) {
        if (x, y) != (0, 0) {
            let at = [left + x as f32 * across, top + y as f32 * down];
            stage = stage.child(picture(&editor.pixels, at[0], at[1]).group_opacity(0.55, 0.55));
        }
    }
    stage = stage.child(ground.key("picture"));
    if let Some(onion) = &editor.onion {
        stage = stage.child(picture(onion, left, top));
    }
    stage = stage.child(picture(&editor.pixels, left, top));
    let whole = sprite.area();
    if art.has_grid && zoom >= GRID_FROM {
        stage = stage.child(over(grid(seen, whole, zoom >= 16.0)));
    }
    if let Some(lattice) = editor.document.lattice().filter(|_| art.has_grid) {
        stage = stage.child(over(tiles(seen, lattice, whole)));
    }
    let mut marks = Shape::new();
    if let Some((sheet, _)) = editor.sheet.as_ref().zip(by_tile) {
        marks = home(marks, sheet.set.lattice().area(sheet.tile), seen, look);
    }
    if let Some(mask) = editor.document.chosen() {
        marks = ants(marks, mask, seen, art.ants);
    }
    marks = corners(marks, editor, seen);
    marks = held(marks, studio, editor, seen);
    if editor.play.is_none() {
        marks = brush(marks, studio, editor, seen);
    }
    stage = stage.child(over(marks));
    if by_tile.is_none() {
        stage = stage.children(axis(studio, seen, whole, true, look));
        stage = stage.children(axis(studio, seen, whole, false, look));
    }
    el().key(format!("canvas {}", studio.shown_path()))
        .w_full()
        .h_full()
        .child(stage)
        .children(small(editor, look).or_else(|| small_tile(studio, editor, look)))
}

fn cursor(studio: &Studio, editor: &Editor, camera: &Camera) -> Cursor {
    let art = &studio.art;
    match art.tools.tool {
        _ if camera.is_held() => return Cursor::Grabbing,
        _ if art.is_space => return Cursor::Grab,
        Tool::Hand => return Cursor::Grab,
        Tool::Zoom => return Cursor::ZoomIn,
        _ => {}
    }
    let Some(at) = editor.hover else { return Cursor::Crosshair };
    let touch = studio_core::sprite::Touch { at, reach: 7.0 / camera.zoom(), ..Default::default() };
    match editor.document.grip_at(&art.tools, touch) {
        Some(Grip::Inside) => Cursor::Move,
        Some(Grip::Turn) => Cursor::Alias,
        Some(Grip::Side(_, 0)) => Cursor::ResizeEw,
        Some(Grip::Side(0, _)) => Cursor::ResizeNs,
        Some(Grip::Side(x, y)) if x == y => Cursor::ResizeNwse,
        Some(Grip::Side(..)) => Cursor::ResizeNesw,
        None if art.tools.tool == Tool::Move => Cursor::Move,
        None => Cursor::Crosshair,
    }
}

fn hover(studio: &mut Studio, event: PointerEvent, tx: &mut Tx) {
    let mods = tx.mods();
    let Some((editor, art, camera)) = studio.at_work() else { return };
    let touch = touch(camera, [event.x, event.y], mods, art);
    editor.hover = Some(touch.at);
    if editor.document.is_waiting() {
        editor.document.hover(&art.tools, touch);
        editor.refresh(art);
    }
}

fn drag(studio: &mut Studio, drag: &mut Drag, tx: &mut Tx) {
    let (mods, button) = (tx.mods(), tx.button());
    let Some((editor, art, camera)) = studio.at_work() else { return };
    let touch = touch_of(camera, drag, mods, art);
    editor.hover = Some(touch.at);
    if matches!(drag.phase, Phase::Down) {
        art.popup = None;
        art.note = None;
        let tool = art.tools.tool;
        // Alt takes a colour while something is drawn. It has other work where pixels are chosen.
        let is_picking = tool == Tool::Picker
            || mods.alt && (tool.has_brush() || matches!(tool, Tool::Fill | Tool::Gradient));
        drag.data = match tool {
            _ if button == PointerButton::Middle || art.is_space => PANS,
            Tool::Hand => PANS,
            Tool::Zoom => ZOOMS,
            _ if is_picking => PICKS,
            _ => DRAWS,
        };
    }
    let is_back = button == PointerButton::Secondary;
    if drag.data == PANS {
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
    if drag.data == ZOOMS {
        if matches!(drag.phase, Phase::Up) && !drag.cancelled() {
            let at = Some([drag.x, drag.y]);
            if is_back || mods.alt { camera.further(at) } else { camera.closer(at) }
        }
        return;
    }
    if drag.data == PICKS {
        let color = editor.document.color_at(touch.pixel(), art.tools.is_all_layers || mods.alt);
        if color[3] > 0 {
            art.set_color(color, is_back);
        }
        return;
    }
    let touch = studio_core::sprite::Touch { is_other: is_back, ..touch };
    match drag.phase {
        Phase::Down => {
            if editor.play.is_some() {
                editor.play_or_stop();
            }
            let whole = editor.sprite().area();
            if let Some(sheet) = &mut editor.sheet
                && let Some(tile) = sheet.set.lattice().at(touch.pixel(), whole)
            {
                sheet.tile = tile;
            }
            if let Err(why) = editor.document.press(&art.tools, touch) {
                art.note = Some(why);
            }
        }
        Phase::Up if drag.cancelled() => editor.document.cancel(),
        Phase::Up => {
            editor.document.drag(&art.tools, touch);
            editor.document.release(&art.tools);
        }
        _ => editor.document.drag(&art.tools, touch),
    }
    editor.refresh(art);
    if art.tools.tool == Tool::Spray {
        tx.wake_after(std::time::Duration::from_millis(33));
    }
}

/// The corners of a polygon that is being chosen, and the way of the lasso.
fn corners(shape: Shape, editor: &Editor, seen: Seen) -> Shape {
    let Some(corners) = editor.document.corners() else { return shape };
    let middle = |at: &[i32; 2]| seen.at(at.map(|it| it as f32 + 0.5));
    seen_line(shape, corners.iter().map(middle).collect(), false)
}

/// The box that a piece is pulled by.
fn held(mut shape: Shape, studio: &Studio, editor: &Editor, seen: Seen) -> Shape {
    let (document, tool) = (&editor.document, studio.art.tools.tool);
    let is_held = tool == Tool::Move || tool.selects() && !document.is_busy();
    let Some(place) = document.frame_of_chosen().filter(|_| is_held) else { return shape };
    if document.is_waiting() {
        return shape;
    }
    if document.is_lifted() {
        shape = seen_line(shape, place.corners().map(|it| seen.at(it)).to_vec(), true);
    }
    let sides = [(-1, -1), (0, -1), (1, -1), (-1, 0), (1, 0), (-1, 1), (0, 1), (1, 1)];
    for (x, y) in sides {
        let [x, y] = seen.at(place.at([x as f32, y as f32]));
        let square = |size: f32| [x - size / 2.0, y - size / 2.0, size, size];
        shape = shape.rounded_rect(square(GRIP + 2.0), 2.5, Color::BLACK.alpha(0.6)).rounded_rect(
            square(GRIP),
            1.5,
            Color::WHITE,
        );
    }
    shape
}

type Outline = (Brush, Rc<Vec<[[i32; 2]; 2]>>);

thread_local! {
    /// The edges of the brush that was seen last, which is the same for a long time.
    static BRUSH: RefCell<Option<Outline>> = const { RefCell::new(None) };
}

fn edges_of(brush: &Brush) -> Rc<Vec<[[i32; 2]; 2]>> {
    BRUSH.with_borrow_mut(|last| {
        if let Some((it, edges)) = last
            && it == brush
        {
            return Rc::clone(edges);
        }
        let pixels = brush.pixels();
        let area =
            pixels.iter().fold(Area::default(), |area, [x, y]| area.with(Area::new(*x, *y, 1, 1)));
        let all: std::collections::HashSet<[i32; 2]> = pixels.into_iter().collect();
        let edges = Rc::new(Mask::from_fn(area, |at| all.contains(&at)).edges());
        *last = Some((brush.clone(), Rc::clone(&edges)));
        edges
    })
}

/// What the brush would leave where the pointer is.
fn brush(mut shape: Shape, studio: &Studio, editor: &Editor, seen: Seen) -> Shape {
    let tools = &studio.art.tools;
    let is_drawing = tools.tool.has_brush() || matches!(tools.tool, Tool::Fill | Tool::Gradient);
    let Some(at) = editor.hover.filter(|_| is_drawing && !studio.art.is_space) else {
        return shape;
    };
    let [x, y] = at.map(|it| it.floor() as i32);
    let one = Brush::default();
    let brush = if tools.tool.has_brush() { tools.held() } else { &one };
    let color = |at: [i32; 2]| -> Option<Rgba> {
        if tools.tool.has_ink() { brush.color(at).or(Some(tools.front)) } else { None }
    };
    let is_small = brush.size <= 32 || matches!(brush.tip, Tip::Picture(_));
    if is_small && !editor.document.is_busy() {
        for [dx, dy] in brush.pixels() {
            if let Some(color) = color([dx, dy]) {
                let [left, top] = seen.pixel([x + dx, y + dy]);
                shape = shape.rect([left, top, seen.zoom[0], seen.zoom[1]], srgb(color));
            }
        }
    }
    let lines = edges_of(brush);
    let place = |[dx, dy]: [i32; 2]| seen.pixel([x + dx, y + dy]);
    let shadow = Color::BLACK.alpha(0.5);
    for [from, to] in lines.iter() {
        shape = shape.segment(place(*from), place(*to), 2.5, LineCap::Square, shadow);
    }
    for [from, to] in lines.iter() {
        shape = shape.segment(place(*from), place(*to), 1.0, LineCap::Square, Color::WHITE);
    }
    shape
}

/// The line that strokes are mirrored at, with something to pull it by.
fn axis(studio: &Studio, seen: Seen, whole: Area, is_across: bool, look: &Look) -> Option<El> {
    let again = &studio.art.tools.again;
    let sum = if is_across { again.across } else { again.down }?;
    let side = usize::from(!is_across);
    let middle = [0, 1].map(|it| if it == side { (sum + 1) as f32 / 2.0 } else { 0.0 });
    let at = seen.at(middle)[side];
    let most = 2 * [whole.w, whole.h][side] - 2;
    let line = el().fill(look.blue.ink).a11y_hidden();
    let line = if is_across {
        line.absolute(at - 0.5, 0.0).w(1.0).h_full()
    } else {
        line.absolute(0.0, at - 0.5).h(1.0).w_full()
    };
    let grip = row()
        .size(16.0, 16.0)
        .center()
        .child(el().size(12.0, 12.0).radius(6.0).fill(look.blue.ink).border(2.0, Color::WHITE));
    let grip = if is_across {
        grip.absolute(at - 8.0, 4.0).key("mirror-across").cursor(Cursor::ResizeEw)
    } else {
        grip.absolute(4.0, at - 8.0).key("mirror-down").cursor(Cursor::ResizeNs)
    };
    let zoom = seen.zoom[0];
    let grip = grip.label("Where it is mirrored").on_drag(
        move |studio: &mut Studio, drag: &mut Drag, _: &mut Tx| {
            let again = &mut studio.art.tools.again;
            let sum = if is_across { &mut again.across } else { &mut again.down };
            if matches!(drag.phase, Phase::Down) {
                drag.data = sum.unwrap_or_default() as f32;
            }
            let by = if is_across { drag.dx } else { drag.dy };
            // It goes from pixel to pixel and stands between two of them, or in one.
            *sum = Some(((drag.data + 2.0 * by / zoom).round() as i32).clamp(0, most));
        },
    );
    Some(
        el().key(if is_across { "axis-across" } else { "axis-down" })
            .absolute(0.0, 0.0)
            .w_full()
            .h_full()
            .child(line)
            .child(grip),
    )
}

/// The lines between the tiles of a sheet.
fn tiles(seen: Seen, lattice: Lattice, whole: Area) -> Shape {
    let part = seen.part(whole);
    let count = lattice.count([whole.w, whole.h]);
    let step = lattice.step();
    if part.is_empty() || step.iter().any(|it| *it as f32 * seen.zoom[0] < 5.0) {
        return Shape::new();
    }
    let within = |side: usize, from: i32, to: i32| {
        let at = |pixel: i32| (pixel - lattice.margin).div_euclid(step[side]);
        at(from).max(0)..(at(to) + 1).min(count[side])
    };
    let (across, down) = (within(0, part.x, part.right()), within(1, part.y, part.bottom()));
    let mut shape = Shape::new();
    for (x, y) in down.flat_map(|y| across.clone().map(move |x| (x, y))) {
        let corners = corners_of(lattice.area([x, y]), seen);
        for (wide, color) in [(1.5, Color::BLACK.alpha(0.35)), (0.75, Color::WHITE.alpha(0.5))] {
            shape = shape.stroke_with(corners.clone(), true, wide, LineCap::Butt, color);
        }
    }
    shape
}

fn corners_of(area: Area, seen: Seen) -> Vec<[f32; 2]> {
    let (right, bottom) = (area.right(), area.bottom());
    let corners = [[area.x, area.y], [right, area.y], [right, bottom], [area.x, bottom]];
    corners.map(|it| seen.pixel(it)).to_vec()
}

/// The tile that drawing stays in.
fn home(shape: Shape, area: Area, seen: Seen, look: &Look) -> Shape {
    let corners = corners_of(area, seen);
    shape
        .stroke_with(corners.clone(), true, 3.5, LineCap::Square, Color::WHITE.alpha(0.85))
        .stroke_with(corners, true, 2.0, LineCap::Square, look.blue.ink)
}

/// The tile that is drawn in, in the corner: beside itself if it is repeated, and moving.
fn small_tile(studio: &Studio, editor: &Editor, look: &Look) -> Option<El> {
    let sheet = editor.sheet.as_ref().filter(|_| studio.art.is_tile_open)?;
    let whole = editor.sprite().area();
    let tile = sheet.shown(whole.w);
    let columns = sheet.set.grid([whole.w, whole.h])[0];
    let area = sheet.set.place(tile, columns);
    let again = &studio.art.tools.again;
    let times = [again.tiles_across, again.tiles_down].map(|it| if it { 3 } else { 1 });
    let most = (area.w * times[0]).max(area.h * times[1]).max(1) as f32;
    let zoom = PREVIEW / most;
    let zoom = if zoom >= 1.0 { zoom.floor() } else { zoom };
    let [across, down] = [area.w, area.h].map(|it| it as f32 * zoom);
    let one = |x: i32, y: i32| {
        let picture = el()
            .absolute(-area.x as f32 * zoom, -area.y as f32 * zoom)
            .size(whole.w as f32 * zoom, whole.h as f32 * zoom)
            .pixels(&editor.pixels)
            .image_filter(ImageFilter::Nearest);
        el().absolute(x as f32 * across, y as f32 * down)
            .size(across, down)
            .clip_rounded(0.0)
            .child(picture)
    };
    let size = [across * times[0] as f32, down * times[1] as f32];
    let all = (0..times[1]).flat_map(|y| (0..times[0]).map(move |x| (x, y)));
    let ground = el()
        .absolute(0.0, 0.0)
        .size(size[0], size[1])
        .pixels_tile(&look.checks, [16.0, 16.0])
        .image_filter(ImageFilter::Nearest);
    let shown = el()
        .size(size[0], size[1])
        .radius(5.0)
        .clip_rounded(5.0)
        .child(ground)
        .children(all.map(|(x, y)| one(x, y)));
    let name = format!("Tile {}", sheet.number(whole.w));
    Some(in_corner(&name, shown, look))
}

/// The small window in the corner, which plays what is worked on.
fn small(editor: &Editor, look: &Look) -> Option<El> {
    let (_, pixels) = editor.preview.as_ref()?;
    let area = editor.sprite().area();
    let zoom = PREVIEW / area.w.max(area.h) as f32;
    let zoom = if zoom >= 1.0 { zoom.floor() } else { zoom };
    let (across, down) = (area.w as f32 * zoom, area.h as f32 * zoom);
    let filter = if zoom >= 1.0 { ImageFilter::Nearest } else { ImageFilter::Linear };
    let layer = || el().absolute(0.0, 0.0).size(across, down);
    let shown = el()
        .size(across, down)
        .radius(5.0)
        .clip_rounded(5.0)
        .child(layer().pixels_tile(&look.checks, [16.0, 16.0]).image_filter(ImageFilter::Nearest))
        .child(layer().pixels(pixels).image_filter(filter));
    Some(in_corner("Preview", shown, look))
}

fn in_corner(name: &str, shown: El, look: &Look) -> El {
    let close = look.icon_button("close-small", &icons::CLOSE, "Hide the preview", |studio, tx| {
        Act::Preview.run(studio, tx);
    });
    let name = rune::text(name.to_owned()).font(HEADING).color(look.muted);
    let head = row().w_full().h(26.0).pl(6.0).items_center().child(name);
    let head = head.child(el().grow(1.0)).child(close);
    let card = col().key("small").padding(5.0).child(head).child(shown);
    look.raise(card, CARD).pin(None, Some(10.0), Some(10.0), None)
}
