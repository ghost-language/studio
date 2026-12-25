# Animation

An animation made of frames from a `Spritesheet`.

```ghost
import { Animation, Spritesheet } from "lumen:image";

let sheet = new Spritesheet("people.png", 16, 24);
let walk = new Animation(sheet, [4, 5, 6, 7], 0.16);

function update(dt) {
    walk.update(dt);
}

function draw() {
    walk.draw(100, 100);
}
```

Import it from `lumen:image`. For sprites from the sprite editor, use a `Sprite` instead, which already has its animations.

## Drawing

### `new Animation(sheet: Spritesheet, frames: list, seconds: number, mode = "loop")`

Creates an animation from frame numbers, each shown for the given number of seconds. `mode` is `"loop"` to repeat, `"ping-pong"` to play back and forth, or `"once"` to stop at the last frame.

### `update(seconds?: number)`

Advances the animation. Without an argument, it uses the duration of the last frame.

### `draw(x: number, y: number, rotation: number = 0, scaleX: number = 1, scaleY: number = scaleX, originX: number = 0, originY: number = 0)`

Draws the current frame. Angles are in radians, and a negative scale mirrors the image. The origin is the point that is placed at `x` and `y`, and the image rotates around it.

## Playback

### `play()`

Starts or resumes playback.

### `pause()`

Pauses on the current frame.

### `resume()`

Resumes after a pause.

### `stop()`

Stops and returns to the first frame.

### `reset()`

Restarts from the first frame.

### `seek(seconds: number)`

Jumps to a time in the animation.

### `clone(): Animation`

Returns a copy with its own playback state. Use one for each character that plays the animation separately.

### `getDuration(): number`

Returns the duration of each frame, in seconds.

### `setDuration(seconds: number)`

Sets the duration of each frame, in seconds.

### `getSpeed(): number`

Returns the playback speed. 1 is normal speed.

### `setSpeed(speed: number)`

Sets the playback speed. 2 is twice as fast, and a negative speed plays backwards.

### `getMode(): string`

Returns the playback mode: `"loop"`, `"ping-pong"` or `"once"`.

### `setMode(mode: string)`

Sets the playback mode: `"loop"`, `"ping-pong"` or `"once"`.

## State

### `isPlaying(): boolean`

Returns whether the animation is playing.

### `isPaused(): boolean`

Returns whether the animation is paused or stopped.

### `isFinished(): boolean`

Returns whether a `"once"` animation has reached its last frame.

### `getFrame(): number`

Returns the number of the current frame in the spritesheet.

### `getFrameCount(): number`

Returns the number of frames in the animation.

### `getElapsed(): number`

Returns the current playback time, in seconds.

### `getLength(): number`

Returns the total length, in seconds.

### `getSheet(): Spritesheet`

Returns the spritesheet that the frames come from.
