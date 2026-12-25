//! The tabs of the files that are open, and what can be done with the one that is seen. They are
//! at the top of the page and no wider than it: what has no room is scrolled to.

use std::rc::Rc;

use rune::{Cx, Drag, El, Phase, PointerPress, ScrollFade, TextStyle, Tx, col, el, icon, row};
use rune_kit::{MenuItem, SegmentedControl, context_menu};

use super::panels::files::icon_of;
use super::{docs, preview};
use crate::app::App;
use crate::commands::Command;
use crate::explorer::{FileAct, Spot};
use crate::icons;
use crate::new_tab;
use crate::parts::{at_once, line};
use crate::tabs::Shown;
use crate::theme::*;

/// How large the button is that closes one, and how far the name before it can go.
const CLOSE: f32 = 18.0;
const NAME: f32 = 170.0;
/// How far the ends of the band fade where there are more.
const FADE: f32 = 18.0;
/// How far one is pulled before it goes anywhere.
const SLACK: f32 = 6.0;
/// A page that is less wide than this has fewer controls.
const NARROW: f32 = 460.0;

/// The key of a file's tab.
pub fn key(path: &str) -> String {
    format!("tab {path}")
}

/// The band over the page.
pub fn head(app: &App, look: &Look, cx: &Cx<App>, layer: &mut Vec<El>) -> El {
    let mut controls = row().pr(5.0).items_center();
    if let Some(camera) = app.camera() {
        controls =
            controls.child(preview::controls(camera, app.page_width() < NARROW, look).ml(6.0));
    }
    if app.reading().is_some() {
        controls = controls.child(docs::controls(app, look).ml(6.0));
    }
    if app.tabs.shown().is_some_and(Shown::has_page) {
        controls = controls.child(page_or_source(app, look).ml(6.0));
    }
    let controls = at_once(controls.key(format!("controls of {}", app.shown_path())));
    look.head().key("page-head").child(tabs(app, look, cx, layer)).child(controls)
}

fn tabs(app: &App, look: &Look, cx: &Cx<App>, layer: &mut Vec<El>) -> El {
    let all = app.tabs.all();
    let wide = |shown: &Shown| cx.layout_size(&key(shown.path())).map_or(0.0, |[across, _]| across);
    let widths: Rc<[f32]> = all.iter().map(wide).collect();
    let tab = |(at, shown): (usize, &Shown)| {
        // Two files can have the same name. Then their folders say which is which.
        let is_alone = |other: &Shown| {
            other.path() == shown.path() || other.opened.name() != shown.opened.name()
        };
        let is_seen = at == app.tabs.at();
        tab(shown, is_seen, !all.iter().all(is_alone), Rc::clone(&widths), at, look)
    };
    let strip = row()
        .key("tabs")
        .role("tablist")
        .label("Open files")
        .shrink()
        .h_full()
        .scroll_x()
        .scroll_fade(ScrollFade::strength(FADE))
        .scroll_margin(FADE + 4.0)
        .on_wheel_any(|mut wheel, tx| {
            // A wheel that only goes up and down goes along them.
            if wheel.dx == 0.0 {
                wheel.dx = std::mem::take(&mut wheel.dy);
            }
            tx.forward_wheel_event_to("tabs", wheel);
            true
        })
        .child(row().children(all.iter().enumerate().map(tab)));
    let plus = look.command_button("new-tab", Command::NewTab, app).ml(4.0);
    let plus = row().h_full().items_center().child(plus);
    // Beside the last one is room for the next, as in a browser.
    let rest = el().key("rest-of-tabs").grow(1.0).h_full().on_double_press(
        |app: &mut App, tx: &mut Tx| {
            app.open_new_tab(tx);
        },
    );
    let place = row().grow(1.0).w(0.0).h_full();
    let Some((path, point)) = app.tab_menu.clone() else {
        return place.child(strip).child(plus).child(rest);
    };
    let act = |name: &str, act: fn(&mut App, &str, &mut Tx)| {
        let path = path.clone();
        MenuItem::new(name).on_select_tx(move |app: &mut App, tx: &mut Tx| {
            app.tab_menu = None;
            act(app, &path, tx);
        })
    };
    let at = all.iter().position(|it| it.path() == path).unwrap_or_default();
    let is_seen = at == app.tabs.at();
    let is_kept = all.get(at).is_some_and(|it| it.is_kept);
    let mut close = act("Close", |app, path, _| app.close_file(path));
    if let Some(keys) = Command::CloseFile.keys().filter(|_| is_seen) {
        close = close.shortcut(keys);
    }
    let is_own = all.get(at).is_some_and(|it| new_tab::is_own(it.path()));
    let mut menu = context_menu("tab-menu", strip, Some(point))
        .label("The file")
        .min_width(210.0)
        .on_close(|app: &mut App| app.tab_menu = None)
        .item(close)
        .item(
            act("Close the others", |app, path, _| app.close_others(path)).disabled(all.len() < 2),
        )
        .item(
            act("Close those to the right", |app, path, _| app.close_after(path))
                .disabled(at + 1 >= all.len()),
        )
        .item(act("Close all", |app, _, _| app.close_all()))
        .separator()
        .item(act("Keep open", |app, path, _| app.tabs.keep(path)).disabled(is_kept));
    if !is_own {
        let spot = Spot::file(&path);
        menu = menu
            .separator()
            .item(FileAct::CopyPath.item(&spot))
            .item(FileAct::CopyWholePath.item(&spot))
            .separator()
            .item(FileAct::Rename.item(&spot))
            .item(FileAct::Reveal.item(&spot))
            .item(FileAct::Outside.item(&spot));
    }
    place.child(menu.build(&look.kit, layer).shrink()).child(plus).child(rest)
}

