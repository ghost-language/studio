//! The panels beside the page: on the left, on the right and under it. A side has groups, and a
//! group has tabs, of which one is seen. Each tab can be pulled to another place.

pub mod details;
pub mod files;
mod game;
mod outline;
pub mod output;
mod preview;
mod problems;

use rune::{
    Cursor, Cx, Drag, El, PayloadHover, PayloadHoverPhase, Phase, PointerPress, ScrollSpec, Tx,
    col, el, icon, row, text,
};
use rune_kit::{MenuItem, context_menu};
use studio_core::{Dock, Panel, Spot};

use super::EDGE;
use super::toolbar::TALL;
use crate::commands::Command;
use crate::docks::{Seen, icon_of, name};
use crate::icons;
use crate::parts::at_once;
use crate::studio::Studio;
use crate::theme::*;

/// The least that a group has, in points, down a side and along the bottom.
const LEAST: [f32; 2] = [92.0, 200.0];
/// How near to an end of a group a panel is let go to get a place of its own there, as a part of
/// the group.
const NEAR: f32 = 0.3;
/// How far a side that is closed reaches into the page, for whoever moves a panel there.
const REACH: f32 = 84.0;

/// What is free beside what is in a panel. A row that can be pressed goes that far, and what is
/// in it begins another [`ROW`] further in.
const SHEET: f32 = 6.0;
const ROW: f32 = 8.0;

/// The least and the most that the bottom is tall.
const RANGE: [f32; 2] = [110.0, 560.0];
/// How tall the window is over the bottom at least, so that a page is left of it.
const ABOVE: f32 = 230.0;

/// What a panel has: buttons for its head and how wide they are, what is in it, and what stays
/// under that.
pub struct Inside {
    pub buttons: Vec<El>,
    pub wide: f32,
    pub body: El,
}

impl Inside {
    fn new(body: El) -> Inside {
        Inside { buttons: Vec::new(), wide: 0.0, body }
    }
}

/// What is the same for a whole side.
struct Side<'a> {
    studio: &'a Studio,
    look: &'a Look,
    dock: Dock,
}

/// The panels on the left, under the name of the app.
pub fn left(studio: &Studio, look: &Look, cx: &Cx<Studio>, layer: &mut Vec<El>) -> El {
    if !studio.can_open(Dock::Left) {
        return el();
    }
    let side = Side { studio, look, dock: Dock::Left };
    col()
        .key("sidebar")
        .w_full()
        .h_full()
        .child(files::top(look, cx).h(TALL))
        .child(row().w_full().grow(1.0).min_h(0.0).px(EDGE).pb(EDGE).child(side.groups(cx, layer)))
}

/// Those on the right.
pub fn right(studio: &Studio, look: &Look, cx: &Cx<Studio>, layer: &mut Vec<El>) -> El {
    if !studio.can_open(Dock::Right) {
        return el();
    }
    let side = Side { studio, look, dock: Dock::Right };
    row().w_full().h_full().px(EDGE).pb(EDGE).child(side.groups(cx, layer))
}

/// Those under the page.
pub fn bottom(studio: &Studio, look: &Look, cx: &Cx<Studio>, layer: &mut Vec<El>) -> El {
    let side = Side { studio, look, dock: Dock::Bottom };
    let room = |side| if studio.is_open(side) { 0.0 } else { EDGE };
    el().key("output-room")
        .w_full()
        .h(studio.output)
        .pl(room(Dock::Left))
        .pr(room(Dock::Right))
        .pb(EDGE)
        .child(side.groups(cx, layer))
        .child(taller().pin(Some(0.0), Some(0.0), Some(0.0), None))
}

/// The upper edge of the bottom, which makes it taller.
fn taller() -> El {
    el().key("output-grip").h(6.0).cursor(Cursor::ResizeNs).hit().on_drag(
        |studio: &mut Studio, drag: &mut Drag, _: &mut Tx| {
            if matches!(drag.phase, Phase::Down) {
                drag.data = studio.output;
            }
            let most = studio.height.get() - ABOVE;
            studio.output = (drag.data - drag.dy).clamp(RANGE[0], RANGE[1].min(most).max(RANGE[0]));
        },
    )
}

