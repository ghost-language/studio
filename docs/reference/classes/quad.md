# Quad

A rectangular part of an image, for use with `Image.drawQuad()`.

```ghost
import { Quad } from "lumen:canvas";
import { Image } from "lumen:image";

let tiles = new Image("tiles.png");
let grass = new Quad(16, 0, 16, 16);

function draw() {
    tiles.drawQuad(grass, 100, 100);
}
```

Import it from `lumen:canvas`. If all parts have the same size, a `Spritesheet` is easier to use.

### `new Quad(x: number, y: number, width: number, height: number)`

Creates a quad from a rectangle, in pixels of the image.

### `setViewport(x: number, y: number, width: number, height: number)`

Changes the rectangle.

### `getX(): number`

Returns the left edge, in pixels.

### `getY(): number`

Returns the top edge, in pixels.

### `getWidth(): number`

Returns the width, in pixels.

### `getHeight(): number`

Returns the height, in pixels.