fn tab(
    shown: &Shown,
    is_seen: bool,
    is_told: bool,
    widths: Rc<[f32]>,
    at: usize,
    look: &Look,
) -> El {
    let (file, title) = (&shown.opened.file, shown.opened.name());
    let next = if shown.is_doc() { "page" } else { "file" };
    let color = match (is_seen, shown.is_kept) {
        (true, true) => look.ink,
        (true, false) => look.soft,
        (false, _) => look.muted,
    };
    let font = TextStyle { italic: !shown.is_kept, ..BODY };
    let more = if shown.is_kept {
        String::new()
    } else {
        format!("\nIt makes way for the next {next}. Double-click to keep it.")
    };
    let path = if new_tab::is_own(&file.path) { title } else { &file.path };
    let mut name = row().gap(6.0).items_center();
    name = name.child(col().max_w(NAME).child(line(title, font, color)));
    if is_told && !shown.is_doc() && !file.folder().is_empty() {
        name = name.child(col().max_w(NAME).child(line(file.folder(), SMALL, look.faint)));
    }
    let closed = file.path.clone();
    let close = row()
        .key("close")
        .role("button")
        .label(format!("Close {title}"))
        .size(CLOSE, CLOSE)
        .center()
        .radius(5.0)
        .hover(look.select)
        .child(icon(&icons::CLOSE, 13.0).color(look.muted))
        .on_press(move |app: &mut App| app.close_file(&closed));
    // Elsewhere it is there only under the pointer, and its room is kept. A dot is there instead
    // while something isn't saved.
    let is_changed = shown.is_changed();
    let close = if is_seen && !is_changed { close } else { close.group_opacity(0.0, 1.0) };
    let dot = is_changed.then(|| {
        let dot = el().size(8.0, 8.0).radius(4.0).fill(look.soft);
        let dot = row().absolute(0.0, 0.0).size(CLOSE, CLOSE).center().child(dot);
        dot.key("unsaved").label("Not saved").group_opacity(1.0, 0.0)
    });
    let close = el().size(CLOSE, CLOSE).children(dot).child(close);
    let mut it = look
        .tab(icon_of(file), name, color, is_seen, at == 0)
        .key(key(&file.path))
        .label(path.to_owned())
        .help(format!("{path}{more}"))
        .pr(6.0)
        .hover_group_pointer()
        .child(close);
    if is_seen {
        // What is new in the tab that is seen brings all of it into view.
        let name = key(&file.path);
        let seen = el().key("seen").absolute(0.0, 0.0).size(0.0, 0.0);
        it = it.child(seen.on_mount_any(move |tx| tx.scroll_into_view(name.clone())));
    }
    let [show, keep, shut, menu, pull] = std::array::from_fn(|_| file.path.clone());
    it.on_press(move |app: &mut App| app.go_to_tab(&show))
        .on_double_press(move |app: &mut App| app.tabs.keep(&keep))
        .on_middle_press(move |app: &mut App| app.close_file(&shut))
        .on_secondary_press(move |app: &mut App, point: PointerPress, _: &mut Tx| {
            app.tab_menu = Some((menu.clone(), point));
        })
        .on_drag(move |app: &mut App, drag: &mut Drag, tx: &mut Tx| {
            if matches!(drag.phase, Phase::Down) {
                drag.data = at as f32;
                return;
            }
            let from = drag.data as usize;
            let to = if drag.cancelled() {
                from
            } else if drag.dx.abs() > SLACK {
                place_of(&widths, at, from, drag.dx)
            } else {
                return;
            };
            if to != app.tabs.at() {
                app.tabs.move_to(to);
                tx.scroll_into_view(key(&pull));
            }
        })
}

