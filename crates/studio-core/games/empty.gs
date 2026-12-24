import "lumen:canvas";
import "lumen:color";

// Lumen calls load() once, and then update() and draw() on every frame.
function load() {
}

// `dt` is how many seconds have passed since the last frame.
function update(dt) {
}

function draw() {
  canvas.setColor(color.white);
  canvas.print("Hello!", 20, 20);
}
