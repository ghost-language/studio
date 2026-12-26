# Cameras and large worlds

Move, rotate and scale what you draw, and keep drawing fast in large worlds.

## Coordinates

The origin is the top-left corner of the window, with x to the right and y down. The canvas applies the current
transform to every coordinate, which is how cameras and zoom work.

```ghost
import "lumen:canvas";
import { Sprite } from "lumen:image";
import { Tilemap } from "lumen:map";

let village = new Tilemap("village.map");
let hero = new Sprite("hero.sprite");
let place = { x: 200, y: 120 };

function draw() {
    canvas.push();                 // save the transform
    canvas.translate(canvas.width / 2, canvas.height / 2);
    canvas.scale(3);               // zoom to 300%
    canvas.translate(-place.x, -place.y);

    village.draw();                // uses the camera
    hero.draw(place.x, place.y);

    canvas.pop();                  // restore the transform
    canvas.print("Score", 20, 20); // not affected by the camera
}
```

This camera keeps the hero in the center of the window. Read the transforms from last to first: the hero moves to 0, 0,
then everything is scaled, and then it moves to the center of the window.

Transforms accumulate: `canvas.scale(2)` after `canvas.scale(3)` scales by 6. `canvas.push("all")` also saves the color,
line width, point size, blend mode and scissor, and `canvas.pop()` restores them.

`canvas.toWorld(x, y)` and `mouse.getWorldPosition()` convert a screen position to a world position. Use them to find
what the player clicked while a camera is active.

`canvas.getVisible()` returns the visible part of the world as `[x, y, width, height]`. In a world larger than the
window, use it to draw only what the player can see.

```ghost
import "ghost:math";
import "lumen:canvas";

function visibleColumns(tileSize, columns) {
    let [left, _, width] = canvas.getVisible();
    let first = math.max(0, math.floor(left / tileSize));
    let last = math.min(columns - 1, math.ceil((left + width) / tileSize));
    return [first, last];
}
```

A `Tilemap` does this automatically.

## Performance

Lumen batches sprites automatically. Consecutive draws that share a texture, blend mode, shader and scissor are sent to
the GPU in a single call, and sprites outside the window are skipped. Drawing a map with thousands of tiles from one
tileset takes one call.

Two things split a batch:

- **Drawing a shape between sprites.** Draw order is always kept, so a rectangle between every two sprites means one call
  for each sprite. Draw all sprites first and the shapes afterwards where you can.
- **Switching to another texture.** Small images share one large texture, so sprites from several files usually still
  batch together. Large images, and images with `setFilter("linear")`, have their own texture.

As a guideline, moving and drawing 10,000 sprites takes about 2 ms per frame on one core. At 60 frames per second, you
have 16 ms.

For sparks, smoke and other effects with many small things, use `Particles`. Lumen moves them all itself and draws them in
one call, so a game can have tens of thousands of them.

Loading the same file twice returns the same image, and `clip()` reuses existing views, so you can create images and
spritesheets wherever you need them.
