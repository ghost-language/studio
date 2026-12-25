# lumen:color

Creates colors, and has a set of named colors.

```ghost
import "lumen:color";

const SKY = color.hex("#87ceeb");
const SHADOW = color.black.withAlpha(0.3);
```

Red, green and blue range from 0 to 255, and alpha from 0 to 1. All functions return a `Color`.

## Creating colors

### `rgb(red: number, green: number, blue: number, alpha: number = 1): Color`

Creates a color from red, green and blue.

### `rgba(red: number, green: number, blue: number, alpha: number = 1): Color`

Same as `color.rgb()`.

### `hex(text: string): Color`

Creates a color from a hex string: `#f80`, `#ff8800`, or `#ff880080` with an alpha.

### `hsl(hue: number, saturation: number, lightness: number, alpha: number = 1): Color`

Creates a color from its hue in degrees, and its saturation and lightness from 0 to 1.

```ghost
import "lumen:canvas";
import "lumen:color";

function draw() {
    for (let step in 0..<36) {
        canvas.setColor(color.hsl(step * 10, 0.8, 0.6));
        canvas.filledRectangle(step * 8, 0, 8, 40);
    }
}
```

## Named colors

### `black: Color`

`#000000`.

### `white: Color`

`#ffffff`. Images are drawn in their own colors with it.

### `transparent: Color`

Fully transparent.

### `red: Color`

`#e03c3c`.

### `green: Color`

`#48b860`.

### `blue: Color`

`#4080e0`.

### `yellow: Color`

`#f0c848`.

### `orange: Color`

`#e88838`.

### `purple: Color`

`#9660d0`.

### `cyan: Color`

`#48c8d0`.

### `magenta: Color`

`#d858a8`.

### `brown: Color`

`#805838`.

### `gray: Color`

`#808080`.

### `lightGray: Color`

`#c0c0c0`.

### `darkGray: Color`

`#404040`.
