//! What asks for the name of new particles, and with what they begin.

use rune::{El, Key, KeyEvent, Tx, col, el, row, text};
use rune_kit::{Button, ButtonVariant, Dialog, TextInput};

use crate::app::App;
use crate::icons;
use crate::particles::templates::Template;
use crate::parts::line;
use crate::theme::*;

pub fn new_particles(app: &App, look: &Look, layer: &mut Vec<El>) {
    let example = "fire";
    let input = TextInput::new(&app.typed)
        .label("Name")
        .placeholder(example)
        .invalid(app.no_game.is_some())
        .width(None)
        .on_edit(|app: &mut App| &mut app.typed)
        .on_change(|app: &mut App, _| {
            let is_typed = !app.typed.text.trim().is_empty();
            app.no_game = app.why_no_particles().filter(|_| is_typed);
        })
        .on_key_preview(|app: &mut App, key: &KeyEvent, tx: &mut Tx| {
            let is_enter = key.key == Key::Enter;
            if is_enter {
                app.make_particles(tx);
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
    let folder = app.particles_folder();
    let folder = if folder.is_empty() { "Game folder" } else { &folder };
    let mut fields = vec![
        entry("Name").child(el().grow(1.0).w(0.0).child(input)),
        entry("Location").child(row().grow(1.0).w(0.0).child(line(folder, BODY, look.muted))),
    ];
    let chip_of = |it: Template| {
        let is_it = app.particle_art.first == it;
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
            .on_press(move |app: &mut App| app.particle_art.first = it);
        if is_it { chip.fill(look.blue.back) } else { chip.hover(look.hover) }
    };
    let rows = Template::ALL
        .chunks(4)
        .map(|those| row().gap(6.0).children(those.iter().map(|it| chip_of(*it))));
    fields.push(
        entry("Template")
            .py(11.0)
            .items_start()
            .child(col().grow(1.0).w(0.0).gap(6.0).children(rows)),
    );
    let (words, color) = match &app.no_game {
        Some(why) => (why.clone(), look.red.ink),
        None => {
            let name = app.typed.text.trim();
            let name = if name.is_empty() { example } else { name };
            (format!("{name}.particles"), look.muted)
        }
    };
    let mut said = line(&words, SMALL, color).key("no-game");
    if app.no_game.is_some() {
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
                .on_press(|app: &mut App, tx: &mut Tx| app.show_over(None, tx))
                .build(&look.kit)
                .key("Cancel"),
        )
        .child(
            Button::new("Create")
                .variant(ButtonVariant::Contrast)
                .on_press(|app: &mut App, tx: &mut Tx| app.make_particles(tx))
                .build(&look.kit)
                .key("Create"),
        );
    let hero = look.hero(
        &icons::PARTICLES,
        BLUE,
        "New Particles",
        "An effect such as fire, smoke, rain or an explosion.",
    );
    Dialog::new("new-particles", "New Particles")
        .open(true)
        .header(false)
        .fit()
        .width(480.0)
        .on_close_tx(|app: &mut App, tx| app.show_over(None, tx))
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
