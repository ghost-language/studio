//! The layers, to the left of the map, with what is to be known of the one that is worked on.

use rune::{Color, Drag, El, Phase, PointerPress, ScrollSpec, Tx, col, el, icon, row, text};
use rune_kit::{Button, ButtonVariant, MenuItem, TextInput, context_menu};
use studio_core::map::{Collision, Content, MOST_TILES, MapLayer, MapObject, MapValue};

use super::{act_item, color_of, popup_menu, tile_items};
use crate::icons;
use crate::map_act::{MapAct, resize};
use crate::maps::{MapEditor, MapPopup};
use crate::parts::line;
use crate::studio::Studio;
use crate::theme::*;
use crate::view::field::field;
use crate::view::sprite::{Number, drop_down, number};

/// How wide they are, and how tall one is.
const WIDE: f32 = 204.0;
const ROW: f32 = 28.0;
const PAD: f32 = 10.0;

pub fn layers(studio: &Studio, editor: &MapEditor, look: &Look, layer: &mut Vec<El>) -> El {
    let map = editor.map();
    // The uppermost is the first one.
    let rows = (0..map.layers.len()).rev().map(|at| layer_row(studio, editor, look, at));
    let none = map.layers.is_empty().then(|| {
        let words = "The map has no layers yet. Add one with the plus.";
        text(words).font(SMALL).color(look.muted).wrap().px(PAD).py(8.0)
    });
    let list = col().key("layer-list").w_full().px(5.0).py(5.0).gap(1.0).children(rows);
    let list = menu(studio, look, list.children(none), layer);
    let about = editor.document.at_layer().map(|it| match &it.content {
        Content::Tiles { collision, .. } => of_tiles(studio, editor, look, it, *collision, layer),
        Content::Objects(_) => of_objects(editor, look, it),
    });
    col()
        .key("layers")
        .w(WIDE)
        .h_full()
        .fill(look.page)
        .border_sides([0.0, 1.0, 0.0, 0.0], look.line)
        .child(head(studio, look, layer))
        .child(
            col()
                .key("layers-scroll")
                .w_full()
                .grow(1.0)
                .min_h(0.0)
                .scroll(ScrollSpec::default())
                .child(list)
                .children(about),
        )
}

fn head(studio: &Studio, look: &Look, layer: &mut Vec<El>) -> El {
    let trigger = look.icon_button("new-layer", &icons::PLUS, "New layer", |_, _| {});
    let menu = popup_menu(studio, "new-layer", MapPopup::NewLayer, trigger).min_width(210.0);
    let menu = tile_items(studio, menu.group_label("Tiles from"), |studio, path| {
        studio.add_layer(Some(path));
    });
    let menu = menu.separator().item(act_item(studio, MapAct::Objects));
    row()
        .w_full()
        .h(34.0)
        .pl(PAD + 2.0)
        .pr(5.0)
        .items_center()
        .border_sides([0.0, 0.0, 1.0, 0.0], look.line)
        .child(text("Layers").font(HEADING).color(look.muted).grow(1.0))
        .child(menu.build(&look.kit, layer))
}

/// The menu of a layer.
fn menu(studio: &Studio, look: &Look, list: El, layer: &mut Vec<El>) -> El {
    if studio.map_art.menu.is_none() {
        return list;
    }
    let groups: [&[MapAct]; 3] = [
        &[MapAct::HideLayer, MapAct::CopyLayer],
        &[MapAct::Objects, MapAct::OpenTiles],
        &[MapAct::DeleteLayer],
    ];
    let mut menu = context_menu("map-layer-menu", list, studio.map_art.menu)
        .min_width(220.0)
        .on_close(|studio: &mut Studio| studio.map_art.menu = None);
    for (at, group) in groups.into_iter().enumerate() {
        if at > 0 {
            menu = menu.separator();
        }
        for act in group {
            menu = menu.item(act_item(studio, *act));
        }
    }
    menu.build(&look.kit, layer)
}

