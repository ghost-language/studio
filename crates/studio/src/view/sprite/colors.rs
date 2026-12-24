//! The colours, to the left of the canvas: the palette, and what is drawn with.

use rune::{El, ImageFilter, PointerButton, ScrollSpec, Tx, col, el, row, text};
use rune_kit::{ColorPicker, Hsv, MenuItem, Slider, TextInput};
use studio_core::sprite::palette::{self, Order};
use studio_core::sprite::{Rgba, color, hex};

use super::{act_button, popup_menu, srgb};
use crate::act::Act;
use crate::art::{Editor, Popup};
use crate::icons;
use crate::studio::Studio;
use crate::theme::*;

/// How wide the colours are, and what is beside them.
pub const WIDE: f32 = 168.0;
const PAD: f32 = 10.0;
/// How many colours are beside each other.
const ACROSS: usize = 8;

pub fn colors(studio: &Studio, editor: &Editor, look: &Look, layer: &mut Vec<El>) -> El {
    let all = editor.colors();
    let side = (WIDE - 1.0 - 2.0 * PAD) / ACROSS as f32;
    let front = studio.art.tools.front;
    let mut rows = col().key("palette-rows").w_full();
    for (row_at, part) in all.chunks(ACROSS).enumerate() {
        let swatch = |(at, color): (usize, &Rgba)| {
            let at = row_at * ACROSS + at;
            swatch(studio, look, at, *color, front == *color, side)
        };
        rows = rows.child(row().children(part.iter().enumerate().map(swatch)));
    }
    let head = row()
        .w_full()
        .h(32.0)
        .pl(PAD + 1.0)
        .pr(4.0)
        .items_center()
        .child(text("Palette").font(HEADING).color(look.muted))
        .child(el().grow(1.0))
        .child(
            look.icon_button("add-color", &icons::PLUS, "Add the colour", |studio, _| {
                let color = studio.art.tools.front;
                studio.change_sprite(|editor, _| {
                    editor.document.edit("Palette", |sprite| {
                        if !sprite.palette.contains(&color) {
                            sprite.palette.push(color);
                        }
                    });
                });
            })
            .disabled(all.contains(&front)),
        )
        .child(menu(studio, look, layer));
    col()
        .key("colors")
        .w(WIDE)
        .h_full()
        .fill(look.shell)
        .border_sides([0.0, 1.0, 0.0, 0.0], look.line)
        .child(head)
        .child(
            el().key("palette")
                .w_full()
                .grow(1.0)
                .min_h(40.0)
                .px(PAD)
                .scroll(ScrollSpec::default())
                .child(rows.pb(8.0)),
        )
        .children(tile(studio, editor, look))
        .child(chosen(studio, look))
}

/// The tile that is drawn in: beside itself if it is repeated, and moving.
fn tile(studio: &Studio, editor: &Editor, look: &Look) -> Option<El> {
    let sheet = editor.sheet.as_ref().filter(|_| studio.art.is_tile_open)?;
    let whole = editor.sprite().area();
    let tile = sheet.shown(whole.w);
    let columns = sheet.set.grid([whole.w, whole.h])[0];
    let area = sheet.set.place(tile, columns);
    let again = &studio.art.tools.again;
    let times = [again.tiles_across, again.tiles_down].map(|it| if it { 3 } else { 1 });
    let most = (area.w * times[0]).max(area.h * times[1]).max(1) as f32;
    let zoom = (WIDE - 1.0 - 2.0 * PAD) / most;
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
    let close = look.icon_button("close-tile", &icons::CLOSE, "Hide the tile", |studio, tx| {
        Act::Preview.run(studio, tx);
    });
    let is_on = again.tiles_across || again.tiles_down;
    let head = row()
        .w_full()
        .h(32.0)
        .pl(PAD + 1.0)
        .pr(4.0)
        .items_center()
        .child(text(name).font(HEADING).color(look.muted))
        .child(el().grow(1.0))
        .child(act_button(studio, look, "tile-again", Act::Tiles, is_on))
        .child(close);
    let shown = row().key("small").w_full().justify_center().child(shown);
    let all = col().w_full().pb(8.0).border_sides([1.0, 0.0, 0.0, 0.0], look.line);
    Some(all.child(head).child(shown))
}

fn swatch(studio: &Studio, look: &Look, at: usize, it: Rgba, is_front: bool, side: f32) -> El {
    let is_marked = studio.art.marked.contains(&at);
    let is_back = studio.art.tools.back == it;
    let mut inside = el().w_full().h_full().radius(3.0).fill(srgb(it));
    if is_front || is_marked {
        inside = inside.border(2.0, if is_front { look.ink } else { look.blue.ink });
    } else if is_back {
        inside = inside.border(1.0, look.ink);
    }
    el().key(format!("color {at}"))
        .role("button")
        .label(hex(it))
        .help(format!("{}\nRight-click for the other colour, Shift-click to mark.", hex(it)))
        .size(side, side)
        .padding(1.0)
        .child(inside)
        .pointer_buttons([PointerButton::Secondary])
        .on_press(move |studio: &mut Studio, tx: &mut Tx| {
            let (is_back, is_shifted) = (tx.button() == PointerButton::Secondary, tx.mods().shift);
            let art = &mut studio.art;
            if is_shifted {
                // The colours between two that are marked are what shading goes through.
                let from = art.marked.first().copied().unwrap_or(at);
                art.marked = if from <= at { (from..=at).collect() } else { (at..=from).collect() };
            } else {
                art.marked = vec![at];
                art.set_color(it, is_back);
            }
            studio.shade_with_marked();
            studio.ask_with_color();
        })
}

