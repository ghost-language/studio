//! The page: the file that is open.

use std::borrow::Cow;
use std::rc::Rc;

use rune::{Cx, El, GrowthSpec, Tx, col, el, row, text};
use rune_kit::{Button, ButtonVariant};

use super::sidebar::icon_of;
use super::{EDGE, preview};
use crate::camera::Camera;
use crate::files::{Content, Opened};
use crate::icons;
use crate::parts::line;
use crate::studio::Studio;
use crate::theme::*;

/// How far what is on a page is from its edge.
const PAD: f32 = 20.0;
/// A head that is less wide than this has only icons on its buttons.
const NARROW: f32 = 480.0;

pub fn page(studio: &Studio, look: &Look, cx: &mut Cx<Studio>) -> El {
    if let Some(camera) = &studio.camera {
        camera.set_room(cx.layout_size("stage").unwrap_or_default());
    }
    let mut card = col().key("page").grow(1.0).min_h(0.0).w_full().child(head(studio, look, cx));
    if let Some(why) = &studio.problem {
        card = card.child(problem(why, look));
    }
    card = card.child(match &studio.opened {
        Some(opened) => body(opened, studio.camera.as_ref(), look),
        None => welcome(studio, look),
    });
    let left = if studio.sidebar.is_open() { 0.0 } else { EDGE };
    let right = if studio.shown_panel().is_open() { 0.0 } else { EDGE };
    row().w_full().h_full().pt(EDGE).pb(EDGE).pl(left).pr(right).child(look.card(card).h_full())
}

/// The name of the file, and what can be done with it.
fn head(studio: &Studio, look: &Look, cx: &mut Cx<Studio>) -> El {
    let mut head =
        row().key("head").w_full().h(66.0).pl(PAD).pr(14.0).gap(10.0).items_center().window_drag();
    if !studio.sidebar.is_open() {
        // The buttons of a window on a Mac are over the page then.
        let beside = (cx.titlebar_inset() - PAD).max(0.0);
        let button =
            look.icon_button("open-sidebar", &icons::SIDE_LEFT, "Show the files", |studio, _| {
                studio.sidebar.toggle();
            });
        head = head.child(button.ml(beside - 6.0));
    }
    if let Some(Opened { file, .. }) = &studio.opened {
        let folder = if file.folder().is_empty() { "The game's folder" } else { file.folder() };
        let names = col()
            .shrink()
            .min_w(0.0)
            .child(line(file.name(), TITLE, look.ink))
            .child(line(folder, SMALL, look.muted));
        head = head.child(look.tile(icon_of(file.kind))).child(names);
    }
    head = head.child(el().grow(1.0));
    let is_narrow = cx.layout_with("head", |[_, _, across, _]| across < NARROW).unwrap_or(false);
    if let Some(camera) = &studio.camera {
        head = head.child(preview::controls(camera, is_narrow, look));
    }
    if let (Some(project), Some(opened)) = (&studio.project, &studio.opened) {
        let path = project.place(&opened.file);
        let help = "Open it in the app that the system has for it";
        let act = move |studio: &mut Studio, tx: &mut Tx| studio.open_outside(&path, tx);
        head = head.child(if is_narrow {
            look.icon_button("open-outside", &icons::OPEN_OUTSIDE, help, act)
        } else {
            Button::new("Open")
                .icon(&icons::OPEN_OUTSIDE)
                .variant(ButtonVariant::Neutral)
                .help(help)
                .on_press(act)
                .build(&look.kit)
                .key("open-outside")
        });
    }
    if studio.opened.is_some() && !studio.shown_panel().is_open() {
        head = head.child(look.icon_button(
            "open-panel",
            &icons::SIDE_RIGHT,
            "Show what is known about the file",
            |studio, _| {
                studio.toggle_panel();
            },
        ));
    }
    head
}

/// What didn't work, until something does.
fn problem(why: &str, look: &Look) -> El {
    let words = text(why).font(BODY).color(look.red.ink).wrap().selectable(true);
    el().w_full().px(PAD).pb(12.0).child(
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
    let page = col().key("welcome").w_full().grow(1.0).center().pb(66.0);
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

fn body(opened: &Opened, camera: Option<&Camera>, look: &Look) -> El {
    let block = match &opened.content {
        Content::Text(lines) => code(lines, look),
        Content::Picture { pixels, .. } => match camera {
            Some(camera) => el().w_full().h_full().child(preview::picture(pixels, camera, look)),
            None => el(),
        },
        Content::Nothing(why) => {
            let empty = look.empty(icon_of(opened.file.kind), "Nothing to show", why);
            col().w_full().h_full().center().child(empty)
        }
    };
    let block =
        block.key(opened.file.path.clone()).radius(BLOCK).fill(look.block).clip_rounded(BLOCK);
    row().key("body").w_full().grow(1.0).min_h(0.0).px(PAD).pb(PAD).child(block)
}

/// The lines of a text, with their numbers.
fn code(lines: &Rc<Vec<String>>, look: &Look) -> El {
    let digits = lines.len().to_string().len().max(2);
    let (rows, ink, faint) = (Rc::clone(lines), look.ink, look.faint);
    let content = col().key("lines").w_full().py(12.0).growth(GrowthSpec::default()).virtual_rows(
        lines.len(),
        CODE.line_height,
        |_: &Studio, at| Cow::Owned(at.to_string()),
        move |_: &Studio, at| {
            let number = format!("{:>digits$}", at + 1);
            row()
                .h(CODE.line_height)
                .px(14.0)
                .gap(16.0)
                .child(text(number).font(CODE).color(faint).a11y_hidden())
                .child(text(rows[at].clone()).font(CODE).color(ink))
        },
    );
    col().w_full().h_full().scroll_xy().child(content)
}