impl Side<'_> {
    fn is_across(&self) -> bool {
        self.dock == Dock::Bottom
    }

    fn key(&self, group: usize) -> String {
        format!("group {:?} {group}", self.dock)
    }

    /// Its groups, with something between each two to make one larger and the other smaller.
    fn groups(&self, cx: &Cx<Studio>, layer: &mut Vec<El>) -> El {
        let seen = self.studio.side(self.dock);
        let mut all = if self.is_across() { row() } else { col() };
        for (at, it) in seen.iter().enumerate() {
            if at > 0 {
                all = all.child(self.between(&seen[at - 1], it, cx));
            }
            let is_last = at + 1 == seen.len();
            let group = self.group(it, is_last, cx, layer);
            let room = el().grow(it.share).key(format!("room {}", it.at));
            let room = if self.is_across() { room.w(0.0).h_full() } else { room.w_full().h(0.0) };
            all = all.child(room.child(group));
        }
        all.w_full().h_full()
    }

    /// The gap between two groups, which can be moved.
    fn between(&self, one: &Seen, other: &Seen, cx: &Cx<Studio>) -> El {
        let (dock, is_across) = (self.dock, self.is_across());
        let long = |it: &Seen| {
            let size = cx.layout_size(&self.key(it.at)).unwrap_or_default();
            if is_across { size[0] } else { size[1] }
        };
        let (points, shares) = (long(one) + long(other), one.share + other.share);
        let (first, second) = (one.at, other.at);
        let least = LEAST[usize::from(is_across)] / points.max(1.0) * shares;
        let grip = el().key(format!("grip {:?} {first}", self.dock)).hit().on_drag(
            move |studio: &mut Studio, drag: &mut Drag, _: &mut Tx| {
                let Some(it) = studio.panels().groups(dock).get(first) else { return };
                if matches!(drag.phase, Phase::Down) {
                    drag.data = it.share;
                }
                let by = if is_across { drag.dx } else { drag.dy };
                let share = drag.data + by / points.max(1.0) * shares;
                let share = share.max(least).min(shares - least).max(0.1);
                let shares = [(first, share), (second, shares - share)];
                studio.settings.panels.share(dock, shares);
            },
        );
        if is_across {
            grip.w(EDGE).h_full().cursor(Cursor::ResizeEw)
        } else {
            grip.h(EDGE).w_full().cursor(Cursor::ResizeNs)
        }
    }

    fn group(&self, seen: &Seen, is_last: bool, cx: &Cx<Studio>, layer: &mut Vec<El>) -> El {
        let (studio, look) = (self.studio, self.look);
        let key = self.key(seen.at);
        let size = cx.layout_size(&key).unwrap_or_default();
        let mut inside = inside(studio, seen.shown, look, cx, layer);
        if self.is_across() && is_last {
            let close = |studio: &mut Studio, _: &mut Tx| studio.toggle(Dock::Bottom);
            let close = look.icon_button("close-output", &icons::CLOSE, "Hide the bottom", close);
            inside.buttons.push(close);
            inside.wide += 28.0;
        }
        let card = look
            .card(col().key(key.clone()).role("region").label(name(seen.shown)).w_full().h_full())
            .padding(1.0);
        let card = card.child(self.head(seen, &key, size, inside.buttons, inside.wide, cx, layer));
        // What is about the open file is another one's with the next.
        let of = match seen.shown {
            Panel::Files | Panel::Output | Panel::Problems | Panel::Game => "",
            _ => studio.shown_path(),
        };
        let body = col().key(format!("inside {} {of}", name(seen.shown))).w_full().h_full();
        let body = at_once(body.child(inside.body));
        let card = card
            .child(el().key("inside").w_full().grow(1.0).min_h(0.0).child(body))
            .children(self.mark(seen, &key, size, cx));
        self.takes(card, seen, &key, size, cx)
    }

    /// The band with the tabs. If there is no room for the names of all, only the tab that is
    /// seen has one.
    #[allow(clippy::too_many_arguments)]
    fn head(
        &self,
        seen: &Seen,
        key: &str,
        size: [f32; 2],
        buttons: Vec<El>,
        wide: f32,
        cx: &Cx<Studio>,
        layer: &mut Vec<El>,
    ) -> El {
        let look = self.look;
        let named = |it: &(usize, Panel)| {
            45.0 + rune::text::measure(name(it.1), &[], BODY, None).0
                + if badge(self.studio, it.1).is_some() { 24.0 } else { 0.0 }
        };
        let all: f32 = seen.panels.iter().map(named).sum();
        let is_tight = size[0] > 0.0 && all + wide + 10.0 > size[0];
        let tabs = seen.panels.iter().enumerate().map(|(at, (_, panel))| {
            let is_seen = *panel == seen.shown;
            self.tab(*panel, is_seen, at == 0, is_seen || !is_tight)
        });
        let tabs = row().key("panel-tabs").role("tablist").h_full().children(tabs);
        let tabs = tabs.children(self.gap(seen, key, cx));
        let tabs = match &self.studio.moving.menu {
            Some((panel, point)) if seen.panels.iter().any(|it| it.1 == *panel) => {
                menu(self.studio, *panel, *point, tabs, look, layer)
            }
            _ => tabs,
        };
        look.head().pr(5.0).child(tabs).child(el().grow(1.0).min_w(4.0)).children(buttons)
    }

    fn tab(&self, panel: Panel, is_seen: bool, is_first: bool, is_named: bool) -> El {
        let (look, label, image) = (self.look, name(panel), icon_of(panel));
        let color = if is_seen { look.ink } else { look.muted };
        let count = badge(self.studio, panel);
        let words = row()
            .gap(6.0)
            .items_center()
            .children(is_named.then(|| text(label).font(BODY).color(color)))
            .children(count.map(|it| {
                row()
                    .h(16.0)
                    .min_w(16.0)
                    .px(5.0)
                    .center()
                    .radius(8.0)
                    .fill(look.red.back)
                    .child(text(it).font(BADGE).color(look.red.ink))
            }));
        let words = if is_named { words } else { words.ml(-7.0) };
        let help = if is_named { String::new() } else { label.to_owned() };
        let ghost = Look::of(look.is_dark);
        let it = look
            .tab(image, words, color, is_seen, is_first)
            .key(label)
            .label(label)
            .on_press(move |studio: &mut Studio| {
                studio.turn_panel_to(panel);
                studio.keep_settings();
            })
            .on_secondary_press(move |studio: &mut Studio, point: PointerPress, _: &mut Tx| {
                studio.moving.menu = Some((panel, point));
            })
            .drag_payload(panel)
            .drag_preview(move |_: &Studio| held(panel, &ghost))
            .on_payload_drag_start(move |studio: &mut Studio, _, _| {
                studio.moving.held = Some(panel);
            })
            .on_payload_drag_end(|studio: &mut Studio, _, _| {
                studio.moving.held = None;
                studio.moving.spot = None;
            });
        if help.is_empty() { it } else { it.help(help) }
    }

    /// Where the tabs of a group end, from its left side.
    fn ends(&self, seen: &Seen, key: &str, cx: &Cx<Studio>) -> Vec<(f32, f32)> {
        let from = cx.layout(key).unwrap_or_default()[0];
        let place = |it: &(usize, Panel)| cx.layout_in(key, name(it.1));
        let places = seen.panels.iter().filter_map(place);
        places.map(|[x, _, wide, _]| (x - from, x - from + wide)).collect()
    }

    /// Has a group take the panels that are let go over it.
    fn takes(&self, card: El, seen: &Seen, key: &str, size: [f32; 2], cx: &Cx<Studio>) -> El {
        let place = Place {
            dock: self.dock,
            group: seen.at,
            tabs: self
                .ends(seen, key, cx)
                .into_iter()
                .zip(&seen.panels)
                .map(|(it, own)| (it, own.0))
                .collect(),
            size,
        };
        card.accepts_payload(|_: &Studio, it| it.is::<Panel>())
            .on_payload_hover(move |studio: &mut Studio, hover: &PayloadHover, _: &mut Tx| {
                let at = hover.point().filter(|_| hover.phase() != PayloadHoverPhase::Leave);
                let spot = at.map(|it| place.spot([it.x, it.y]));
                let panel = hover.payload().downcast_ref::<Panel>();
                studio.moving.spot = panel
                    .zip(spot)
                    .filter(|(panel, spot)| studio.panels().moves(**panel, *spot))
                    .map(|it| it.1);
            })
            .on_payload_drop_as(let_go)
    }

    /// The line between two tabs that a panel would go to.
    fn gap(&self, seen: &Seen, key: &str, cx: &Cx<Studio>) -> Option<El> {
        let Some(Spot::Tab { dock, group, at }) = self.studio.moving.spot else { return None };
        if (dock, group) != (self.dock, seen.at) {
            return None;
        }
        let ends = self.ends(seen, key, cx);
        let before = seen.panels.iter().position(|it| it.0 >= at);
        let x = match before {
            Some(at) => ends.get(at)?.0,
            None => ends.last()?.1,
        };
        let line = el().absolute(x - 2.0, 5.0).size(2.0, HEAD - 10.0).radius(1.0);
        Some(line.key("gap").fill(self.look.blue.ink))
    }

    /// The part of a group that a panel would have.
    fn mark(&self, seen: &Seen, key: &str, size: [f32; 2], cx: &Cx<Studio>) -> Option<El> {
        let _ = (key, cx);
        let spot = self.studio.moving.spot?;
        let [wide, tall] = size;
        let whole = [4.0, HEAD + 4.0, wide - 10.0, tall - HEAD - 10.0];
        let half = |is_after: bool| {
            let [x, y, w, h] = [4.0, 4.0, wide - 10.0, tall - 10.0];
            let by = if is_after { 0.5 } else { 0.0 };
            if self.is_across() { [x + w * by, y, w * 0.5, h] } else { [x, y + h * by, w, h * 0.5] }
        };
        let [x, y, w, h] = match spot {
            Spot::Tab { dock, group, .. } if (dock, group) == (self.dock, seen.at) => whole,
            Spot::Own { dock, at } if dock == self.dock && at == seen.at => half(false),
            Spot::Own { dock, at } if dock == self.dock && at == seen.at + 1 => {
                // The one under it has the place as well, and shows it if it is seen.
                let is_shown = self.studio.side(dock).iter().any(|it| it.at == at);
                if is_shown {
                    return None;
                }
                half(true)
            }
            _ => return None,
        };
        Some(marked(self.look).absolute(x, y).size(w.max(0.0), h.max(0.0)))
    }
}