fn layer_row(studio: &Studio, editor: &MapEditor, look: &Look, at: usize) -> El {
    let it = &editor.map().layers[at];
    let is_here = editor.document.layer() == at;
    let small = |key: &'static str, image, name: &'static str, color: Color| {
        row()
            .key(key)
            .role("button")
            .label(name)
            .help(name)
            .size(20.0, 20.0)
            .center()
            .radius(5.0)
            .hover(look.select)
            .child(icon(image, 13.0).color(color))
    };
    let eye = if it.is_visible {
        small("eye", &icons::EYE, "Hide the layer", look.muted)
    } else {
        small("eye", &icons::EYE_OFF, "Show the layer", look.faint)
    };
    let eye = eye.on_press(move |studio: &mut Studio| {
        studio.change_map(|it| {
            let document = &mut it.editor.document;
            document.edit_layer("Show or hide", at, |it| it.is_visible = !it.is_visible);
        });
    });
    let lock = if it.is_locked {
        small("lock", &icons::LOCK, "Unlock the layer", look.faint)
    } else {
        small("lock", &icons::LOCK_OPEN, "Lock the layer", look.faint).group_opacity(0.0, 1.0)
    };
    let lock = lock.on_press(move |studio: &mut Studio| {
        studio.change_map(|it| {
            it.editor.document.edit_layer("Lock", at, |it| it.is_locked = !it.is_locked);
        });
    });
    let color = match (it.is_visible, is_here) {
        (false, _) => look.faint,
        (_, true) => look.ink,
        _ => look.soft,
    };
    let key = format!("map-layer {at}");
    let words = match &studio.art.typing {
        Some(typed) if *typed == key => TextInput::new(&studio.art.words)
            .label("The name of the layer")
            .text_style(SMALL)
            .height(20.0)
            .width(None)
            .on_edit(|studio: &mut Studio| &mut studio.art.words)
            .on_key_preview(move |studio: &mut Studio, key: &rune::KeyEvent, tx: &mut Tx| {
                match key.key {
                    rune::Key::Enter => rename(studio, at),
                    rune::Key::Escape => studio.art.typing = None,
                    _ => return false,
                }
                tx.blur();
                true
            })
            .build(&look.kit)
            .key("layer-field")
            .on_focus_within_change(move |studio: &mut Studio, is_in, _: &mut Tx| {
                if !is_in {
                    rename(studio, at);
                }
            })
            .grow(1.0),
        _ => line(&it.name, SMALL, color).grow(1.0),
    };
    let image = if it.has_tiles() { &icons::GRID } else { &icons::OBJECTS };
    let typed = key.clone();
    row()
        .key(key)
        .role("button")
        .label(format!("Layer {}", it.name))
        .w_full()
        .h(ROW)
        .pl(4.0)
        .pr(4.0)
        .gap(5.0)
        .items_center()
        .radius(CONTROL)
        .fill(if is_here { look.select } else { Color::TRANSPARENT })
        .hover(if is_here { look.select } else { look.hover })
        .hover_group_pointer()
        .child(eye)
        .child(icon(image, 13.0).color(color).a11y_hidden())
        .child(words)
        .child(lock)
        .on_press(move |studio: &mut Studio| {
            studio.change_map(|it| {
                it.editor.document.settle();
                it.editor.document.go_to_layer(at);
            });
        })
        .on_double_press(move |studio: &mut Studio, tx: &mut Tx| {
            let name = studio.map().map(|it| it.map().layers[at].name.clone());
            studio.art.begin_typing(&typed, &name.unwrap_or_default());
            tx.focus_when_shown("layer-field", true);
        })
        .on_secondary_press(move |studio: &mut Studio, point: PointerPress, _: &mut Tx| {
            studio.change_map(|it| it.editor.document.go_to_layer(at));
            studio.map_art.menu = Some(point);
        })
        .on_drag(move |studio: &mut Studio, drag: &mut Drag, _: &mut Tx| {
            // One that is pulled goes over the one it is pulled to, or under it.
            let by = (drag.dy / (ROW + 1.0)).round() as i32;
            if matches!(drag.phase, Phase::Up) && !drag.cancelled() && by != 0 {
                studio.change_map(|it| {
                    let last = it.editor.map().layers.len() as i32 - 1;
                    let to = (at as i32 - by).clamp(0, last) as usize;
                    it.editor.document.move_layer(at, to);
                });
            }
        })
}

fn rename(studio: &mut Studio, at: usize) {
    if studio.art.typing.take().is_none() {
        return;
    }
    let name = studio.art.words.text.trim().to_owned();
    if name.is_empty() {
        return;
    }
    studio.change_map(|it| {
        let is_taken = it
            .editor
            .map()
            .layers
            .iter()
            .enumerate()
            .any(|(other, layer)| other != at && layer.name == name);
        if is_taken {
            it.art.note = Some(format!("there is a layer `{name}` already"));
            return;
        }
        it.editor.document.edit_layer("Rename the layer", at, |it| it.name = name);
    });
}

