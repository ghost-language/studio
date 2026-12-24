//! The panel: what is known about the file that is open.

use rune::{Color, El, Icon, ScrollSpec, Tx, col, el, icon, row, text};
use studio_core::wave;

use super::EDGE;
use crate::files::{Content, Opened};
use crate::icons;
use crate::studio::{Studio, Tab};
use crate::theme::*;

/// A picture with more colours than this was not drawn with a palette.
const MOST_COLORS: usize = 256;

pub fn panel(studio: &Studio, look: &Look) -> El {
    let Some(opened) = &studio.opened else { return el() };
    let mut tabs =
        row().key("tabs").role("tablist").w_full().h(49.0).px(7.0).gap(4.0).items_center();
    tabs = tabs.child(tab(studio, look, Tab::Details, &icons::CODE, "Details"));
    if matches!(opened.content, Content::Picture { .. }) {
        tabs = tabs.child(tab(studio, look, Tab::Colors, &icons::COLORS, "Colours"));
    }
    let inside = match studio.tab {
        Tab::Details => details(opened, look),
        Tab::Colors => colors(studio, opened, look),
    };
    let sheet = col()
        .key("sheet")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .radius(BLOCK)
        .fill(look.raised)
        .border_sides([1.0, 0.0, 0.0, 0.0], look.line)
        .scroll(ScrollSpec::default())
        .child(inside.w_full().padding(20.0));
    let card =
        look.card(col().key("panel").w_full().h_full()).padding(1.0).child(tabs).child(sheet);
    row().w_full().h_full().px(EDGE).pb(EDGE).child(card)
}

fn tab(studio: &Studio, look: &Look, tab: Tab, image: &'static Icon, label: &'static str) -> El {
    let is_chosen = studio.tab == tab;
    let color = if is_chosen { look.ink } else { look.muted };
    let it = row()
        .key(label)
        .role("tab")
        .label(label)
        .checked(is_chosen)
        .focusable(true)
        .h(28.0)
        .pl(9.0)
        .pr(11.0)
        .gap(7.0)
        .items_center()
        .radius(7.0)
        .child(icon(image, 14.0).color(color))
        .child(text(label).font(BODY).color(color));
    let it = if is_chosen { look.raise(it, 7.0) } else { it.hover(look.select) };
    it.on_press(move |studio: &mut Studio| studio.tab = tab)
}

fn details(Opened { file, content }: &Opened, look: &Look) -> El {
    let mut facts = vec![("Kind", file.what().to_owned()), ("Size", file.size())];
    match content {
        Content::Text { lines, .. } => facts.push(("Lines", lines.len().to_string())),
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
        Content::Nothing(_) => {}
    }
    let mut table = col().key("details").w_full();
    for (at, (name, value)) in facts.into_iter().enumerate() {
        if at > 0 {
            table = table.child(look.rule());
        }
        table = table.child(look.fact(name, value));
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
