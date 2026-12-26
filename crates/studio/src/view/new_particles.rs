//! What asks for the name of new particles, and with what they begin.

use rune::El;

use super::making::{Making, choice};
use crate::app::App;
use crate::icons;
use crate::particles::templates::Template;
use crate::theme::*;

pub fn new_particles(app: &App, look: &Look, layer: &mut Vec<El>) {
    let chip = |it: &Template| {
        let it = *it;
        choice(look, it.name(), app.particle_art.first == it, move |app| {
            app.particle_art.first = it;
        })
    };
    Making {
        key: "new-particles",
        title: "New Particles",
        about: "An effect such as fire, smoke, rain or an explosion.",
        image: &icons::PARTICLES,
        colors: BLUE,
        example: "fire",
        ending: lumen::particles::file::ENDING,
        folder: &app.particles_folder(),
        choices: Template::ALL.chunks(4).map(|it| it.iter().map(chip).collect()).collect(),
        why: App::why_no_particles,
        make: App::make_particles,
    }
    .build(app, look, layer);
}