/// A part of the column, with what it is called.
fn part(look: &Look, name: &str) -> El {
    col()
        .w_full()
        .px(PAD)
        .pt(9.0)
        .pb(PAD)
        .gap(7.0)
        .border_sides([1.0, 0.0, 0.0, 0.0], look.line)
        .child(line(name, HEADING, look.muted).pl(2.0))
}

/// Something with its name before it.
fn named(look: &Look, name: &str, it: El) -> El {
    row()
        .w_full()
        .min_h(24.0)
        .gap(6.0)
        .items_center()
        .child(text(name.to_owned()).font(SMALL).color(look.soft).w(58.0).pl(2.0))
        .child(row().grow(1.0).w(0.0).justify_end().child(it))
}

/// What a layer says about where a player can go, in a word.
fn short(it: Collision) -> &'static str {
    match it {
        Collision::Tiles => "As the tiles say",
        Collision::All => "Every tile",
        Collision::Nothing => "Nothing",
        Collision::Open => "Opens the way",
    }
}

fn of_tiles(
    studio: &Studio,
    editor: &MapEditor,
    look: &Look,
    it: &MapLayer,
    collision: Collision,
    layer: &mut Vec<El>,
) -> El {
    let at = editor.document.layer();
    let opacity = Number {
        key: "layer-opacity",
        name: "Opacity",
        value: (i32::from(it.opacity) * 100 + 127) / 255,
        range: [0, 100],
        wide: 64.0,
        unit: "%",
    };
    let opacity = number(studio, look, opacity, move |studio, value| {
        studio.change_map(|it| {
            let to = (value * 255 / 100) as u8;
            it.editor.document.edit_layer("Opacity", at, |it| it.opacity = to);
        });
    });
    let trigger = drop_down(look, short(collision), "What is in the way of a player here")
        .key("collision")
        .max_w(116.0);
    let mut menu = popup_menu(studio, "collision", MapPopup::Collision, trigger).min_width(250.0);
    for one in Collision::ALL {
        let item = MenuItem::new(one.title()).checked(one == collision);
        menu = menu.item(item.on_select(move |studio: &mut Studio| {
            studio.map_art.popup = None;
            studio.change_map(|it| {
                it.editor.document.edit_layer("In the way", at, |it| {
                    if let Content::Tiles { collision, .. } = &mut it.content {
                        *collision = one;
                    }
                });
            });
        }));
    }
    part(look, &it.name).key("about-layer").child(named(look, "Opacity", opacity)).child(named(
        look,
        "In the way",
        menu.build(&look.kit, layer),
    ))
}

fn of_objects(editor: &MapEditor, look: &Look, layer: &MapLayer) -> El {
    let (document, objects) = (&editor.document, layer.objects());
    let entry = |(at, it): (usize, &MapObject)| {
        let is_it = document.object() == Some(at);
        let color = color_of(if it.kind.is_empty() { &it.name } else { &it.kind }, look);
        let dot = el().size(8.0, 8.0).radius(if it.is_point() { 4.0 } else { 2.0 }).fill(color);
        let name = match (it.name.as_str(), it.kind.as_str()) {
            ("", "") => "Object",
            ("", kind) => kind,
            (name, _) => name,
        };
        row()
            .key(format!("object {at}"))
            .role("button")
            .label(format!("Object {name}"))
            .w_full()
            .h(24.0)
            .px(7.0)
            .gap(7.0)
            .items_center()
            .radius(CONTROL)
            .fill(if is_it { look.select } else { Color::TRANSPARENT })
            .hover(if is_it { look.select } else { look.hover })
            .child(row().w(10.0).center().child(dot))
            .child(line(name, SMALL, if is_it { look.ink } else { look.soft }).grow(1.0))
            .on_press(move |studio: &mut Studio| {
                studio.change_map(|it| it.editor.document.choose_object(Some(at)));
            })
            .on_double_press(move |studio: &mut Studio, _: &mut Tx| studio.go_to_object(at))
    };
    let list = col().w_full().gap(1.0).children(objects.iter().enumerate().map(entry));
    let hint = objects.is_empty().then(|| {
        let words = "Things that the game finds by name: where a player begins, doors, areas. Take the object tool and drag.";
        text(words).font(SMALL).color(look.muted).wrap()
    });
    part(look, "Objects").key("objects").child(list).children(hint)
}

