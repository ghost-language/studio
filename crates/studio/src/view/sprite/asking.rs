//! What is asked before something is done to the whole sprite. The canvas shows it meanwhile.

use rune::{El, Tx, col, el, row, text};
use rune_kit::{Button, ButtonVariant, Slider};
use studio_core::sprite::{Adjust, MOST_SIDE, Outline, Rgba};

use super::colors::WIDE as WIDE_COLORS;
use super::{Number, number, srgb};
use crate::act;
use crate::art::{Asking, Editor};
use crate::parts::line;
use crate::studio::Studio;
use crate::theme::*;

/// How wide the card is.
const WIDE: f32 = 236.0;

pub fn asking(studio: &Studio, editor: &Editor, look: &Look) -> Option<El> {
    let asking = studio.art.asking?;
    let (title, done) = match asking {
        Asking::Adjust(_) => ("Adjust the colours", "Change them"),
        Asking::Outline(_) => ("Outline", "Draw it"),
        Asking::Replace(..) => ("Replace a colour", "Replace it"),
        Asking::Size(..) => ("Canvas size", "Change it"),
        Asking::Scale(_) => ("Sprite size", "Scale it"),
        Asking::Split(_) => ("Frames of a sheet", "Make them"),
    };
    let body = match asking {
        Asking::Adjust(it) => adjust(it, look),
        Asking::Outline(it) => outline(it, look),
        Asking::Replace(colors, far) => replace(colors, far, look),
        Asking::Size(size, at) => canvas_size(studio, editor, size, at, look),
        Asking::Scale(size) => scale(studio, editor, size, look),
        Asking::Split(size) => split(studio, editor, size, look),
    };
    // Some of it is only done to a part, and nobody has to guess to which.
    let document = &editor.document;
    let of =
        matches!(asking, Asking::Adjust(_) | Asking::Outline(_) | Asking::Replace(..)).then(|| {
            match (document.chosen(), document.picked()) {
                (Some(_), _) => "Of what is selected".to_owned(),
                (_, Some(_)) => "Of the cels that are picked".to_owned(),
                _ => format!("Of the layer {}", editor.sprite().layers[document.layer()].name),
            }
        });
    let button = |name: &str, variant| Button::new(name).variant(variant);
    let buttons = row()
        .w_full()
        .gap(8.0)
        .child(el().grow(1.0))
        .child(
            button("Cancel", ButtonVariant::Neutral)
                .on_press(|studio: &mut Studio, _: &mut Tx| {
                    studio.change_sprite(|editor, art| {
                        art.asking = None;
                        editor.document.cancel();
                    });
                })
                .build(&look.kit)
                .key("asking-cancel"),
        )
        .child(
            button(done, ButtonVariant::Contrast)
                .on_press(|studio: &mut Studio, _: &mut Tx| {
                    studio.change_sprite(act::answer);
                })
                .build(&look.kit)
                .key("asking-done"),
        );
    let card = col()
        .key("asking")
        .role("dialog")
        .label(title)
        .w(WIDE)
        .padding(14.0)
        .gap(12.0)
        .hit()
        .child(
            col()
                .gap(3.0)
                .child(text(title).font(PART).color(look.ink))
                .children(of.map(|it| line(&it, SMALL, look.muted))),
        )
        .child(body)
        .child(buttons);
    // It is over the palette, so that the sprite it changes is seen, unless a colour can be
    // taken from there.
    let left = if asking.has_color() { WIDE_COLORS + 12.0 } else { 10.0 };
    Some(look.raise(card, CARD).pin(Some(left), Some(10.0), None, None))
}

/// Changes what is asked, and shows it.
fn set(studio: &mut Studio, asking: Asking) {
    studio.change_sprite(|editor, art| {
        art.asking = Some(asking);
        act::try_out(editor, art);
    });
}

