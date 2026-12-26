import canvas, { Particles } from "lumen:canvas";
import "lumen:color";
import "lumen:window";

const GROUND = 500;

let fire = new Particles({
  shape: "glow",
  rate: 260,
  area: [46, 6],
  lifetime: [0.5, 1.2],
  spread: 0.6,
  speed: [50, 130],
  gravity: [0, -60],
  sizes: [54, 36, 8],
  sizeVariation: 0.6,
  colors: [color.hex("#ffc85a80"), color.hex("#ff7a1a70"), color.hex("#c0201050"), color.hex("#40101000")],
  blendMode: "add",
});

let smoke = new Particles({
  shape: "glow",
  rate: 14,
  area: [20, 4],
  lifetime: [2.5, 4],
  spread: 0.4,
  speed: [40, 70],
  gravity: [8, -4],
  sizes: [40, 130],
  colors: [color.hex("#8088a000"), color.hex("#8088a048"), color.hex("#8088a000")],
});

let embers = new Particles({
  rate: 12,
  area: [40, 4],
  lifetime: [1.5, 3],
  spread: 1,
  speed: [40, 120],
  gravity: [10, -20],
  drag: 0.5,
  sizes: 2,
  colors: [color.hex("#ffe08a"), color.hex("#ff7a1a"), color.hex("#ff401000")],
  blendMode: "add",
});

let snow = new Particles({
  shape: "glow",
  rate: 70,
  area: [900, 0],
  lifetime: [9, 12],
  direction: 1.5,
  spread: 0.7,
  speed: [40, 75],
  sizes: 9,
  sizeVariation: 0.6,
  colors: color.hex("#dfe8ffc0"),
});

let sparks = new Particles({
  shape: "circle",
  lifetime: [0.4, 1.3],
  speed: [40, 420],
  gravity: [0, 380],
  drag: 1.5,
  sizes: [7, 1],
  sizeVariation: 0.5,
  colors: [color.white, color.hex("#7fe0ff"), color.hex("#5060ff"), color.hex("#5060ff00")],
  blendMode: "add",
});

let all = [snow, smoke, fire, embers, sparks];

// As if the snow had been falling for a while.
function warmUp() {
  for (let step in 1..200) { snow.update(0.05); }
}

function load() {
  window.setTitle("Particles");
  canvas.setBackgroundColor(12, 14, 24);
  fire.setPosition(400, GROUND - 10);
  smoke.setPosition(400, GROUND - 70);
  embers.setPosition(400, GROUND - 30);
  snow.setPosition(400, -10);
  warmUp();
  sparks.stop(); // only in bursts, with emit()
}

function mousepressed(x, y) {
  sparks.setPosition(x, y);
  sparks.emit(300);
}

function keypressed(key) {
  if (key == "s") {
    if (snow.isEmitting()) { snow.stop(); } else { snow.start(); }
  }
}

function update(dt) {
  for (let particles in all) { particles.update(dt); }
}

function draw() {
  canvas.setColor(22, 24, 38);
  canvas.filledRectangle(0, GROUND, window.width, window.height - GROUND);
  canvas.setColor(58, 36, 28);
  canvas.filledRectangle(362, GROUND - 8, 76, 10);
  canvas.setColor(80, 50, 36);
  canvas.filledRectangle(374, GROUND - 14, 52, 8);

  canvas.setColor(color.white);
  for (let particles in all) { particles.draw(); }

  let count = 0;
  for (let particles in all) { count += particles.getCount(); }
  canvas.print(`${count} particles   ${window.fps} FPS`, 10, 10);
  canvas.print("Click: sparks   S: snow", 10, 28);
}
