import "ghost:random";
import canvas, { Shader, Target } from "lumen:canvas";
import "lumen:color";
import "lumen:mouse";
import "lumen:window";

// The size of a cell, in pixels.
const RESOLUTION = 1;

// The world is an image with a pixel for each cell. A shader makes the next generation
// from it, for all cells at once: in Ghost, that would be about four million lookups for
// each frame. A shader can't change the image it reads, so there are two that take turns.
let life = new Shader("life.wgsl");
let cells = new Target(window.width / RESOLUTION, window.height / RESOLUTION);
let next = new Target(window.width / RESOLUTION, window.height / RESOLUTION);
let paused = false;

function load() {
  window.setTitle("Conway's Game of Life");
  spawn();
}

function spawn() {
  life.send("seed", random.random(1) + 0.01);
  step();
  life.send("seed", 0);
}

function step() {
  canvas.push("all");
  canvas.setTarget(next);
  canvas.setShader(life);
  canvas.setBlendMode("none");
  cells.draw(0, 0);
  canvas.setTarget();
  canvas.pop();

  [cells, next] = [next, cells];
}

function keypressed(key) {
  if (key == "space") { spawn(); }
  if (key == "p") { paused = !paused; }
}

function draw() {
  if (!paused) { step(); }

  if (mouse.isButtonDown("left")) {
    canvas.setTarget(cells);
    canvas.filledCircle(mouse.x / RESOLUTION, mouse.y / RESOLUTION, 4);
    canvas.setTarget();
  }

  cells.draw(0, 0, 0, RESOLUTION);

  canvas.setColor(color.black);
  canvas.filledRectangle(0, 0, 330, 24);
  canvas.setColor(color.white);
  canvas.print(`${window.fps} FPS   Space: new world   P: pause   Mouse: draw`, 6, 4);
}