fn menu(studio: &Studio, look: &Look, layer: &mut Vec<El>) -> El {
    let trigger = look.icon_button("palette-menu-button", &icons::MORE, "Palettes", |_, _| {});
    let mut menu = popup_menu(studio, "palette-menu", Popup::Palette, trigger).min_width(210.0);
    for (at, (name, author, _)) in palette::PRESETS.iter().enumerate() {
        let item = MenuItem::new(*name).on_select(move |studio: &mut Studio| {
            studio.set_palette(palette::preset(at));
        });
        menu = menu.item(if author.is_empty() { item } else { item.badge(*author) });
    }
    let sort = |name: &str, order: Order| {
        MenuItem::new(name).on_select(move |studio: &mut Studio| {
            studio.change_sprite(|editor, art| {
                art.marked.clear();
                editor.document.edit("Palette", |sprite| palette::sort(&mut sprite.palette, order));
            });
        })
    };
    let act = |name: &str, act: fn(&mut Studio, &mut Tx)| MenuItem::new(name).on_select_tx(act);
    menu.separator()
        .item(sort("Sort by hue", Order::Hue))
        .item(sort("Sort by brightness", Order::Light))
        .item(sort("Reverse", Order::Reverse))
        .separator()
        .item(super::act_item(studio, Act::Colors))
        .item(act("Use its colours only", |studio, _| studio.snap_to_palette()))
        .item(act("Take out what is marked", |studio, _| studio.remove_marked()))
        .separator()
        .item(act("Open a palette…", Studio::open_palette))
        .item(act("Save the palette…", Studio::save_palette))
        .build(&look.kit, layer)
}

/// What is drawn with: how it is picked, and both colours.
fn chosen(studio: &Studio, look: &Look) -> El {
    let art = &studio.art;
    let (front, back) = (art.tools.front, art.tools.back);
    let wide = WIDE - 1.0 - 2.0 * PAD;
    let picker = ColorPicker::new(art.picked)
        .size(wide, 92.0)
        .on_change(|studio: &mut Studio, picked: Hsv, _: &mut Tx| {
            let [r, g, b] = picked.to_srgb8();
            studio.art.picked = picked;
            studio.art.set_color([r, g, b, studio.art.tools.front[3].max(1)], false);
            studio.ask_with_color();
        })
        .build(&look.kit)
        .key("picker")
        .label("The colour that is drawn with");
    let alpha = Slider::new("alpha", f32::from(front[3]))
        .range(0.0..=255.0)
        .step(1.0)
        .label("How solid it is")
        .hide_label()
        .fill()
        .on_change(|studio: &mut Studio, value, _| studio.art.tools.front[3] = value as u8)
        .build(&look.kit);
    let button = |color: Rgba, is_back: bool| {
        let name = if is_back { "The right button draws with it" } else { "It is drawn with" };
        el().key(if is_back { "back" } else { "front" })
            .role("button")
            .label(name)
            .help(name)
            .size(26.0, 26.0)
            .radius(6.0)
            .clip_rounded(6.0)
            .pixels_tile(&look.checks, [10.0, 10.0])
            .image_filter(ImageFilter::Nearest)
            .border(2.0, look.shell)
            .child(el().w_full().h_full().radius(4.0).fill(srgb(color)).border(1.0, look.edge))
            .on_press(|studio: &mut Studio| studio.art.swap_colors())
    };
    let both = el()
        .size(40.0, 40.0)
        .child(button(back, true).absolute(14.0, 14.0))
        .child(button(front, false).absolute(0.0, 0.0));
    let typed = match art.typing.as_deref() {
        Some("hex") => TextInput::new(&art.words)
            .label("Its code")
            .text_style(SMALL)
            .height(22.0)
            .width(Some(78.0))
            .on_edit(|studio: &mut Studio| &mut studio.art.words)
            .on_change(|studio: &mut Studio, _: &mut Tx| {
                if let Some(color) = color(studio.art.words.text.trim()) {
                    studio.art.set_color(color, false);
                    studio.ask_with_color();
                }
            })
            .on_key_preview(|studio: &mut Studio, key, _: &mut Tx| {
                let is_done = matches!(key.key, rune::Key::Enter | rune::Key::Escape);
                if is_done {
                    studio.art.typing = None;
                }
                is_done
            })
            .build(&look.kit)
            .key("hex-field"),
        _ => row()
            .key("hex")
            .role("button")
            .label("Type its code")
            .help("Type its code")
            .w(78.0)
            .h(22.0)
            .px(6.0)
            .items_center()
            .radius(6.0)
            .border(1.0, look.line)
            .hover(look.hover)
            .child(text(hex(front)).font(SMALL).color(look.soft))
            .on_press(|studio: &mut Studio, tx: &mut Tx| {
                let words = hex(studio.art.tools.front);
                studio.art.begin_typing("hex", &words);
                tx.focus_when_shown("hex-field", false);
            }),
    };
    col()
        .key("chosen")
        .w_full()
        .px(PAD)
        .pt(10.0)
        .pb(10.0)
        .gap(8.0)
        .border_sides([1.0, 0.0, 0.0, 0.0], look.line)
        .child(picker)
        .child(alpha.key("alpha"))
        .child(
            row()
                .w_full()
                .gap(8.0)
                .items_center()
                .child(both)
                .child(col().gap(3.0).child(typed))
                .child(el().grow(1.0)),
        )
}