/// Changes the object that is chosen.
fn change(studio: &mut Studio, name: &'static str, edit: impl FnOnce(&mut MapObject)) {
    studio.change_map(|it| it.editor.document.edit_object(name, edit));
}

/// The object that is chosen, under the map: what it is, and what else is to be known of it.
pub fn of_object(studio: &Studio, look: &Look, it: &MapObject) -> El {
    let name = field(studio, look, "object-name", "Name", &it.name, |studio, words| {
        change(studio, "Rename the object", |it| it.name = words.to_owned());
    });
    let kind =
        field(studio, look, "object-kind", "Kind, such as door", &it.kind, |studio, words| {
            change(studio, "Kind of object", |it| it.kind = words.to_owned());
        });
    let side = |key: &'static str,
                name: &'static str,
                value: i32,
                least: i32,
                set: fn(&mut MapObject, i32)| {
        let it = Number { key, name, value, range: [least, 1 << 20], wide: 66.0, unit: "" };
        let field = number(studio, look, it, move |studio, value| {
            change(studio, name, |it| set(it, value));
        });
        let letter = &name[..1];
        row()
            .gap(4.0)
            .items_center()
            .child(text(letter.to_owned()).font(SMALL).color(look.muted).w(12.0))
            .child(field)
    };
    let least = -(1 << 20);
    let at = row()
        .w_full()
        .justify_between()
        .child(side("object-x", "X", it.at[0], least, |it, to| it.at[0] = to))
        .child(side("object-y", "Y", it.at[1], least, |it, to| it.at[1] = to));
    let size = row()
        .w_full()
        .justify_between()
        .child(side("object-w", "Width", it.size[0], 0, |it, to| it.size[0] = to))
        .child(side("object-h", "Height", it.size[1], 0, |it, to| it.size[1] = to));
    let values = values(studio, look, "object", &it.values, |studio, edit| {
        change(studio, "Values", |it| edit(&mut it.values));
    });
    let column = || col().gap(8.0).px(14.0).py(12.0);
    let is = column()
        .key("about-object")
        .w(292.0)
        .child(named(look, "Name", name))
        .child(named(look, "Kind", kind))
        .child(named(look, "At", at))
        .child(named(look, "Size", size));
    let has = column()
        .key("object-values")
        .grow(1.0)
        .w(0.0)
        .child(line("Values", HEADING, look.muted).pl(2.0))
        .child(values.max_w(380.0));
    row()
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .scroll(ScrollSpec::default())
        .child(is)
        .child(el().w(1.0).h_full().fill(look.line).a11y_hidden())
        .child(has)
}

/// Changes the values that something has.
pub type Edit = Box<dyn FnOnce(&mut Vec<(String, MapValue)>)>;

/// What else is to be known of something: names with values, which a game reads.
pub fn values(
    studio: &Studio,
    look: &Look,
    of: &str,
    all: &[(String, MapValue)],
    edit: impl Fn(&mut Studio, Edit) + Clone + 'static,
) -> El {
    let more = edit.clone();
    let entry = |(at, (name, value)): (usize, &(String, MapValue))| {
        let [first, other, gone] = [edit.clone(), edit.clone(), edit.clone()];
        let key = field(
            studio,
            look,
            &format!("{of}-value-name {at}"),
            "Name",
            name,
            move |studio, words| {
                let words = words.to_owned();
                if !words.is_empty() {
                    first(studio, Box::new(move |all| all[at].0 = words));
                }
            },
        );
        let value = field(
            studio,
            look,
            &format!("{of}-value {at}"),
            "Value",
            &value.text(),
            move |studio, words| {
                let value = MapValue::typed(words);
                other(studio, Box::new(move |all| all[at].1 = value));
            },
        );
        let close = row()
            .key(format!("value-gone {at}"))
            .role("button")
            .label("Take the value away")
            .help("Take the value away")
            .size(18.0, 24.0)
            .center()
            .child(icon(&icons::CLOSE, 11.0).color(look.faint))
            .on_press(move |studio: &mut Studio| {
                gone(studio, Box::new(move |all| _ = all.remove(at)));
            });
        row()
            .key(format!("value {at}"))
            .w_full()
            .gap(4.0)
            .items_center()
            .child(row().grow(1.0).w(0.0).child(key))
            .child(row().grow(1.0).w(0.0).child(value))
            .child(close)
    };
    let add = row()
        .key("add-value")
        .role("button")
        .label("Add a value")
        .h(24.0)
        .px(6.0)
        .gap(5.0)
        .items_center()
        .radius(6.0)
        .hover(look.hover)
        .child(icon(&icons::PLUS, 12.0).color(look.muted))
        .child(text("Add a value").font(SMALL).color(look.soft))
        .on_press(move |studio: &mut Studio| {
            more(
                studio,
                Box::new(|all| {
                    let names = (1..)
                        .map(|at| if at == 1 { "value".to_owned() } else { format!("value{at}") });
                    let name =
                        names.into_iter().find(|it| all.iter().all(|(other, _)| other != it));
                    all.push((name.unwrap_or_default(), MapValue::Number(0.0)));
                }),
            );
        });
    col().w_full().gap(5.0).children(all.iter().enumerate().map(entry)).child(row().child(add))
}

