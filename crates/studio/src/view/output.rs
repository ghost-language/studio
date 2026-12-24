//! The output: what the game that runs has printed, under the page.

use std::borrow::Cow;

use rune::{
    Cursor, Drag, El, GrowthSpec, Key, KeyEvent, Phase, ScrollSpec, Span, Tx, col, el, icon, row,
    text,
};
use rune_kit::TextInput;
use studio_core::End;
use studio_core::print::{Item, Note, NoteKind, Said, place_in};

use super::{EDGE, report};
use crate::icons;
use crate::studio::Studio;
use crate::theme::*;

/// The least and the most that it is tall.
const RANGE: [f32; 2] = [110.0, 560.0];
/// How tall the window is over the output at least, so that a page is left of it.
const ABOVE: f32 = 230.0;

pub fn output(studio: &Studio, look: &Look) -> El {
    let card = look.card(col().key("output").w_full().h_full());
    let left = if studio.sidebar.is_open() { 0.0 } else { EDGE };
    el().key("output-room").w_full().h(studio.output).pl(left).pr(EDGE).pb(EDGE).child(
        card.padding(1.0)
            .child(head(studio, look))
            .child(lines(studio, look))
            .children(typed(studio, look))
            .child(grip()),
    )
}

/// Its upper edge, which makes it taller.
fn grip() -> El {
    el().key("output-grip")
        .pin(Some(0.0), Some(0.0), Some(0.0), None)
        .h(6.0)
        .cursor(Cursor::ResizeNs)
        .hit()
        .on_drag(|studio: &mut Studio, drag: &mut Drag, _: &mut Tx| {
            if matches!(drag.phase, Phase::Down) {
                drag.data = studio.output;
            }
            let most = studio.height.get() - ABOVE;
            studio.output = (drag.data - drag.dy).clamp(RANGE[0], RANGE[1].min(most).max(RANGE[0]));
        })
}

fn head(studio: &Studio, look: &Look) -> El {
    let (state, color) = match (&studio.end, studio.is_running()) {
        (_, true) => ("Running", look.green.ink),
        (Some(End::Well), _) => ("Ended", look.faint),
        (Some(End::Stopped), _) => ("Stopped", look.faint),
        (Some(End::Failed), _) => ("Ended with an error", look.red.ink),
        (None, _) => ("", look.faint),
    };
    let has_lines = !studio.printed.is_empty();
    let name = text("Output").font(BODY).color(look.ink);
    look.head()
        .key("output-head")
        .pr(5.0)
        .child(look.tab(&icons::OUTPUT, name, look.ink, true, true).label("Output").mr(12.0))
        .child(text(state).font(SMALL).color(color).key("run-state"))
        .child(el().grow(1.0))
        .child(
            look.icon_button("copy-output", &icons::COPY, "Copy all of it", |studio, tx| {
                tx.copy(studio.printed.text());
            })
            .disabled(!has_lines),
        )
        .child(
            look.icon_button("clear-output", &icons::CLEAR, "Clear", |studio, _| {
                studio.printed.clear();
            })
            .disabled(!has_lines),
        )
        .child(look.icon_button("close-output", &icons::CLOSE, "Hide the output", |studio, _| {
            studio.toggle_output();
        }))
}

fn lines(studio: &Studio, look: &Look) -> El {
    if studio.printed.is_empty() {
        let words = if studio.is_running() {
            "It hasn't printed anything yet."
        } else {
            "What the game prints is shown here."
        };
        let words = text(words).font(BODY).color(look.faint);
        return row().w_full().grow(1.0).px(14.0).pt(10.0).child(words);
    }
    let look = Look::of(look.is_dark);
    let rows = col().key("printed").w_full().growth(GrowthSpec::default()).virtual_rows(
        studio.printed.len(),
        look.output.line_height,
        |studio: &Studio, at| Cow::Owned(name(studio.printed.get(at).map_or(0, |it| it.0))),
        move |studio: &Studio, at| match studio.printed.get(at) {
            Some((_, Item::Line(said))) => line(said, &look),
            Some((at, Item::Report { report, .. })) => report::report(at, report, &look),
            Some((_, Item::Note(note))) => self::note(note, &look),
            None => el(),
        },
    );
    col()
        .key(LINES)
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        // A report is read from its start, so its end isn't followed.
        .scroll(ScrollSpec { stick_bottom: !studio.printed.ends_with_report() })
        .child(col().w_full().py(8.0).child(rows))
}

