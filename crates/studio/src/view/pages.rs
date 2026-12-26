//! The pages beside each other, what is between them, and where a tab goes that is held over one.

use rune::{
    Cursor, Cx, Drag, DragPayload, El, PayloadHover, PayloadHoverPhase, Phase, PointerEvent, Tx, el,
};
use studio_core::{Edge, Gap};

use super::panels::files::Carried;
use super::panels::marked;
use super::tabs::{Held, key};
use super::{EDGE, page};
use crate::app::App;
use crate::pages::LEAST;
use crate::tabs::{Shown, To};
use crate::theme::*;

/// The key of the room that all of them share.
const ROOM: &str = "pages";
/// The key of what is in a page, without the room around it.
const INSIDE: &str = "inside";
/// How near to a side a tab is let go to get a page of its own there, as a part of the page.
const NEAR: f32 = 0.25;

pub fn pages(app: &App, look: &Look, cx: &mut Cx<App>, layer: &mut Vec<El>) -> El {
    let pages = app.tabs.pages();
    let room = cx.layout_size(ROOM).unwrap_or_default();
    let places = pages.places();
    let mut all = el().key(ROOM).w_full().h_full();
    for (pane, [x, y, wide, tall]) in places {
        // Whatever a page asks of the app is about itself while it is drawn.
        let before = app.tabs.mean(Some(pane));
        // What lies over the window is opened from the page that has the keys.
        let mut none = Vec::new();
        let layer = if app.tabs.is_here() { &mut *layer } else { &mut none };
        let inside = page::page(app, look, cx, layer);
        let key = app.tabs.scope();
        let it = takes(app, pane, &key, inside, look, cx);
        app.tabs.mean(before);
        let half = |is_inner: bool| if is_inner { EDGE / 2.0 } else { 0.0 };
        let last = 0.999;
        all = all.child(
            el().key(key)
                .absolute_frac(x, y)
                .w_frac(wide)
                .h_frac(tall)
                .pl(half(x > 0.0))
                .pr(half(x + wide < last))
                .pt(half(y > 0.0))
                .pb(half(y + tall < last))
                .child(it)
                .on_hover_change(move |app: &mut App, is_over, tx: &mut Tx| {
                    if is_over || app.tabs.over == Some(pane) {
                        app.tabs.over = is_over.then_some(pane);
                    }
                    tx.live_only();
                })
                // A press gives it the keys before it does anything else. One on a menu or a card
                // that lies over the page is none on the page.
                .on_any_press(move |app: &mut App, _, at: PointerEvent, tx: &mut Tx| {
                    let is_in = (0.0..at.w).contains(&at.x) && (0.0..at.h).contains(&at.y);
                    if is_in && app.tabs.over == Some(pane) {
                        app.press_page(pane, tx);
                    }
                }),
        );
    }
    let gaps = pages.gaps().into_iter().enumerate();
    all.children(gaps.map(|(at, gap)| between(at, &gap, room)))
}

/// What is between two that meet, which can be moved.
fn between(at: usize, gap: &Gap, room: [f32; 2]) -> El {
    let Gap { is_down, share, place: [x, y, wide, tall] } = *gap;
    let points = if is_down { room[1] * tall } else { room[0] * wide };
    let least = (LEAST / points.max(1.0)).min(0.5);
    let grip = el().key("grip").hit().on_drag(move |app: &mut App, drag: &mut Drag, _: &mut Tx| {
        if matches!(drag.phase, Phase::Down) {
            drag.data = share;
        }
        let by = if is_down { drag.dy } else { drag.dx };
        let share = drag.data + by / points.max(1.0);
        app.tabs.share(at, share.clamp(least, 1.0 - least));
    });
    let line = el().key(format!("between {at}"));
    // It is as wide as the gap, half of it on each side of where they meet.
    let (line, grip) = if is_down {
        (
            line.absolute_frac(x, y + tall * share).w_frac(wide).h(0.0),
            grip.w_full().h(EDGE).cursor(Cursor::ResizeNs),
        )
    } else {
        (
            line.absolute_frac(x + wide * share, y).h_frac(tall).w(0.0),
            grip.h_full().w(EDGE).cursor(Cursor::ResizeEw),
        )
    };
    let from = -EDGE / 2.0;
    let grip = if is_down { grip.absolute(0.0, from) } else { grip.absolute(from, 0.0) };
    line.child(grip)
}

/// The paths of the files that are held: that of a tab, or those from the list of files.
fn paths_of(payload: &DragPayload) -> Vec<&str> {
    if let Some(tab) = payload.downcast_ref::<Held>() {
        return vec![&*tab.0];
    }
    let held = payload.downcast_ref::<Carried>().into_iter().flat_map(|it| &it.0);
    held.filter(|it| !it.is_folder).map(|it| &*it.path).collect()
}

