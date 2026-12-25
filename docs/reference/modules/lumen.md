# lumen:lumen

Controls the engine.

```ghost
import "lumen:lumen";

function keypressed(key) {
    if (key == "Escape") { lumen.quit(); }
}
```

### `quit()`

Quits the game after the current frame.

### `setTargetFps(frames: number)`

Sets the maximum number of frames per second. 0 removes the limit.

### `getTargetFps(): number`

Returns the maximum number of frames per second.

### `version: string`

The version of Lumen.