/// What says where a panel would go.
fn marked(look: &Look) -> El {
    let blue = look.blue.ink;
    el().key("mark").radius(CONTROL).fill(blue.alpha(0.16)).border(1.5, blue.alpha(0.8))
}

/// The tab that is held, as it follows the pointer.
fn held(panel: Panel, look: &Look) -> El {
    let it = row()
        .h(30.0)
        .pl(10.0)
        .pr(12.0)
        .gap(7.0)
        .items_center()
        .child(icon(icon_of(panel), 14.0).color(look.ink))
        .child(text(name(panel)).font(BODY).color(look.ink));
    look.raise(it, CONTROL)
}

/// A panel is let go.
fn let_go(studio: &mut Studio, panel: &Panel, _: rune::PointerEvent, _: &mut Tx) {
    if let Some(spot) = studio.moving.spot.take() {
        studio.move_panel(*panel, spot);
    }
    studio.moving.held = None;
}

/// A group, for whoever moves a panel over it.
struct Place {
    dock: Dock,
    group: usize,
    /// Where each of its tabs is, and its place in the group.
    tabs: Vec<((f32, f32), usize)>,
    size: [f32; 2],
}

impl Place {
    /// Where a panel goes that is let go there: among the tabs, before the group or after it if
    /// that is near, and with the others otherwise.
    fn spot(&self, [x, y]: [f32; 2]) -> Spot {
        let (dock, group) = (self.dock, self.group);
        let end = self.tabs.last().map_or(0, |it| it.1 + 1);
        if y < HEAD {
            let after = self.tabs.iter().find(|((from, to), _)| x < (from + to) / 2.0);
            return Spot::Tab { dock, group, at: after.map_or(end, |it| it.1) };
        }
        let far = match dock {
            Dock::Bottom => x / self.size[0].max(1.0),
            _ => (y - HEAD) / (self.size[1] - HEAD).max(1.0),
        };
        if far < NEAR {
            Spot::Own { dock, at: group }
        } else if far > 1.0 - NEAR {
            Spot::Own { dock, at: group + 1 }
        } else {
            Spot::Tab { dock, group, at: end }
        }
    }
}

