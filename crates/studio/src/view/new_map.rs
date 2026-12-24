//! What asks how a new map is to be.

use rune::{El, Key, KeyEvent, Tx, col, el, icon, row, text};
use rune_kit::{Button, ButtonVariant, Dialog, MenuItem, TextInput};
use studio_core::map::{MAP_ENDING, MOST_TILES};

use super::map::{popup_menu, tile_items};
use super::sprite::{Number, drop_down, number};
use crate::icons;
use crate::maps::MapPopup;
use crate::parts::line;
use crate::studio::Studio;
use crate::theme::*;

pub fn new_map(studio: &Studio, look: &Look, layer: &mut Vec<El>) {
    let new = &studio.map_art.new;
    let input = TextInput::new(&studio.typed)
        .label("Name")
        .placeholder("village")
        .invalid(studio.no_game.is_some())
        .width(None)
        .on_edit(|studio: &mut Studio| &mut studio.typed)
        .on_change(|studio: &mut Studio, _| {
            let is_typed = !studio.typed.text.trim().is_empty();
            studio.no_game = studio.why_no_map().filter(|_| is_typed);
        })
        .on_key_preview(|studio: &mut Studio, key: &KeyEvent, tx: &mut Tx| {
            let is_enter = key.key == Key::Enter;
            if is_enter {
                studio.make_map(tx);
            }
            is_enter
        })
        .build(&look.kit)
        .key("typed");
    let entry = |name: &str| {
        row()
            .w_full()
            .min_h(48.0)
            .px(14.0)
            .gap(12.0)
            .items_center()
            .child(row().w(72.0).child(text(name).font(BODY).color(look.ink)))
    };
    let side = |part: usize, is_tile: bool| {
        let (value, most, unit) = if is_tile {
            (new.tile[part], 1024, "px")
        } else {
            (new.size[part], MOST_TILES, "tiles")
        };
        let key = match (is_tile, part) {
            (false, 0) => "new-map-width",
            (false, _) => "new-map-height",
            (true, 0) => "new-tile-width",
            (true, _) => "new-tile-height",
        };
        let name = ["Width", "Height"][part];
        let it = Number { key, name, value, range: [1, most], wide: 88.0, unit };
        number(studio, look, it, move |studio, value| {
            let new = &mut studio.map_art.new;
            if is_tile { new.tile[part] = value } else { new.size[part] = value }
        })
    };
    let times = || text("×").font(BODY).color(look.muted);
    let folder = studio.maps_folder();
    let folder = if folder.is_empty() { "The game's folder" } else { &folder };
    let name = new.tiles.as_deref().map(|it| it.rsplit_once('/').map_or(it, |it| it.1));
    let trigger =
        drop_down(look, name.unwrap_or("None yet"), "Which tiles it is made of").key("first-tiles");
    let mut menu = popup_menu(studio, "first-tiles", MapPopup::First, trigger).min_width(220.0);
    menu = tile_items(studio, menu, |studio, path| {
        studio.choose_first_tiles(Some(path.to_owned()));
    });
    let none = MenuItem::new("None yet").on_select(|it: &mut Studio| it.choose_first_tiles(None));
    let menu = menu.separator().item(none);
    let fields = look.group([
        entry("Name").child(el().grow(1.0).w(0.0).child(input)),
        entry("In").child(row().grow(1.0).w(0.0).child(line(folder, BODY, look.muted))),
        entry("Tileset").child(menu.build(&look.kit, layer)),
        entry("Map size").child(side(0, false)).child(times()).child(side(1, false)),
        entry("Tile size").child(side(0, true)).child(times()).child(side(1, true)),
    ]);
    let (words, color) = match &studio.no_game {
        Some(why) => (why.clone(), look.red.ink),
        None => {
            let name = studio.typed.text.trim();
            let name = if name.is_empty() { "village" } else { name };
            let [wide, tall] = [0, 1].map(|side| new.size[side] * new.tile[side]);
            (format!("{name}.{MAP_ENDING}, {wide} × {tall} pixels"), look.muted)
        }
    };
    let mut said = line(&words, SMALL, color).key("no-game");
    if studio.no_game.is_some() {
        said = said.role("alert");
    }
    let button = |name: &'static str, variant, act: fn(&mut Studio, &mut Tx)| {
        Button::new(name).variant(variant).on_press(act).build(&look.kit).key(name)
    };
    let foot = row()
        .w_full()
        .gap(8.0)
        .items_center()
        .child(row().grow(1.0).w(0.0).child(said))
        .child(button("Cancel", ButtonVariant::Neutral, |studio, tx| studio.show_over(None, tx)))
        .child(button("Make it", ButtonVariant::Contrast, Studio::make_map));
    // A sheet that nobody has marked yet is made of the picture.
    let is_picture = new.tiles.as_deref().is_some_and(|it| it.to_lowercase().ends_with(".png"));
    let hint = is_picture.then(|| {
        row()
            .gap(7.0)
            .px(4.0)
            .items_center()
            .child(icon(&icons::HELP, 13.0).color(look.muted))
            .child(
                text("Lumen notes what it knows of these tiles in a file beside the picture.")
                    .font(SMALL)
                    .color(look.muted),
            )
    });
    let hero = look.hero(&icons::MAP, GREEN, "New map", "With layers of tiles, and objects on it.");
    Dialog::new("new-map", "New map")
        .open(true)
        .header(false)
        .fit()
        .width(480.0)
        .on_close_tx(|studio: &mut Studio, tx| studio.show_over(None, tx))
        .child(
            col()
                .w_full()
                .px(24.0)
                .pt(28.0)
                .pb(20.0)
                .gap(20.0)
                .child(hero)
                .child(fields)
                .children(hint)
                .child(foot),
        )
        .build(&look.kit, layer);
}