fn slide(
    look: &Look,
    key: &'static str,
    name: &str,
    value: f32,
    range: [f32; 2],
    change: impl Fn(&mut Studio, f32) + 'static,
) -> El {
    let head = row()
        .w_full()
        .child(text(name.to_owned()).font(SMALL).color(look.soft))
        .child(el().grow(1.0))
        .child(text(format!("{value:.0}")).font(SMALL).color(look.muted));
    let slider = Slider::new(key, value)
        .range(range[0]..=range[1])
        .step(1.0)
        .label(name)
        .hide_label()
        .fill()
        .on_change(move |studio: &mut Studio, value, _| change(studio, value))
        .build(&look.kit);
    col().w_full().gap(5.0).child(head).child(slider)
}

fn adjust(it: Adjust, look: &Look) -> El {
    let part = |key, name, value: f32, change: fn(&mut Adjust, f32)| {
        slide(look, key, name, value * 100.0, [-100.0, 100.0], move |studio, value| {
            let mut it = it;
            change(&mut it, value / 100.0);
            set(studio, Asking::Adjust(it));
        })
    };
    let hue = slide(look, "adjust-hue", "Hue", it.hue, [-180.0, 180.0], move |studio, hue| {
        set(studio, Asking::Adjust(Adjust { hue, ..it }));
    });
    col()
        .w_full()
        .gap(12.0)
        .child(hue)
        .child(part("adjust-color", "Saturation", it.saturation, |it, to| it.saturation = to))
        .child(part("adjust-light", "Brightness", it.light, |it, to| it.light = to))
        .child(part("adjust-contrast", "Contrast", it.contrast, |it, to| it.contrast = to))
}

fn switch(
    look: &Look,
    key: &'static str,
    name: &'static str,
    is_on: bool,
    act: impl Fn(&mut Studio) + 'static,
) -> El {
    let it = look.switch(is_on, name, act).key(key);
    row()
        .w_full()
        .items_center()
        .child(text(name).font(SMALL).color(look.soft))
        .child(el().grow(1.0))
        .child(it)
}

fn colored(look: &Look, name: &str, color: Rgba) -> El {
    row()
        .w_full()
        .items_center()
        .child(text(name.to_owned()).font(SMALL).color(look.soft))
        .child(el().grow(1.0))
        .child(el().size(34.0, 18.0).radius(5.0).fill(srgb(color)).border(1.0, look.edge))
}

fn outline(it: Outline, look: &Look) -> El {
    col()
        .w_full()
        .gap(10.0)
        .child(colored(look, "The colour that is drawn with", it.color))
        .child(switch(look, "inside", "On the edge, not around it", it.is_inside, move |studio| {
            set(studio, Asking::Outline(Outline { is_inside: !it.is_inside, ..it }));
        }))
        .child(switch(look, "square", "Around corners too", it.is_square, move |studio| {
            set(studio, Asking::Outline(Outline { is_square: !it.is_square, ..it }));
        }))
}

fn replace([from, to]: [Rgba; 2], far: u8, look: &Look) -> El {
    col()
        .w_full()
        .gap(10.0)
        .child(colored(look, "This colour", from))
        .child(colored(look, "becomes", to))
        .child(slide(look, "far", "Tolerance", far.into(), [0.0, 255.0], move |studio, value| {
            set(studio, Asking::Replace([from, to], value as u8));
        }))
}

/// Two numbers beside each other.
fn sides(
    studio: &Studio,
    look: &Look,
    size: [i32; 2],
    change: impl Fn(&mut Studio, [i32; 2], usize) + Clone + 'static,
) -> El {
    let side = |part: usize| {
        let it = Number {
            key: ["asked-width", "asked-height"][part],
            name: ["Width", "Height"][part],
            value: size[part],
            range: [1, MOST_SIDE],
            wide: 76.0,
            unit: "px",
        };
        let change = change.clone();
        let field = number(studio, look, it, move |studio, value| {
            let mut size = size;
            size[part] = value;
            change(studio, size, part);
        });
        row()
            .w_full()
            .items_center()
            .child(text(it.name).font(SMALL).color(look.soft))
            .child(el().grow(1.0))
            .child(field)
    };
    col().w_full().gap(8.0).child(side(0)).child(side(1))
}

