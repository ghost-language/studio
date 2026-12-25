//! What asks for the name of a new sound or a new song, and with what a sound begins.

use rune::{El, Key, KeyEvent, Tx, col, el, row, text};
use rune_kit::{Button, ButtonVariant, Dialog, TextInput};

use crate::icons;
use crate::parts::line;
use crate::song::make::Sort;
use crate::studio::Studio;
use crate::theme::*;

pub fn new_song(studio: &Studio, look: &Look, layer: &mut Vec<El>, is_sound: bool) {
    let example = if is_sound { "coin" } else { "meadow" };
    let input = TextInput::new(&studio.typed)
        .label("Name")
        .placeholder(example)
        .invalid(studio.no_game.is_some())
        .width(None)
        .on_edit(|studio: &mut Studio| &mut studio.typed)
        .on_change(move |studio: &mut Studio, _| {
            let is_typed = !studio.typed.text.trim().is_empty();
            studio.no_game = studio.why_no_song(is_sound).filter(|_| is_typed);
        })
        .on_key_preview(move |studio: &mut Studio, key: &KeyEvent, tx: &mut Tx| {
            let is_enter = key.key == Key::Enter;
            if is_enter {
                studio.make_song(is_sound, tx);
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
    let folder = studio.songs_folder();
    let folder = if folder.is_empty() { "The game's folder" } else { &folder };
    let mut fields = vec![
        entry("Name").child(el().grow(1.0).w(0.0).child(input)),
        entry("In").child(row().grow(1.0).w(0.0).child(line(folder, BODY, look.muted))),
    ];
    if is_sound {
        let sort = |it: Sort| {
            let is_it = studio.song_art.first == it;
            let chip = row()
                .key(it.name())
                .role("radio")
                .label(it.name())
                .checked(is_it)
                .h(26.0)
                .px(11.0)
                .items_center()
                .radius(13.0)
                .border(1.0, if is_it { look.blue.ink } else { look.line })
                .child(text(it.name()).font(SMALL).color(if is_it { look.ink } else { look.soft }))
                .on_press(move |studio: &mut Studio| studio.song_art.first = it);
            if is_it { chip.fill(look.blue.back) } else { chip.hover(look.hover) }
        };
        let rows = Sort::ALL
            .chunks(4)
            .map(|those| row().gap(6.0).children(those.iter().map(|it| sort(*it))));
        fields.push(
            entry("Begin with")
                .py(11.0)
                .items_start()
                .child(col().grow(1.0).w(0.0).gap(6.0).children(rows)),
        );
    }
    let ending = if is_sound { "sound" } else { "song" };
    let (words, color) = match &studio.no_game {
        Some(why) => (why.clone(), look.red.ink),
        None => {
            let name = studio.typed.text.trim();
            let name = if name.is_empty() { example } else { name };
            (format!("{name}.{ending}"), look.muted)
        }
    };
    let mut said = line(&words, SMALL, color).key("no-game");
    if studio.no_game.is_some() {
        said = said.role("alert");
    }
    let foot = row()
        .w_full()
        .gap(8.0)
        .items_center()
        .child(row().grow(1.0).w(0.0).child(said))
        .child(
            Button::new("Cancel")
                .variant(ButtonVariant::Neutral)
                .on_press(|studio: &mut Studio, tx: &mut Tx| studio.show_over(None, tx))
                .build(&look.kit)
                .key("Cancel"),
        )
        .child(
            Button::new("Make it")
                .variant(ButtonVariant::Contrast)
                .on_press(move |studio: &mut Studio, tx: &mut Tx| studio.make_song(is_sound, tx))
                .build(&look.kit)
                .key("Make it"),
        );
    let hero = if is_sound {
        look.hero(&icons::SOUND, BLUE, "New sound", "Something short, such as a jump or a hit.")
    } else {
        look.hero(
            &icons::MUSIC,
            PURPLE,
            "New song",
            "Drums, bass, chords and a lead to begin with.",
        )
    };
    Dialog::new("new-song", if is_sound { "New sound" } else { "New song" })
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
                .child(look.group(fields))
                .child(foot),
        )
        .build(&look.kit, layer);
}