/// Has a page take the tabs and the files that are let go over it.
fn takes(app: &App, pane: u32, key_of_page: &str, page: El, look: &Look, cx: &Cx<App>) -> El {
    let from = cx.layout_in(key_of_page, INSIDE).unwrap_or_default();
    let end = |shown: &Shown| {
        let [x, _, wide, _] = cx.layout_in(key_of_page, &key(shown.path()))?;
        Some([x - from[0], x - from[0] + wide])
    };
    let ends: Vec<[f32; 2]> = app.tabs.all().iter().filter_map(end).collect();
    let size = [from[2], from[3]];
    let spot = app.moving.page.filter(|it| it.pane() == pane);
    let mark = spot.map(|it| mark(it, &ends, size, look));
    el().key(INSIDE)
        .w_full()
        .h_full()
        .child(page)
        .children(mark.into_iter().flatten())
        .accepts_payload(|_: &App, it: &DragPayload| !paths_of(it).is_empty())
        .on_payload_hover(move |app: &mut App, hover: &PayloadHover, _: &mut Tx| {
            let at = hover.point().filter(|_| hover.phase() != PayloadHoverPhase::Leave);
            let to = at.map(|it| place(pane, &ends, size, [it.x, it.y]));
            let path = paths_of(hover.payload()).first().copied();
            app.moving.page = to.zip(path).filter(|it| app.can_put(it.1, it.0)).map(|it| it.0);
        })
        .on_payload_drop(move |app: &mut App, payload, _, _: &mut Tx| {
            let to = app.moving.page.take();
            let paths = paths_of(payload);
            if let Some((path, to)) = paths.first().zip(to) {
                app.put_at(path, to);
                // The others are beside it.
                paths[1..].iter().for_each(|it| app.open_and_keep(it));
            }
        })
}

/// Where a tab goes that is let go at a point of a page: among its tabs, to a page of its own
/// where a side is near, and to the others at the end otherwise.
fn place(pane: u32, ends: &[[f32; 2]], size: [f32; 2], [x, y]: [f32; 2]) -> To {
    if y < HEAD {
        let at = ends.iter().position(|[from, to]| x < (from + to) / 2.0);
        return To::Tab { pane, at: at.unwrap_or(ends.len()) };
    }
    let across = x / size[0].max(1.0);
    let down = (y - HEAD) / (size[1] - HEAD).max(1.0);
    let sides = [
        (Edge::Left, across),
        (Edge::Right, 1.0 - across),
        (Edge::Top, down),
        (Edge::Bottom, 1.0 - down),
    ];
    let near = sides.into_iter().min_by(|one, other| one.1.total_cmp(&other.1));
    match near.filter(|it| it.1 < NEAR) {
        Some((edge, _)) => To::Own { pane, edge },
        None => To::Tab { pane, at: ends.len() },
    }
}

/// The part of the page that it would have, and the line between two tabs that it would go to.
fn mark(to: To, ends: &[[f32; 2]], [wide, tall]: [f32; 2], look: &Look) -> Vec<El> {
    let whole = [5.0, HEAD + 5.0, wide - 10.0, tall - HEAD - 10.0];
    let [x, y, w, h] = whole;
    let half = |[x, y, w, h]: [f32; 4]| {
        vec![marked(look).absolute(x, y).size(w.max(0.0), h.max(0.0)).inert()]
    };
    match to {
        To::Own { edge: Edge::Left, .. } => half([x, y, w / 2.0, h]),
        To::Own { edge: Edge::Right, .. } => half([x + w / 2.0, y, w / 2.0, h]),
        To::Own { edge: Edge::Top, .. } => half([x, y, w, h / 2.0]),
        To::Own { edge: Edge::Bottom, .. } => half([x, y + h / 2.0, w, h / 2.0]),
        To::Tab { at, .. } => {
            // Behind the last one is where it goes too that is let go in the middle of the page.
            let mut all = if at < ends.len() { Vec::new() } else { half(whole) };
            let edge = ends.get(at).map(|it| it[0]).or(ends.last().map(|it| it[1]));
            all.extend(edge.map(|it| {
                let line = el().key("gap").absolute(it - 1.0, 5.0).size(2.0, HEAD - 10.0);
                line.radius(1.0).fill(look.blue.ink).inert()
            }));
            all
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tab_goes_among_the_others_or_to_a_side() {
        let ends = [[0.0, 100.0], [100.0, 160.0]];
        let to = |x, y| place(3, &ends, [800.0, 636.0], [x, y]);
        let tab = |at| To::Tab { pane: 3, at };
        let own = |edge| To::Own { pane: 3, edge };
        assert_eq!([to(40.0, 9.0), to(60.0, 9.0), to(700.0, 9.0)], [tab(0), tab(1), tab(2)]);
        assert_eq!(to(400.0, 330.0), tab(2));
        assert_eq!(to(90.0, 330.0), own(Edge::Left));
        assert_eq!(to(760.0, 330.0), own(Edge::Right));
        assert_eq!(to(400.0, 60.0), own(Edge::Top));
        assert_eq!(to(400.0, 620.0), own(Edge::Bottom));
        // In a corner it is the side that is nearer.
        assert_eq!(to(10.0, 100.0), own(Edge::Left));
    }
}
