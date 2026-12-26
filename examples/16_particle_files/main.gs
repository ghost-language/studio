// The effects here are files from the particle editor. Open `resources/leaves.particles` in the
// editor while this runs, change it and save it, and the leaves here change too. They are the
// four frames of `leaf.sprite`, of which each particle picks one.

import canvas, { Particles } from "lumen:canvas";
import "lumen:color";
import "lumen:window";

const GROUND = 500;

let leaves = new Particles("resources/leaves.particles");
let fire = new Particles("resources/fire.particles");

function load() {
  window.setTitle("Particle files");
  canvas.setBackgroundColor(26, 28, 44);
  leaves.setPosition(470, 60);
  fire.setPosition(400, GROUND - 14);
}

function mousemoved(x, y) {
  leaves.setPosition(x, y);
}

function mousepressed(x, y) {
  leaves.emit(20);
}

function update(dt) {
  leaves.update(dt);
  fire.update(dt);
}

function draw() {
  canvas.setColor(44, 38, 48);
  canvas.filledRectangle(0, GROUND, window.width, window.height - GROUND);
  canvas.setColor(74, 46, 38);
  canvas.filledRectangle(360, GROUND - 8, 80, 12);
  canvas.setColor(98, 62, 44);
  canvas.filledRectangle(374, GROUND - 16, 52, 8);

  canvas.setColor(color.white);
  fire.draw();
  leaves.draw();
  canvas.print("Move the pointer to move the leaves. Click for more.", 10, 10);
}
