import "lumen:canvas";
import "lumen:color";
import "lumen:keyboard";

const speed = 160;

let x = 100;
let y = 100;

// Lumen calls update() and then draw() on every frame. `dt` is how many seconds
// have passed since the last one.
function update(dt) {
  if (keyboard.isDown("left")) { x -= speed * dt; }
  if (keyboard.isDown("right")) { x += speed * dt; }
  if (keyboard.isDown("up")) { y -= speed * dt; }
  if (keyboard.isDown("down")) { y += speed * dt; }
}

function draw() {
  canvas.setColor(color.white);
  canvas.filledRectangle(x, y, 24, 24);
}
