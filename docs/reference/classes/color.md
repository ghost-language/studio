# Color

A color, such as those in `lumen:color`. Colors are immutable: methods such as `lerp()` return a new color.

```ghost
import "lumen:color";

let healthy = color.green;
let hurt = color.red;

function colorOf(health) {
    return hurt.lerp(healthy, health / 100);
}
```

### `getRed(): number`

Returns the red component, from 0 to 255.

### `getGreen(): number`

Returns the green component, from 0 to 255.

### `getBlue(): number`

Returns the blue component, from 0 to 255.

### `getAlpha(): number`

Returns the opacity, from 0 to 255. Note that `withAlpha()` takes a value from 0 to 1.

### `withAlpha(alpha: number): Color`

Returns the same color with a different opacity, from 0 to 1.

### `lerp(to: Color, share: number): Color`

Returns a color between this one and `to`. A `share` of 0 is this color and 1 is the other.

### `toHex(): string`

Returns the color as a hex string with its alpha, such as `#ff8800ff`.
