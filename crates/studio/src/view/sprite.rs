//! The editor for sprites. What is set about a tool is over the canvas, the colours are to its
//! left, the tools to its right, and the layers and frames under it.

mod asking;
mod canvas;
mod colors;
mod options;
mod strip;
mod timeline;

use rune::{Color, Cx, El, Icon, Tx, col, el, icon, row, text};
use rune_kit::{Menu, MenuItem, NumberField, NumberFieldState, ScrubPhase};
use studio_core::sprite::Rgba;

use crate::act::Act;
use crate::art::{Editor, Popup};
use crate::camera::Camera;
use crate::commands::Command;
use crate::icons;
use crate::parts::line;
use crate::saving::Bar;
use crate::studio::Studio;
use crate::theme::*;

/// The least room that the canvas needs. The timeline makes way for it.
const LEAST: f32 = 180.0;
/// How tall what stands in a band is.
pub const FIELD: f32 = 24.0;

pub fn page(
    studio: &Studio,
    editor: &Editor,
    camera: &Camera,
    look: &Look,
    cx: &Cx<Studio>,
    layer: &mut Vec<El>,
) -> El {
    let tall = cx.layout_size("sprite").map_or(0.0, |[_, tall]| tall);
    let has_room = tall == 0.0 || tall > LEAST + 200.0;
    let timeline = (studio.art.is_timeline_open && has_room)
        .then(|| timeline::timeline(studio, editor, look, (tall - LEAST - 60.0).max(110.0), layer));
    let stage = el()
        .key("canvas-room")
        .grow(1.0)
        .w(0.0)
        .h_full()
        .child(canvas::canvas(studio, editor, camera, look, cx));
    col()
        .key("sprite")
        .w_full()
        .h_full()
        .children(editor.upkeep.bar.as_ref().map(|it| bar(it, look)))
        .child(options::options(studio, editor, look, layer))
        .child(
            row()
                .key("sprite-middle")
                .w_full()
                .grow(1.0)
                .min_h(0.0)
                .child(colors::colors(studio, editor, look, layer))
                .child(stage)
                .child(strip::strip(studio, look, layer))
                .children(asking::asking(studio, editor, look)),
        )
        .children(timeline)
        .child(status(studio, editor, look))
}

/// What is to be known about the file, and what can be done about it.
pub fn bar(bar: &Bar, look: &Look) -> El {
    let (words, tint) = match bar {
        Bar::Found => {
            ("Your changes from last time are still here. They aren't saved yet.", look.blue)
        }
        Bar::Clash => ("It was changed in another app, and you have changed it here.", look.red),
        Bar::Gone => ("Its file is gone. Save it to have it again.", look.red),
        Bar::MadeBy(_) => {
            ("A sprite writes this picture, so what you draw here is lost when it does.", look.blue)
        }
    };
    let button = |name: &'static str, act: fn(&mut Studio)| {
        row()
            .key(name)
            .role("button")
            .label(name)
            .h(22.0)
            .px(9.0)
            .items_center()
            .radius(6.0)
            .border(1.0, tint.ink.alpha(0.35))
            .hover(tint.ink.alpha(0.12))
            .focusable(true)
            .child(text(name).font(SMALL).color(tint.ink))
            .on_press(move |studio: &mut Studio| act(studio))
    };
    let buttons = match bar {
        Bar::Found => vec![
            button("Go back to the file", Studio::use_theirs),
            button("Save", Studio::save_shown),
        ],
        Bar::Clash => {
            vec![button("Use theirs", Studio::use_theirs), button("Keep mine", Studio::keep_mine)]
        }
        Bar::Gone => vec![button("Save", Studio::save_shown)],
        Bar::MadeBy(_) => vec![button("Open the sprite", Studio::open_maker)],
    };
    row()
        .key("bar")
        .role("status")
        .w_full()
        .min_h(34.0)
        .pl(12.0)
        .pr(6.0)
        .gap(6.0)
        .items_center()
        .fill(tint.back)
        .child(line(words, SMALL, tint.ink).grow(1.0))
        .children(buttons)
}