/// What is asked before the map gets another size.
pub fn asking(studio: &Studio, editor: &MapEditor, look: &Look) -> Option<El> {
    let (size, at) = studio.map_art.asking?;
    let was = editor.map().size;
    let set = |studio: &mut Studio, to: ([i32; 2], [i32; 2])| studio.map_art.asking = Some(to);
    let side = |part: usize| {
        let it = Number {
            key: ["map-width", "map-height"][part],
            name: ["Width", "Height"][part],
            value: size[part],
            range: [1, MOST_TILES],
            wide: 84.0,
            unit: "tiles",
        };
        let field = number(studio, look, it, move |studio, value| {
            let mut size = size;
            size[part] = value;
            set(studio, (size, at));
        });
        row()
            .w_full()
            .items_center()
            .child(text(it.name).font(SMALL).color(look.soft).grow(1.0))
            .child(field)
    };
    let spot = |x: i32, y: i32| {
        let is_it = at == [x, y];
        let rows = ["Top", "Middle", "Bottom"];
        let columns = ["left", "middle", "right"];
        row()
            .key(format!("spot {x} {y}"))
            .role("radio")
            .label(format!("{} {}", rows[y as usize], columns[x as usize]))
            .checked(is_it)
            .size(26.0, 20.0)
            .center()
            .radius(5.0)
            .hover(look.hover)
            .child(el().size(12.0, 12.0).radius(3.5).fill(if is_it {
                look.blue.ink
            } else {
                look.select
            }))
            .on_press(move |studio: &mut Studio| set(studio, (size, [x, y])))
    };
    let spots = (0..3).map(|y| row().children((0..3).map(|x| spot(x, y))));
    let signed = |it: i32| if it > 0 { format!("+{it}") } else { it.to_string() };
    let more = format!("{} × {}", signed(size[0] - was[0]), signed(size[1] - was[1]));
    let stays = row()
        .w_full()
        .items_center()
        .child(
            col()
                .grow(1.0)
                .child(text("Where the map stays").font(SMALL).color(look.soft))
                .child(text(more).font(SMALL).color(look.faint)),
        )
        .child(col().children(spots));
    let button = |name: &'static str, variant, act: fn(&mut Studio)| {
        Button::new(name)
            .variant(variant)
            .on_press(move |studio: &mut Studio, _: &mut Tx| act(studio))
            .build(&look.kit)
            .key(name)
    };
    let card = col()
        .key("asking")
        .role("dialog")
        .label("Map size")
        .w(236.0)
        .padding(14.0)
        .gap(12.0)
        .hit()
        .child(text("Map size").font(PART).color(look.ink))
        .child(side(0))
        .child(side(1))
        .child(stays)
        .child(
            row()
                .w_full()
                .gap(8.0)
                .justify_end()
                .child(button("Cancel", ButtonVariant::Neutral, |it| it.map_art.asking = None))
                .child(button("Change it", ButtonVariant::Contrast, |it| {
                    it.change_map(resize);
                })),
        );
    Some(look.raise(card, CARD).pin(Some(10.0), Some(10.0), None, None))
}

impl Studio {
    /// Brings an object into the middle of what is seen.
    fn go_to_object(&mut self, at: usize) {
        self.change_map(|it| {
            it.editor.document.choose_object(Some(at));
            let Some(object) = it.editor.document.at_object() else { return };
            let middle = [0, 1].map(|side| object.at[side] as f32 + object.size[side] as f32 / 2.0);
            it.camera.look_at(middle);
        });
    }
}
