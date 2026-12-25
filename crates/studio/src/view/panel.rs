//! The panel: what is known about the file that is open.

use rune::{Color, El, Icon, ScrollSpec, Tx, col, el, row, text};
use studio_core::wave;

use super::{EDGE, docs, game};
use crate::files::{Content, Opened};
use crate::icons;
use crate::studio::{Studio, Tab};
use crate::theme::*;

/// A picture with more colours than this was not drawn with a palette.
const MOST_COLORS: usize = 256;

pub fn panel(studio: &Studio, look: &Look, layer: &mut Vec<El>) -> El {
    if !studio.has_details() {
        return el();
    }
    let opened = studio.opened();
    let mut tabs = look.head().key("panel-tabs").role("tablist");
    let reading = studio.reading();
    let (image, name) = match reading {
        Some(_) => (&icons::LIST_TREE, "On this page"),
        None => (&icons::CODE, "Details"),
    };
    tabs = tabs.child(tab(studio, look, Tab::Details, image, name));
    if opened.is_some_and(|it| matches!(it.content, Content::Picture { .. })) {
        tabs = tabs.child(tab(studio, look, Tab::Colors, &icons::COLORS, "Colours"));
    }
    if studio.live.is_some() {
        tabs = tabs.child(tab(studio, look, Tab::Game, &icons::GAME, "Game"));
    }
    let (mut inside, mut foot) = (el(), None);
    match (studio.tab, opened) {
        (Tab::Game, _) => (inside, foot) = game::game(studio, look, layer),
        (Tab::Details, Some(_)) if let Some(reading) = reading => {
            inside = docs::contents(reading, look);
        }
        (Tab::Details, Some(opened)) => inside = details(opened, look),
        (Tab::Colors, Some(opened)) => inside = colors(studio, opened, look),
        (_, None) => {}
    }
    let sheet = col()
        .key("sheet")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .scroll(ScrollSpec::default())
        .child(inside.w_full().px(14.0).py(8.0));
    let card =
        look.card(col().key("panel").w_full().h_full()).padding(1.0).child(tabs).child(sheet);
    let card = card.children(foot);
    row().w_full().h_full().px(EDGE).pb(EDGE).child(card)
}

fn tab(studio: &Studio, look: &Look, tab: Tab, image: &'static Icon, label: &'static str) -> El {
    let is_seen = studio.tab == tab;
    let color = if is_seen { look.ink } else { look.muted };
    look.tab(image, text(label).font(BODY).color(color), color, is_seen, tab == Tab::Details)
        .key(label)
        .label(label)
        .on_press(move |studio: &mut Studio| studio.tab = tab)
}

fn details(Opened { file, content }: &Opened, look: &Look) -> El {
    let mut facts = vec![("Kind", file.what().to_owned()), ("Size", file.size())];
    match content {
        Content::Text(editor) => {
            facts.push(("Lines", editor.known().starts.len().to_string()));
        }
        Content::Picture { width, height, colors, .. } => {
            facts.push(("Pixels", format!("{width} × {height}")));
            facts.push(("Colours", colors.len().to_string()));
        }
        Content::Sound(sound) => {
            if let Some(Ok(heard)) = sound.heard() {
                facts.push(("Length", wave::time(sound.length())));
                facts.push(("Channels", channels(heard.channels())));
                facts.push(("Rate", format!("{} Hz", heard.rate())));
            }
        }
        Content::Map(editor) => {
            let (map, [wide, tall]) = (editor.map(), editor.map().pixels());
            facts.push(("Tiles", format!("{} × {}", map.size[0], map.size[1])));
            facts.push(("Pixels", format!("{wide} × {tall}")));
            facts.push(("Layers", map.layers.len().to_string()));
        }
        Content::Tiles(editor) => {
            let (set, [columns, rows]) = (editor.document.set(), editor.grid());
            facts.push(("Tiles", format!("{columns} × {rows}")));
            facts.push(("Each", format!("{} × {} px", set.tile[0], set.tile[1])));
            facts.push(("Picture", set.picture.clone()));
        }
        Content::Sprite(editor) => {
            let (sprite, area) = (editor.sprite(), editor.sprite().area());
            facts.push(("Pixels", format!("{} × {}", area.w, area.h)));
            facts.push(("Layers", sprite.layers.len().to_string()));
            facts.push(("Frames", sprite.frames.len().to_string()));
            if !sprite.animations.is_empty() {
                facts.push(("Animations", sprite.animations.len().to_string()));
            }
        }
        Content::Doc(_) | Content::Nothing(_) => {}
    }
    let sprite = match content {
        Content::Sprite(editor) if !editor.is_picture => Some(editor),
        _ => None,
    };
    let mut table = col().key("details").w_full();
    for (at, (name, value)) in facts.into_iter().enumerate() {
        if at > 0 {
            table = table.child(look.rule());
        }
        table = table.child(look.fact(name, value));
    }
    if let Some(editor) = sprite {
        let name = "PNG for the game";
        let png = editor.file.exports.as_deref();
        let switch = look.switch(png.is_some(), name, Studio::turn_export).key("export");
        let about = match png {
            Some(png) => format!("Whenever it is saved, all its frames go into {png} too."),
            None => "Only the sprite itself is written.".to_owned(),
        };
        table = table
            .child(look.rule())
            .child(
                row()
                    .w_full()
                    .h(38.0)
                    .items_center()
                    .child(text(name).font(BODY).color(look.muted))
                    .child(el().grow(1.0))
                    .child(switch),
            )
            .child(text(about).font(SMALL).color(look.faint).wrap());
    }
    table
}

fn channels(count: u16) -> String {
    match count {
        1 => "Mono".to_owned(),
        2 => "Stereo".to_owned(),
        count => count.to_string(),
    }
}

/// The colours of a picture. Pressing one copies it.
fn colors(studio: &Studio, opened: &Opened, look: &Look) -> El {
    let Content::Picture { colors, .. } = &opened.content else { return el() };
    let title = match studio.copied {
        Some(color) => format!("Copied {}", hex(color)),
        None if colors.len() > MOST_COLORS => {
            format!("The {MOST_COLORS} it uses most, of {}", colors.len())
        }
        None => format!("The {} it uses, the most used first", colors.len()),
    };
    let swatches = colors.iter().take(MOST_COLORS).map(|&color| {
        let [r, g, b, a] = color;
        el().key(hex(color))
            .role("button")
            .label(hex(color))
            .help(hex(color))
            .size(24.0, 24.0)
            .radius(6.0)
            .fill(Color::srgba_u8(r, g, b, a))
            .border(1.0, look.line)
            .focusable(true)
            .on_press(move |studio: &mut Studio, tx: &mut Tx| {
                tx.copy(hex(color));
                studio.copied = Some(color);
            })
    });
    col()
        .key("colors")
        .gap(14.0)
        .child(text(title).font(SMALL).color(look.muted))
        .child(row().key("swatches").w_full().flex_wrap().gap(6.0).children(swatches))
}

/// A colour as it is written in code.
fn hex([r, g, b, a]: [u8; 4]) -> String {
    if a == 255 {
        format!("#{r:02x}{g:02x}{b:02x}")
    } else {
        format!("#{r:02x}{g:02x}{b:02x}{a:02x}")
    }
}