/// Something that can be done with a file, over it.
pub fn offer(words: &str, command: Command, name: &'static str, look: &Look) -> El {
    let tint = look.blue;
    let button = row()
        .key("offer-done")
        .role("button")
        .label(name)
        .h(22.0)
        .px(9.0)
        .items_center()
        .radius(6.0)
        .border(1.0, tint.ink.alpha(0.35))
        .hover(tint.ink.alpha(0.12))
        .focusable(true)
        .child(text(name).font(SMALL).color(tint.ink))
        .on_press(move |studio: &mut Studio, tx: &mut Tx| command.run(studio, tx));
    row()
        .key("offer")
        .role("status")
        .w_full()
        .min_h(34.0)
        .pl(12.0)
        .pr(6.0)
        .gap(6.0)
        .items_center()
        .fill(tint.back)
        .child(line(words, SMALL, tint.ink).grow(1.0))
        .child(button)
}

/// The line at the very bottom: where the pointer is, or why something can't be done.
fn status(studio: &Studio, editor: &Editor, look: &Look) -> El {
    let (document, sprite) = (&editor.document, editor.sprite());
    let word = |words: String| text(words).font(SMALL).color(look.muted);
    let mut left = row().grow(1.0).w(0.0).gap(12.0).items_center();
    if let Some(note) = &studio.art.note {
        left = left.child(line(note, SMALL, look.red.ink).key("note").role("alert"));
    } else if let Some(said) = &studio.art.said {
        left = left.child(line(said, SMALL, look.soft).key("said").role("status"));
    } else {
        if let Some([x, y]) = editor.pixel() {
            left = left.child(word(format!("{x}, {y}")).key("place").min_w(48.0));
        }
        if let Some(sheet) = &editor.sheet
            && let Some(at) = editor.pixel()
            && let Some(tile) = sheet.set.lattice().at(at, sprite.area())
        {
            let columns = sheet.set.grid([sprite.area().w, sprite.area().h])[0];
            left = left.child(
                word(format!("Tile {}", tile[1] * columns + tile[0])).key("tile").min_w(44.0),
            );
        }
        if let Some(area) = document.shape().or(document.chosen().map(|it| it.area())) {
            left = left.child(
                row()
                    .key("chosen")
                    .gap(4.0)
                    .items_center()
                    .child(icon(&icons::SELECT, 11.0).color(look.faint))
                    .child(word(format!("{} × {}", area.w, area.h))),
            );
        }
        // The colour comes last, as there isn't one everywhere, and nothing should jump.
        if let Some(color) = editor.pixel().map(|it| document.color_at(it, true))
            && color[3] > 0
        {
            let hex = studio_core::sprite::hex(color);
            left = left.child(
                row()
                    .key("color")
                    .gap(5.0)
                    .items_center()
                    .child(el().size(10.0, 10.0).radius(3.0).fill(srgb(color)))
                    .child(text(hex).font(SMALL).color(look.muted)),
            );
        }
    }
    let layer = &sprite.layers[document.layer()].name;
    let frame = &sprite.frames[document.frame()];
    let mut right = row().gap(14.0).items_center().child(line(layer, SMALL, look.muted));
    if sprite.frames.len() > 1 {
        let count = sprite.frames.len();
        right = right.child(word(format!("Frame {} of {count}", document.frame() + 1)));
        right = right.child(word(format!("{} ms", frame.time)));
    }
    let area = sprite.area();
    right = right.child(word(format!("{} × {}", area.w, area.h)));
    row()
        .key("status")
        .w_full()
        .h(FIELD)
        .px(12.0)
        .gap(12.0)
        .items_center()
        .fill(look.shell)
        .border_sides([1.0, 0.0, 0.0, 0.0], look.line)
        .child(left)
        .child(right)
}

pub fn srgb([r, g, b, a]: Rgba) -> Color {
    let hex = u32::from(r) << 16 | u32::from(g) << 8 | u32::from(b);
    Color::srgb(hex).alpha(f32::from(a) / 255.0)
}

/// A button that stays pressed.
pub fn toggle(
    look: &Look,
    key: &'static str,
    image: &'static Icon,
    label: &str,
    is_on: bool,
    act: impl Fn(&mut Studio, &mut Tx) + 'static,
) -> El {
    let it = look.icon_button(key, image, label, act).checked(is_on);
    if is_on { it.fill(look.select) } else { it }
}