/// The key of what scrolls.
pub const LINES: &str = "output-lines";

/// The line that is typed for the game to run, while it does.
fn typed(studio: &Studio, look: &Look) -> Option<El> {
    studio.live.as_ref().filter(|live| live.has_begun() && !live.has_ended())?;
    let on_key = |studio: &mut Studio, key: &KeyEvent, tx: &mut Tx| {
        match key.key {
            Key::Enter => studio.run_line(tx),
            Key::Up => studio.turn_line(true),
            Key::Down => studio.turn_line(false),
            _ => return false,
        }
        true
    };
    let input = TextInput::new(&studio.line)
        .label("A line of Ghost for the game to run")
        .placeholder("Run a line of Ghost in the game")
        .plain()
        .width(None)
        .height(34.0)
        .text_style(look.output)
        .on_edit(|studio: &mut Studio| &mut studio.line)
        .on_key_preview(on_key)
        .build(&look.kit)
        .key("line");
    let mark = icon(&icons::CHEVRON_RIGHT, 13.0).color(look.blue.ink).a11y_hidden();
    Some(
        row()
            .key("line-room")
            .w_full()
            .h(35.0)
            .pl(11.0)
            .items_center()
            .border_sides([1.0, 0.0, 0.0, 0.0], look.line)
            .child(mark)
            .child(el().grow(1.0).w(0.0).child(input)),
    )
}

/// Something that is not from the game, with a mark for what it is.
fn note(note: &Note, look: &Look) -> El {
    let (image, color, ink) = match note.kind {
        NoteKind::Good => (&icons::RELOADED, look.green.ink, look.muted),
        NoteKind::Careful => (&icons::HELP, look.amber.ink, look.muted),
        NoteKind::Typed => (&icons::CHEVRON_RIGHT, look.blue.ink, look.ink),
        NoteKind::Answer => (&icons::LEFT, look.faint, look.prose),
    };
    let tall = look.output.line_height;
    let mark = row().w(14.0).h(tall).center().child(icon(image, 11.0).color(color).a11y_hidden());
    let mut words = text(note.words.clone()).font(look.output).color(ink).wrap();
    if let Some(place) = &note.place {
        let link = Span::new(place.words.start, place.words.end)
            .color(look.blue.ink)
            .underline(look.blue.ink);
        words = words.spans(vec![link]);
    } else {
        words = words.selectable(true);
    }
    let it = row()
        .w_full()
        .px(14.0)
        .gap(7.0)
        .child(mark)
        .child(col().grow(1.0).w(0.0).child(words.w_full().min_h(tall)));
    let Some(place) = note.place.clone() else { return it };
    it.role("link")
        .label(format!("Go to {}", &note.words[place.words.clone()]))
        .cursor(Cursor::Pointer)
        .focusable(true)
        .on_press(move |studio: &mut Studio, tx: &mut Tx| studio.go_to(&place, tx))
}

/// The key of what was printed as the `at`th thing since the app began.
pub fn name(at: usize) -> String {
    format!("said-{at}")
}

/// A line. The place that a plain report speaks of is a link to it.
fn line(said: &Said, look: &Look) -> El {
    let it = row().w_full().px(14.0);
    let words = &said.line.words;
    let place = said.is_error.then(|| place_in(words)).flatten();
    let color = if said.is_error { look.soft } else { look.prose };
    let mut inside = report::code(&said.line, color, look);
    if let Some(place) = &place {
        let link = Span::new(place.words.start, place.words.end)
            .color(look.blue.ink)
            .underline(look.blue.ink);
        inside = text(words.clone()).font(look.output).color(look.muted).spans(vec![link]);
    }
    let inside = inside.wrap().w_full().min_h(look.output.line_height);
    let Some(place) = place else {
        return it.child(col().grow(1.0).w(0.0).child(inside.selectable(true)));
    };
    it.child(col().grow(1.0).w(0.0).child(inside))
        .role("link")
        .label(format!("Go to {}", &words[place.words.clone()]))
        .cursor(Cursor::Pointer)
        .focusable(true)
        .on_press(move |studio: &mut Studio, tx: &mut Tx| studio.go_to(&place, tx))
}
