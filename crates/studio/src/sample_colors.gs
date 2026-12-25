import "lumen:canvas";
import "lumen:color";

const SKY = color.hex("#87ceeb");
const NIGHT = color.rgb(24, 28, 58);
const SHADOW = color.rgba(0, 0, 0, 0.35);
const GRASS = color.hsl(104, 0.45, 0.46);

/// What the village is drawn in, from light to dark.
const PALETTE = ["#f4e3b2", "#e8a33d", "#c8553d", "#7a2e3a", "#2d1b33"];

/// The sky, from noon to midnight.
function sky(hour: number): Color {
  if (hour < 18) { return SKY; }
  return color.lerp(color.orange, NIGHT, (hour - 18) / 6);
}

function draw() {
  canvas.setBackgroundColor(sky(20));
  canvas.setColor(color.white);
  canvas.print("Good evening", 12, 12);
}
