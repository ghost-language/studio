//! The page: the file that is open.

use std::borrow::Cow;
use std::ops::Range;
use std::rc::Rc;

use rune::{Cx, El, GrowthSpec, Span, Tx, col, el, row, text};
use rune_kit::syntax::Syntax;
use rune_kit::{Button, ButtonVariant};

use super::sidebar::icon_of;
use super::toolbar::TALL;
use super::{EDGE, document, preview};
use crate::files::{Content, Line, Opened};
use crate::icons;
use crate::studio::Studio;
use crate::theme::*;

/// How far what is on a page is from its edge.
const PAD: f32 = 14.0;

pub fn page(studio: &Studio, look: &Look, cx: &mut Cx<Studio>) -> El {
    if let Some(camera) = &studio.camera {
        camera.set_room(cx.layout_size("stage").unwrap_or_default());
    }
    let mut card = col().key("page").grow(1.0).min_h(0.0).w_full();
    if let Some(why) = &studio.problem {
        card = card.child(problem(why, look));
    }
    card = card.child(match &studio.opened {
        Some(opened) => body(studio, opened, look),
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
        return page.child(look.empty(&icons::FILE, "No file is open", "Choose one on the left."));
    }
    let button = Button::new("Open a game")
        .icon(&icons::FOLDER_OPEN)
        .variant(ButtonVariant::Contrast)
        .on_press(|studio: &mut Studio, tx: &mut Tx| studio.ask_for_project(tx))
        .build(&look.kit);
    page.child(look.empty(
        &icons::FOLDER,
        "No game is open",
        "A game is a folder with a main.gs in it.",
    ))
    .child(button.mt(16.0))
}

fn body(studio: &Studio, opened: &Opened, look: &Look) -> El {
    let shown = match &opened.content {
        Content::Text { page: Some(page), .. } if !studio.is_source => {
            document::page(page, studio, look).key(format!("{} as a page", opened.file.path))
        }
        Content::Text { lines, .. } => code(lines, look).key(opened.file.path.clone()),
        Content::Picture { pixels, .. } => match &studio.camera {
            Some(camera) => {
                let picture = preview::picture(pixels, camera, look);
                el().key(opened.file.path.clone()).w_full().h_full().child(picture)
            }
            None => el(),
        },
        Content::Nothing(why) => {
            let empty = look.empty(icon_of(&opened.file), "Nothing to show", why);
            col().key("nothing").w_full().h_full().center().pb(TALL).child(empty)
        }
    };
    row().key("body").w_full().grow(1.0).min_h(0.0).child(shown)
}

/// The lines of a text, with their numbers.
fn code(lines: &Rc<Vec<Line>>, look: &Look) -> El {
    let digits = lines.len().to_string().len().max(2);
    let (rows, look) = (Rc::clone(lines), Look::of(look.is_dark));
    let content = col().key("lines").w_full().py(14.0).growth(GrowthSpec::default()).virtual_rows(
        lines.len(),
        CODE.line_height,
        |_: &Studio, at| Cow::Owned(at.to_string()),
        move |_: &Studio, at| {
            let number = format!("{:>digits$}", at + 1);
            let Line { words, parts } = &rows[at];
            let color = |(range, kind): &(Range<usize>, Syntax)| {
                Span::new(range.start, range.end).color(look.syntax.color(*kind))
            };
            let colors: Vec<Span> = parts.iter().map(color).collect();
            row()
                .h(CODE.line_height)
                .px(16.0)
                .gap(18.0)
                .child(text(number).font(CODE).color(look.faint).a11y_hidden())
                .child(text(words.clone()).font(CODE).color(look.ink).spans(colors))
        },
    );
    col().w_full().h_full().scroll_xy().child(content)
}
