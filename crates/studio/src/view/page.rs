//! The page: the file that is open.

use std::borrow::Cow;
use std::ops::Range;
use std::path::PathBuf;
use std::rc::Rc;

use rune::{Color, Cx, El, GrowthSpec, Span, Tx, col, el, icon, row, text};
use rune_kit::syntax::Syntax;
use rune_kit::{Button, ButtonVariant};

use super::sidebar::{icon_of, name_of};
use super::toolbar::TALL;
use super::{EDGE, document, map, preview, sound, sprite, tabs, tiles};
use crate::commands::Command;
use crate::files::{Content, Line};
use crate::icons;
use crate::parts::line;
use crate::studio::Studio;
use crate::tabs::Shown;
use crate::theme::*;

/// How far what is on a page is from its edge.
const PAD: f32 = 14.0;

pub fn page(studio: &Studio, look: &Look, cx: &mut Cx<Studio>, layer: &mut Vec<El>) -> El {
    if let Some(camera) = studio.camera() {
        camera.set_room(cx.layout_size("stage").unwrap_or_default());
    }
    let mut card = col().key("page").grow(1.0).min_h(0.0).w_full().padding(1.0);
    if studio.opened().is_some() {
        card = card.child(tabs::head(studio, look, cx, layer));
    }
    if let Some(why) = &studio.problem {
        card = card.child(problem(why, look));
    }
    card = card.child(match studio.tabs.shown() {
        Some(shown) => body(studio, shown, look, cx, layer),
        None => welcome(studio, look),
    });
    let left = if studio.sidebar.is_open() { 0.0 } else { EDGE };
    let right = if studio.shown_panel().is_open() { 0.0 } else { EDGE };
    row().w_full().h_full().pb(EDGE).pl(left).pr(right).child(look.card(card).h_full())
}

/// What didn't work, until something does.
fn problem(why: &str, look: &Look) -> El {
    let words = text(why).font(BODY).color(look.red.ink).wrap().selectable(true);
    el().w_full().padding(PAD).child(
        row()
            .key("problem")
            .role("alert")
            .w_full()
            .px(14.0)
            .py(10.0)
            .radius(BLOCK)
            .fill(look.red.back)
            .child(words),
    )
}

/// The page before there is a game.
fn welcome(studio: &Studio, look: &Look) -> El {
    let page = col().key("welcome").w_full().grow(1.0).center().pb(TALL);
    if studio.project.is_some() {
        return page.child(look.empty(&icons::FILE, "No file is open", &tabs::hint()));
    }
    let button = |command: Command, name: &str, variant| {
        Button::new(name)
            .icon(command.icon())
            .variant(variant)
            .on_press(move |studio: &mut Studio, tx: &mut Tx| command.run(studio, tx))
            .build(&look.kit)
            .key(name.to_owned())
    };
    let buttons = row()
        .mt(20.0)
        .gap(8.0)
        .child(button(Command::New, "New game", ButtonVariant::Contrast))
        .child(button(Command::Open, "Open a game", ButtonVariant::Neutral));
    let page = page
        .child(look.hero(&icons::LOGO, ORANGE, "Lumen", "Make a game, or go on with one."))
        .child(buttons);
    let games = &studio.settings.games;
    if games.is_empty() {
        return page;
    }
    let game = |game: &PathBuf| {
        let place = game.parent().map_or_else(String::new, studio_core::shown);
        let folder = game.clone();
        row()
            .key(game.display().to_string())
            .role("button")
            .label(name_of(game))
            .w_full()
            .h(52.0)
            .px(14.0)
            .gap(12.0)
            .items_center()
            .focusable(true)
            .hover(look.hover)
            .child(look.solid(&icons::GAME, PURPLE, 26.0))
            .child(
                col()
                    .grow(1.0)
                    .w(0.0)
                    .child(line(&name_of(game), BODY, look.ink))
                    .child(line(&place, SMALL, look.muted)),
            )
            .child(icon(&icons::RIGHT, 14.0).color(look.faint).a11y_hidden())
            .on_press(move |studio: &mut Studio| studio.open_project(&folder))
    };
    page.child(
        col()
            .key("games")
            .mt(32.0)
            .w_full()
            .max_w(420.0)
            .px(20.0)
            .gap(7.0)
            .child(text("Your games").font(HEADING).color(look.muted).px(14.0))
            .child(look.group(games.iter().take(4).map(game))),
    )
}

