//! What is known about the file that is open, and the colours of a picture.

use rune::{Color, El, Tx, col, el, icon, row, text};
use studio_core::print::Place;
use studio_core::{File, Kind, wave};

use super::ROW;
use super::files::icon_of;
use crate::files::{Content, Opened};
use crate::parts::line;
use crate::studio::Studio;
use crate::theme::*;

/// A picture with more colours than this was not drawn with a palette.
const MOST_COLORS: usize = 256;

pub fn details(studio: &Studio, look: &Look) -> El {
    let Some(Opened { file, content }) = studio.opened() else { return el() };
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
        Content::Song(editor) => {
            let song = editor.song();
            if editor.is_sound {
                facts.push(("Length", format!("{:.2} s", editor.shape.2)));
            } else {
                facts.push(("Tracks", song.tracks.len().to_string()));
                facts.push(("Tempo", format!("{} bpm", song.tempo)));
                let seconds = f64::from(song.length()) / song.speed().max(1.0);
                facts.push(("Length", wave::time(seconds)));
            }
            facts.push(("Format", "Text, played by the game".to_owned()));
        }
        Content::Doc(_) | Content::Nothing(_) => {}
    }
    let sprite = match content {
        Content::Sprite(editor) if !editor.is_picture => Some(editor),
        _ => None,
    };
    let head = row()
        .w_full()
        .gap(11.0)
        .pb(10.0)
        .items_center()
        .child(
            row()
                .size(34.0, 34.0)
                .center()
                .radius(9.0)
                .fill(look.block)
                .child(icon(icon_of(file), 18.0).color(look.soft).a11y_hidden()),
        )
        .child(col().grow(1.0).w(0.0).child(line(file.name(), TITLE, look.ink)).child(line(
            if file.folder().is_empty() { "In the game's folder" } else { file.folder() },
            SMALL,
            look.muted,
        )));
    let mut table = col().key("details").w_full().px(ROW).child(head).child(look.rule());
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
    let used = studio.used.iter().filter(|it| it.0 == file.path).flat_map(|it| &it.1);
    let used: Vec<El> = used.map(|(by, at)| use_of(by, *at, look)).collect();
    if used.is_empty() {
        return table;
    }
    let title = text("Used in").font(HEADING).color(look.muted).px(ROW).pt(16.0).pb(4.0);
    let used = col().key("used").w_full().children(used);
    col().w_full().child(table).child(title).child(used)
}

/// A file that names the one that is seen. Pressing it goes to the line that does.
fn use_of(by: &File, at: usize, look: &Look) -> El {
    let place = Place { words: 0..0, path: by.path.clone(), line: at };
    let is_text = by.kind == Kind::Code;
    let number = is_text.then(|| text(at.to_string()).font(CODE).color(look.faint));
    let by = by.clone();
    row()
        .key(format!("used {}", by.path))
        .role("button")
        .label(format!("Used in {}", by.path))
        .w_full()
        .h(26.0)
        .px(8.0)
        .gap(8.0)
        .radius(CONTROL)
        .items_center()
        .focusable(true)
        .hover(look.hover)
        .child(icon(icon_of(&by), 14.0).color(look.soft).a11y_hidden())
        .child(line(&by.path, BODY, look.ink))
        .child(el().grow(1.0))
        .children(number)
        .on_press(
            move |studio: &mut Studio, tx: &mut Tx| {
                if is_text { studio.go_to(&place, tx) } else { studio.open_file(&by) }
            },
        )
}

fn channels(count: u16) -> String {
    match count {
        1 => "Mono".to_owned(),
        2 => "Stereo".to_owned(),
        count => count.to_string(),
    }
}

/// The colours of a picture. Pressing one copies it.
pub fn colors(studio: &Studio, look: &Look) -> El {
    let Some(Content::Picture { colors, .. }) = studio.opened().map(|it| &it.content) else {
        return el();
    };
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
