# Target

An off-screen image that you can draw to.

```ghost
import canvas, { Target } from "lumen:canvas";

let stars = new Target(320, 180);

function load() {
    canvas.setTarget(stars);
    for (let count in 1..100) {
        canvas.point(count * 37 % 320, count * 53 % 180);
    }
    canvas.setTarget();
}

function draw() {
    stars.draw(0, 0);
}
```

Import it from `lumen:canvas`. Use a target to draw something complex once and reuse it, or to apply a `Shader` to a whole frame.

### `new Target(width: number, height: number)`

Creates an empty target of the given size.

### `draw(x: number, y: number, rotation: number = 0, scaleX: number = 1, scaleY: number = scaleX, originX: number = 0, originY: number = 0)`

Draws the target like an image. Angles are in radians, and a negative scale mirrors the image. The origin is the point that is placed at `x` and `y`, and the image rotates around it.

### `getWidth(): number`

Returns the width, in pixels.

### `getHeight(): number`

Returns the height, in pixels.

### `getDimensions(): list`

Returns the size as `[width, height]`.