fn body(studio: &Studio, shown: &Shown, look: &Look, cx: &Cx<Studio>, layer: &mut Vec<El>) -> El {
    let opened = &shown.opened;
    let inside = match &opened.content {
        Content::Text { page: Some(page), .. } if shown.is_page() => {
            document::page(page, studio, look)
                .key(shown.key())
                .on_scroll_offset(shown.hears_scroll())
                .on_mount_any(shown.goes_back())
        }
        Content::Text { lines, is_tiled, .. } => {
            let code = code(lines, shown.line, look)
                .key(shown.key())
                .on_scroll_offset(shown.hears_scroll())
                .on_mount_any(shown.goes_back());
            if *is_tiled {
                col()
                    .w_full()
                    .h_full()
                    .child(sprite::offer(
                        "This map was made with Tiled. Lumen can make one of its own of it.",
                        Command::FromTiled,
                        "Make it",
                        look,
                    ))
                    .child(col().w_full().grow(1.0).min_h(0.0).child(code))
            } else {
                code
            }
        }
        Content::Picture { pixels, .. } => match &shown.camera {
            Some(camera) => {
                let picture = preview::picture(pixels, camera, look);
                el().key(opened.file.path.clone()).w_full().h_full().child(picture)
            }
            None => el(),
        },
        Content::Sprite(editor) => match &shown.camera {
            Some(camera) => sprite::page(studio, editor, camera, look, cx, layer),
            None => el(),
        },
        Content::Map(editor) => match &shown.camera {
            Some(camera) => map::page(studio, editor, camera, look, cx, layer),
            None => el(),
        },
        Content::Tiles(editor) => match &shown.camera {
            Some(camera) => tiles::page(studio, editor, camera, look, cx),
            None => el(),
        },
        Content::Sound(sound) => sound::page(sound, look, cx).key(opened.file.path.clone()),
        Content::Nothing(why) => {
            let empty = look.empty(icon_of(&opened.file), "Nothing to show", why);
            col().key("nothing").w_full().h_full().center().pb(TALL).child(empty)
        }
    };
    row().key("body").w_full().grow(1.0).min_h(0.0).child(inside)
}

/// The lines of a text, with their numbers.
fn code(lines: &Rc<Vec<Line>>, marked: Option<usize>, look: &Look) -> El {
    let font = look.code;
    let digits = lines.len().to_string().len().max(2);
    let (rows, look) = (Rc::clone(lines), Look::of(look.is_dark));
    let content = col().key("lines").w_full().py(8.0).growth(GrowthSpec::default()).virtual_rows(
        lines.len(),
        font.line_height,
        |_: &Studio, at| Cow::Owned(at.to_string()),
        move |_: &Studio, at| {
            let number = format!("{:>digits$}", at + 1);
            let Line { words, parts } = &rows[at];
            let color = |(range, kind): &(Range<usize>, Syntax)| {
                Span::new(range.start, range.end).color(look.syntax.color(*kind))
            };
            let colors: Vec<Span> = parts.iter().map(color).collect();
            let is_marked = marked == Some(at);
            row()
                .w_full()
                .h(font.line_height)
                .px(16.0)
                .fill(if is_marked { look.red.back } else { Color::TRANSPARENT })
                .gap(18.0)
                .child(
                    text(number)
                        .font(font)
                        .color(if is_marked { look.red.ink } else { look.faint })
                        .a11y_hidden(),
                )
                .child(text(words.clone()).font(font).color(look.ink).spans(colors))
        },
    );
    col().w_full().h_full().scroll_xy().child(content)
}