/// The sides that are closed, where a panel can be moved all the same: the one under the page, or
/// those beside it. They are over the page only while somebody holds one.
pub fn edges(studio: &Studio, look: &Look, is_under: bool) -> Vec<El> {
    if studio.moving.held.is_none() {
        return Vec::new();
    }
    let closed = Dock::ALL
        .into_iter()
        .filter(|it| !studio.is_open(*it) && (*it == Dock::Bottom) == is_under);
    let edge = |dock: Dock| {
        let spot = Spot::Own { dock, at: studio.panels().groups(dock).len() };
        let is_it = studio.moving.spot == Some(spot);
        let image = match dock {
            Dock::Left => &icons::SIDE_LEFT,
            Dock::Right => &icons::SIDE_RIGHT,
            Dock::Bottom => &icons::SIDE_BOTTOM,
        };
        let blue = look.blue.ink;
        let color = if is_it { blue } else { look.muted };
        let inside =
            row().w_full().h_full().center().radius(CARD).child(icon(image, 18.0).color(color));
        let inside = if is_it {
            inside.fill(blue.alpha(0.16)).border(1.5, blue.alpha(0.8))
        } else {
            inside.fill(look.shell.alpha(0.86)).border(1.0, look.edge)
        };
        let it = el().key(format!("edge {dock:?}")).padding(EDGE).child(inside);
        let it = match dock {
            Dock::Left => it.pin(Some(0.0), Some(0.0), None, Some(0.0)).w(REACH),
            Dock::Right => it.pin(None, Some(0.0), Some(0.0), Some(0.0)).w(REACH),
            Dock::Bottom => it.pin(Some(0.0), None, Some(0.0), Some(0.0)).h(REACH),
        };
        it.hit()
            .accepts_payload(|_: &Studio, it| it.is::<Panel>())
            .on_payload_hover(move |studio: &mut Studio, hover: &PayloadHover, _: &mut Tx| {
                let is_over = hover.phase() != PayloadHoverPhase::Leave;
                studio.moving.spot = is_over.then_some(spot);
            })
            .on_payload_drop_as(let_go)
    };
    closed.map(edge).collect()
}