/// A button for something that can be done to the sprite.
pub fn act_button(studio: &Studio, look: &Look, key: &'static str, act: Act, is_on: bool) -> El {
    toggle(look, key, act.icon(), act.title(), is_on, move |studio, tx| act.run(studio, tx))
        .help_keys(act.keys())
        .disabled(!act.can(studio))
}

/// Something that can be done, in a menu.
fn act_item(studio: &Studio, act: Act) -> MenuItem {
    let item = MenuItem::new(act.title()).icon(act.icon()).disabled(!act.can(studio)).on_select_tx(
        move |studio: &mut Studio, tx: &mut Tx| {
            (studio.art.popup, studio.art.menu) = (None, None);
            act.run(studio, tx);
        },
    );
    match act.keys() {
        Some(keys) => item.shortcut(keys),
        None => item,
    }
}

/// A menu that opens from a button.
fn popup_menu(studio: &Studio, key: &'static str, popup: Popup, trigger: El) -> Menu {
    Menu::new(key)
        .trigger(trigger)
        .open(studio.art.popup == Some(popup))
        .on_toggle(move |studio: &mut Studio| {
            let is_open = studio.art.popup == Some(popup);
            studio.art.popup = (!is_open).then_some(popup);
        })
        .on_close(move |studio: &mut Studio| {
            if studio.art.popup == Some(popup) {
                studio.art.popup = None;
            }
        })
}

/// A button with words, which opens something.
pub fn drop_down(look: &Look, words: &str, label: &str) -> El {
    row()
        .role("button")
        .label(label.to_owned())
        .help(label.to_owned())
        .h(FIELD)
        .pl(8.0)
        .pr(5.0)
        .gap(4.0)
        .items_center()
        .radius(6.0)
        .border(1.0, look.line)
        .hover(look.hover)
        .child(line(words, SMALL, look.soft))
        .child(icon(&icons::CHEVRON_DOWN, 11.0).color(look.faint).a11y_hidden())
}

/// A number that can be typed or pulled.
#[derive(Clone, Copy)]
pub struct Number {
    pub key: &'static str,
    pub name: &'static str,
    pub value: i32,
    pub range: [i32; 2],
    pub wide: f32,
    pub unit: &'static str,
}

pub fn number(
    studio: &Studio,
    look: &Look,
    it: Number,
    set: impl Fn(&mut Studio, i32) + Clone + 'static,
) -> El {
    let Number { key, name, value, range: [least, most], wide, unit } = it;
    let shown = Some(f64::from(value));
    let new = NumberFieldState::new(shown);
    let state = studio.art.numbers.get(key).unwrap_or(&new);
    let (scrub, commit) = (set.clone(), set);
    let within = move |value: f64| (value.round() as i32).clamp(least, most);
    let mut field = NumberField::new(state)
        .label(name)
        .controlled_value(shown)
        .allow_empty(false)
        .step(1.0)
        .decimals(0)
        .range(f64::from(least)..=f64::from(most))
        .scrub_whole_field(true)
        .select_all_on_focus(true)
        .text_style(SMALL)
        .height(FIELD)
        .width(Some(wide))
        .on_edit_opt(move |studio: &mut Studio| {
            let new = || NumberFieldState::new(shown);
            Some(studio.art.numbers.entry(key.to_owned()).or_insert_with(new))
        })
        .on_scrub(move |studio: &mut Studio, value, _: ScrubPhase, _: &mut Tx| {
            scrub(studio, within(value));
        })
        .on_commit(move |studio: &mut Studio, value| {
            if let Some(value) = value {
                commit(studio, within(value));
            }
        });
    if !unit.is_empty() {
        field = field.suffix(unit);
    }
    let field = field.build(&look.kit).key(key).help(name);
    // Return is done with it, so that the keys are the canvas's again.
    field.chain_on_key_preview(|_: &mut Studio, key: &rune::KeyEvent, tx: &mut Tx| {
        let is_done = key.key == rune::Key::Enter;
        if is_done {
            tx.blur();
        }
        is_done
    })
}

/// A thin line between things in a band.
pub fn divider(look: &Look) -> El {
    el().w(1.0).h(16.0).mx(4.0).fill(look.line).a11y_hidden()
}
