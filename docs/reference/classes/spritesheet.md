# Spritesheet

An image split into frames of the same size. Frames are numbered from 0, row by row.

```ghost
import { Spritesheet } from "lumen:image";

let icons = new Spritesheet("icons.png", 16);
let people = new Spritesheet("people.png", 16, 24);

function draw() {
    people.draw(4, 100, 100);
}
```

Import it from `lumen:image`.

### `new Spritesheet(image: string | Image, width: number, height: number = width)`

Splits an image into frames of the given size. `image` is a path or an `Image`.

### `draw(frame: number, x: number, y: number, rotation: number = 0, scaleX: number = 1, scaleY: number = scaleX, originX: number = 0, originY: number = 0)`

Draws a frame. Angles are in radians, and a negative scale mirrors the image. The origin is the point that is placed at `x` and `y`, and the image rotates around it.

### `getQuad(frame: number): Quad`

Returns the position of a frame in the image, as a `Quad`.

### `getImage(): Image`

Returns the whole image.

### `getCount(): number`

Returns the number of frames.

### `getColumns(): number`

Returns the number of columns.

### `getRows(): number`

Returns the number of rows.

### `getFrameWidth(): number`

Returns the width of a frame, in pixels.

### `getFrameHeight(): number`

Returns the height of a frame, in pixels.

### `getFrameDimensions(): list`

Returns the size of a frame as `[width, height]`.