/// What can be done with a panel, and which ones there are.
fn menu(
    studio: &Studio,
    panel: Panel,
    point: PointerPress,
    tabs: El,
    look: &Look,
    layer: &mut Vec<El>,
) -> El {
    let here = studio.panels().find(panel);
    let to = |words: &str, dock: Dock, image| {
        // By itself on that side it is there already.
        let spot = Spot::Own { dock, at: usize::MAX };
        MenuItem::new(words)
            .icon(image)
            .disabled(here.is_some_and(|it| it.0 == dock) && !studio.panels().moves(panel, spot))
            .on_select(move |studio: &mut Studio| {
                studio.moving.menu = None;
                studio.move_panel(panel, spot);
            })
    };
    let mut menu = context_menu("panel-menu", tabs, Some(point))
        .label("The panel")
        .min_width(210.0)
        .on_close(|studio: &mut Studio| studio.moving.menu = None)
        .item(to("Move to the left", Dock::Left, &icons::SIDE_LEFT))
        .item(to("Move to the right", Dock::Right, &icons::SIDE_RIGHT))
        .item(to("Move to the bottom", Dock::Bottom, &icons::SIDE_BOTTOM))
        .separator();
    for panel in Panel::ALL {
        let is_there = studio.panels().find(panel).is_some();
        menu = menu.item(MenuItem::new(name(panel)).checked(is_there).on_select(
            move |studio: &mut Studio| {
                studio.moving.menu = None;
                if is_there {
                    studio.settings.panels.hide(panel);
                    studio.keep_settings();
                } else {
                    studio.show_or_hide(panel);
                }
            },
        ));
    }
    let reset = Command::ResetPanels.item(studio);
    menu.separator().item(reset).build(&look.kit, layer)
}

