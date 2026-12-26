# Font

A font for drawing text, at a fixed size.

```ghost
import "lumen:canvas";
import { Font } from "lumen:font";

let title = new Font("fonts/title.ttf", 48);

function draw() {
    let words = "Meadow";
    title.print(words, (canvas.width - title.getWidth(words)) / 2, 60);
}
```

Import it from `lumen:font`. Text is drawn in the current color of the canvas.

## Drawing

### `new Font(path: string, size?: number)`

Loads a font at the given size: a TrueType or OpenType font, or a `.font` drawn in Lumen Studio. Without a size, a
`.font` is as large as it was drawn. With only a size, it uses the font that comes with Lumen.

### `print(text, x: number, y: number, rotation: number = 0, scaleX: number = 1, scaleY: number = scaleX, originX: number = 0, originY: number = 0)`

Draws text with its top-left corner at `x` and `y`.

### `printf(text, x: number, y: number, limit: number, align = "left", rotation: number = 0, scaleX: number = 1, scaleY: number = scaleX, originX: number = 0, originY: number = 0)`

Draws text, wrapped to a maximum width of `limit`. `align` is `"left"`, `"center"` or `"right"`.

### `setLineHeight(height: number)`

Sets the distance between lines, in pixels.

### `getLineHeight(): number`

Returns the distance between lines, in pixels.

### `setSmooth(enabled: boolean)`

Turns antialiasing on or off. Turn it off for pixel fonts. It is already off for a `.font`.

### `isSmooth(): boolean`

Returns whether antialiasing is on.

## Measuring

### `getWidth(text): number`

Returns the width of the text, in pixels.

### `getWrap(text, limit: number): list`

Wraps the text to a maximum width and returns `[width, lines]`: the width of the longest line and a list of all lines.

### `getHeight(): number`

Returns the height of a line, in pixels.

### `getAscent(): number`

Returns the distance from the baseline to the top of the tallest letters.

### `getDescent(): number`

Returns the distance from the baseline to the bottom of the lowest letters.

### `getBaseline(): number`

Returns the distance from the top of a line to its baseline.

### `getSize(): number`

Returns the font size.