/// Where a tab goes that began at `from`, is at `at` now, and is pulled as far as `by`: past every
/// other one whose middle it has reached.
fn place_of(widths: &[f32], at: usize, from: usize, by: f32) -> usize {
    let mut others = widths.to_vec();
    if at >= others.len() {
        return at;
    }
    let own = others.remove(at);
    let start: f32 = others.iter().take(from).sum();
    let (left, right) = (start + by, start + by + own);
    let mut edge = 0.0;
    let is_passed = |(place, wide): (usize, &f32)| {
        // Those after it began behind it.
        let middle = edge + wide / 2.0 + if place >= from { own } else { 0.0 };
        edge += wide;
        if place >= from { right > middle } else { left > middle }
    };
    others.iter().enumerate().map(is_passed).filter(|&is_passed| is_passed).count()
}

/// Whether Markdown is shown as a page or as it was written.
fn page_or_source(app: &App, look: &Look) -> El {
    SegmentedControl::new(&["Preview", "Source"], Some(usize::from(app.is_source())))
        .key("page-or-source")
        .label("How it is shown")
        .icons(&[Some(&icons::EYE), Some(&icons::SOURCE)])
        .icon_size(14.0)
        .icon_only(true)
        .fit()
        .on_pick(|app: &mut App, at, _| app.show_source(at == 1))
        .build(&look.kit)
        .help_keys(Command::Source.keys())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tab_goes_past_those_whose_middle_it_reaches() {
        let widths = [100.0, 60.0, 200.0];
        assert_eq!(place_of(&widths, 0, 0, 20.0), 0);
        assert_eq!(place_of(&widths, 0, 0, 31.0), 1);
        assert_eq!(place_of(&widths, 0, 0, 150.0), 1);
        assert_eq!(place_of(&widths, 0, 0, 161.0), 2);
        assert_eq!(place_of(&widths, 2, 2, -29.0), 2);
        assert_eq!(place_of(&widths, 2, 2, -31.0), 1);
        assert_eq!(place_of(&widths, 2, 2, -120.0), 0);
        // It has gone past the second already, and comes back.
        assert_eq!(place_of(&[60.0, 100.0, 200.0], 1, 0, 40.0), 1);
        assert_eq!(place_of(&[60.0, 100.0, 200.0], 1, 0, 10.0), 0);
    }
}