fn canvas_size(studio: &Studio, editor: &Editor, size: [i32; 2], at: [i32; 2], look: &Look) -> El {
    let area = editor.sprite().area();
    let spot = |x: i32, y: i32| {
        let is_it = at == [x, y];
        let fill = if is_it { look.blue.ink } else { look.select };
        row()
            .key(format!("spot {x} {y}"))
            .role("radio")
            .label(format!(
                "{} {}",
                ["Top", "Middle", "Bottom"][y as usize],
                ["left", "middle", "right"][x as usize]
            ))
            .checked(is_it)
            .size(26.0, 20.0)
            .center()
            .radius(5.0)
            .hover(look.hover)
            .child(el().size(12.0, 12.0).radius(3.5).fill(fill))
            .on_press(move |studio: &mut Studio| set(studio, Asking::Size(size, [x, y])))
    };
    let spots = (0..3).map(|y| row().children((0..3).map(|x| spot(x, y))));
    let [more, tall] = [size[0] - area.w, size[1] - area.h];
    let signed = |it: i32| if it > 0 { format!("+{it}") } else { it.to_string() };
    col()
        .w_full()
        .gap(12.0)
        .child(sides(studio, look, size, move |studio, size, _| {
            set(studio, Asking::Size(size, at));
        }))
        .child(
            row()
                .w_full()
                .items_center()
                .child(
                    col().child(text("Where the sprite stays").font(SMALL).color(look.soft)).child(
                        text(format!("{} × {}", signed(more), signed(tall)))
                            .font(SMALL)
                            .color(look.faint),
                    ),
                )
                .child(el().grow(1.0))
                .child(col().children(spots)),
        )
}

fn scale(studio: &Studio, editor: &Editor, size: [i32; 2], look: &Look) -> El {
    let area = editor.sprite().area();
    let times = [1, 2, 3, 4].map(|by| {
        let size = [area.w * by, area.h * by].map(|it| it.min(MOST_SIDE));
        let is_it = size == studio_size(studio);
        let name = format!("{by}×");
        let it = row()
            .key(name.clone())
            .role("radio")
            .label(name.clone())
            .checked(is_it)
            .h(24.0)
            .grow(1.0)
            .center()
            .radius(6.0)
            .child(text(name).font(SMALL).color(look.soft))
            .on_press(move |studio: &mut Studio| set(studio, Asking::Scale(size)));
        if is_it { look.raise(it, 6.0) } else { it.hover(look.hover) }
    });
    col()
        .w_full()
        .gap(12.0)
        .child(sides(studio, look, size, move |studio, mut size, part| {
            // It keeps its shape.
            let (one, other) = ([area.w, area.h][part], [area.w, area.h][1 - part]);
            size[1 - part] = (size[part] * other + one / 2) / one;
            set(studio, Asking::Scale(size.map(|it| it.clamp(1, MOST_SIDE))));
        }))
        .child(row().w_full().gap(4.0).children(times))
}

fn studio_size(studio: &Studio) -> [i32; 2] {
    match studio.art.asking {
        Some(Asking::Scale(size)) => size,
        _ => [0, 0],
    }
}

fn split(studio: &Studio, editor: &Editor, size: [i32; 2], look: &Look) -> El {
    let area = editor.sprite().area();
    let count = [area.w / size[0], area.h / size[1]];
    let words = match count {
        [0, _] | [_, 0] => "A frame can't be larger than the sheet.".to_owned(),
        [across, down] => {
            format!("{} frames: {across} beside each other, {down} rows.", across * down)
        }
    };
    col()
        .w_full()
        .gap(10.0)
        .child(sides(studio, look, size, |studio, size, _| set(studio, Asking::Split(size))))
        .child(text(words).font(SMALL).color(look.muted).wrap())
}
