# lumen:timer

Measures time. All values are in seconds.

```ghost
import "ghost:math";
import "lumen:canvas";
import "lumen:timer";

function draw() {
    canvas.filledCircle(100, 100 + math.sin(timer.time * 3) * 10, 8);
}
```

`update(dt)` already receives the duration of the last frame, which is all that most games need.

### `time: number`

The time since the game started.

### `delta: number`

The duration of the last frame, as passed to `update(dt)`.

### `averageDelta: number`

The average duration of a frame.

### `fps: number`

The number of frames in the last second.

### `frame: number`

The number of frames since the game started.

### `getTime(): number`

Same as `timer.time`.

### `getDelta(): number`

Same as `timer.delta`.

### `getFps(): number`

Same as `timer.fps`.

### `sleep(seconds: number)`

Pauses the program. **The whole game freezes**, so to wait for something, count the time in `update(dt)`, or use an `async` function and `os.wait()`.
