//! The toolbar, which goes over the page and the panel, and the buttons for the sides.
//!
//! Nothing in it moves when a side opens or closes, but for the name of the file, which goes
//! with the page. The buttons for the sides are drawn once and stay where they are, so that
//! what is under the pointer after a press is what was there before it.

use rune::{Cx, El, Tx, col, el, row};
use rune_kit::{Button, ButtonVariant, SegmentedControl};

use super::{EDGE, preview, sidebar::icon_of};
use crate::commands::Command;
use crate::files::{Content, Opened};
use crate::icons;
use crate::parts::line;
use crate::studio::Studio;
use crate::theme::*;

/// How tall it is, and what is at the top of the sidebar.
pub const TALL: f32 = 50.0;
/// The button for the sidebar.
const BUTTON: f32 = 28.0;
/// A toolbar that is less wide than this has only icons on its buttons.
const NARROW: f32 = 520.0;

/// Where the button for the sidebar ends. On a Mac it is beside the buttons of the window.
pub fn after_button(cx: &Cx<Studio>) -> f32 {
    before_button(cx) + BUTTON
}

fn before_button(cx: &Cx<Studio>) -> f32 {
    10.0_f32.max(cx.titlebar_inset() + 8.0)
}

/// The button that shows and hides the files. It lies over the window, in the same place
/// whether they are shown or not.
pub fn sidebar_button(studio: &Studio, look: &Look, cx: &Cx<Studio>) -> El {
    look.command_button("toggle-sidebar", Command::Files, studio)
        .absolute(before_button(cx), (TALL - BUTTON) / 2.0)
}

pub fn toolbar(studio: &Studio, look: &Look, cx: &Cx<Studio>) -> El {
    let (left, beside) = if studio.sidebar.is_open() {
        (6.0, studio.sidebar.width())
    } else {
        (after_button(cx) + 12.0, 0.0)
    };
    let mut bar = row()
        .key("toolbar")
        .w_full()
        .h(TALL)
        .pl(left)
        .pr(EDGE + 2.0)
        .gap(10.0)
        .items_center()
        .window_drag();
    if studio.project.is_none() {
        return bar;
    }
    let is_narrow = studio.width.get() - beside < NARROW;
    if let Some(Opened { file, content }) = &studio.opened {
        let mut names = row().shrink().min_w(0.0).gap(8.0).items_center();
        names = names.child(col().child(line(file.name(), TITLE, look.ink)).shrink().min_w(0.0));
        if !file.folder().is_empty() && !is_narrow {
            names = names
                .child(col().child(line(file.folder(), SMALL, look.faint)).shrink().min_w(0.0));
        }
        bar = bar.child(look.tile(icon_of(file))).child(names).child(el().grow(1.0));
        if let Some(camera) = &studio.camera {
            bar = bar.child(preview::controls(camera, is_narrow, look));
        }
        if let Content::Text { page: Some(_), .. } = content {
            bar = bar.child(page_or_source(studio, is_narrow, look));
        }
    } else {
        bar = bar.child(el().grow(1.0));
    }
    let sides = row()
        .items_center()
        .gap(2.0)
        .child(look.command_button("open-outside", Command::OpenOutside, studio))
        .child(look.command_button("toggle-output", Command::Output, studio))
        .child(look.command_button("toggle-panel", Command::Details, studio));
    bar.child(sides).child(play(studio, is_narrow, look))
}

/// The button that runs the game, and stops it. It is as wide for one as for the other.
fn play(studio: &Studio, is_narrow: bool, look: &Look) -> El {
    let (command, variant) = if studio.is_running() {
        (Command::Stop, ButtonVariant::Neutral)
    } else {
        (Command::Play, ButtonVariant::Contrast)
    };
    let name = command.name(studio);
    let button = Button::new(if is_narrow { "" } else { name })
        .icon(command.icon())
        .variant(variant)
        .on_press(move |studio: &mut Studio, tx: &mut Tx| command.run(studio, tx))
        .build(&look.kit)
        .key("play")
        .label(name)
        .help(name)
        .w(if is_narrow { 34.0 } else { 74.0 });
    button.help_keys(command.keys())
}

/// Whether Markdown is shown as a page or as it was written.
fn page_or_source(studio: &Studio, is_narrow: bool, look: &Look) -> El {
    SegmentedControl::new(&["Preview", "Source"], Some(usize::from(studio.is_source)))
        .key("page-or-source")
        .label("How it is shown")
        .icons(&[Some(&icons::EYE), Some(&icons::SOURCE)])
        .icon_size(14.0)
        .icon_only(is_narrow)
        .fit()
        .on_pick(|studio: &mut Studio, at, _| studio.is_source = at == 1)
        .build(&look.kit)
        .help_keys(Command::Source.keys())
}