/// How much there is that somebody should know of, on the tab of a panel.
fn badge(studio: &Studio, panel: Panel) -> Option<String> {
    let count =
        if panel == Panel::Problems { studio.problems.values().map(Vec::len).sum() } else { 0 };
    (count > 0).then(|| if count > 99 { "99+".to_owned() } else { count.to_string() })
}

fn inside(
    studio: &Studio,
    panel: Panel,
    look: &Look,
    cx: &Cx<Studio>,
    layer: &mut Vec<El>,
) -> Inside {
    match panel {
        Panel::Files => files::files(studio, look, layer),
        Panel::Output => output::output(studio, look),
        Panel::Problems => problems::problems(studio, look),
        Panel::Outline => Inside::new(sheet(panel, outline::outline(studio, look))),
        Panel::Details => Inside::new(sheet(panel, details::details(studio, look))),
        Panel::Colors => Inside::new(sheet(panel, within(details::colors(studio, look)))),
        Panel::Game => {
            let (inside, foot) = game::game(studio, look, layer);
            let all = col().w_full().h_full().child(sheet(panel, within(inside))).children(foot);
            Inside::new(all)
        }
        Panel::Preview => preview::preview(studio, look, cx),
    }
}

/// Something without rows that can be pressed.
fn within(inside: El) -> El {
    el().w_full().px(ROW).child(inside.w_full())
}

/// Something that scrolls if there is more of it than room.
fn sheet(panel: Panel, inside: El) -> El {
    col()
        .key(format!("sheet {}", name(panel)))
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .scroll(ScrollSpec::default())
        .child(el().w_full().px(SHEET).py(8.0).child(inside.w_full()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_panel_goes_among_the_tabs_beside_the_group_or_into_it() {
        let place = Place {
            dock: Dock::Right,
            group: 1,
            tabs: vec![((0.0, 80.0), 0), ((80.0, 160.0), 2)],
            size: [250.0, 435.0],
        };
        let tab = |at| Spot::Tab { dock: Dock::Right, group: 1, at };
        let own = |at| Spot::Own { dock: Dock::Right, at };
        // Over the tabs it depends on the middle of each.
        assert_eq!(place.spot([30.0, 10.0]), tab(0));
        assert_eq!(place.spot([50.0, 10.0]), tab(2));
        assert_eq!(place.spot([200.0, 10.0]), tab(3));
        assert_eq!(place.spot([30.0, 60.0]), own(1));
        assert_eq!(place.spot([30.0, 230.0]), tab(3));
        assert_eq!(place.spot([30.0, 420.0]), own(2));
        let place = Place { dock: Dock::Bottom, ..place };
        assert_eq!(place.spot([240.0, 100.0]), Spot::Own { dock: Dock::Bottom, at: 2 });
    }
}
