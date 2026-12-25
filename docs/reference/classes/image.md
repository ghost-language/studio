# Image

An image, loaded from a PNG, JPEG, GIF or `.sprite` file.

```ghost
import { Image } from "lumen:image";

let tree = new Image("tree.png");

function draw() {
    tree.draw(40, 60);
    tree.draw(120, 60, 0, -1, 1); // mirrored
}
```

Import it from `lumen:image`. Each file is only loaded once, however many images you create from it.

### `new Image(path: string)`

Loads an image from the game's folder.

### `draw(x: number, y: number, rotation: number = 0, scaleX: number = 1, scaleY: number = scaleX, originX: number = 0, originY: number = 0)`

Draws the image with its top-left corner at `x` and `y`. Angles are in radians, and a negative scale mirrors the image. The origin is the point that is placed at `x` and `y`, and the image rotates around it.

### `drawQuad(quad: Quad, x: number, y: number, rotation: number = 0, scaleX: number = 1, scaleY: number = scaleX, originX: number = 0, originY: number = 0)`

Draws the part of the image that a `Quad` describes.

### `clip(x: number, y: number, width: number, height: number = width): Image`

Returns part of the image as a new image. Both share the same pixels, so this uses no extra memory.

### `getWidth(): number`

Returns the width, in pixels.

### `getHeight(): number`

Returns the height, in pixels.

### `getDimensions(): list`

Returns the size as `[width, height]`.

### `getPixel(x: number, y: number): Color`

Returns the color of a pixel. The position has to be inside the image. This is handy for storing levels as small images, with a color for each object.

### `setFilter(filter: string)`

Sets how the image is scaled: `"nearest"` keeps pixels sharp and is the default, and `"linear"` smooths them.
