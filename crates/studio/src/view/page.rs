//! The page: the file that is open.

use std::path::PathBuf;

use rune::{Cx, El, Tx, col, el, icon, row, text};
use rune_kit::{Button, ButtonVariant};
use studio_core::Dock;

use super::panels::files::{icon_of, name_of};
use super::toolbar::TALL;
use super::{EDGE, code, docs, document, map, preview, song, sound, sprite, tabs, tiles};
use crate::commands::Command;
use crate::files::Content;
use crate::icons;
use crate::parts::{at_once, line};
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
        None => at_once(welcome(studio, look)),
    });
    let left = if studio.is_open(Dock::Left) { 0.0 } else { EDGE };
    let right = if studio.is_open(Dock::Right) { 0.0 } else { EDGE };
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
        Content::Text(editor) if shown.is_page() => match &editor.known().page {
            Some(page) => document::page(page, studio, look)
                .key(shown.key())
                .on_scroll_offset(shown.hears_scroll())
                .on_mount_any(shown.goes_back()),
            None => el(),
        },
        Content::Text(editor) => {
            let code = code::page(studio, shown, editor, look, cx);
            if editor.is_tiled {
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
        Content::Song(editor) => song::page(studio, editor, look, cx, layer),
        Content::Doc(reading) => docs::page(*reading, studio, look)
            .key(shown.key())
            .on_scroll_offset(shown.hears_scroll())
            .on_mount_any(shown.goes_back())
            .on_mount_any(docs::goes_to(*reading)),
        Content::Nothing(why) => {
            let empty = look.empty(icon_of(&opened.file), "Nothing to show", why);
            col().key("nothing").w_full().h_full().center().pb(TALL).child(empty)
        }
    };
    let page = col().key(format!("page of {}", shown.path())).w_full().h_full().child(inside);
    row().key("body").w_full().grow(1.0).min_h(0.0).child(at_once(page))
}
