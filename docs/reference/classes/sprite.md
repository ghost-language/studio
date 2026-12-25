# Sprite

An animated sprite from the sprite editor.

```ghost
import { Sprite } from "lumen:image";
import "lumen:keyboard";

let hero = new Sprite("hero.sprite");
let x = 100;

function update(dt) {
    if (keyboard.isDown("Right")) {
        x += 80 * dt;
        hero.play("walk");
    } else {
        hero.play("idle");
    }
    hero.update(dt);
}

function draw() {
    hero.draw(x, 100);
}
```

Import it from `lumen:image`. A sprite starts with its first animation, or plays all frames if it has none. Create one
`Sprite` for each character, since each keeps its own playback state. The file is only loaded once.

## Drawing

### `new Sprite(path: string)`

Loads a `.sprite`. Other images also work, as a sprite with a single frame.

### `update(seconds?: number)`

Advances the animation. Without an argument, it uses the duration of the last frame.

### `draw(x: number, y: number, rotation: number = 0, scaleX: number = 1, scaleY: number = scaleX, originX: number = 0, originY: number = 0)`

Draws the current frame. Angles are in radians, and a negative scale mirrors the image. The origin is the point that is placed at `x` and `y`, and the image rotates around it.

## Playback

### `play(name?: string, mode?: string)`

Plays an animation. **It is safe to call this every frame**: an animation that is already playing continues. `mode` is `"once"` to stop at the last frame or `"loop"` to repeat. Without a name, playback resumes after a pause.

### `pause()`

Pauses on the current frame.

### `resume()`

Resumes after a pause.

### `stop()`

Stops and returns to the first frame of the animation.

### `reset()`

Restarts the animation.

### `seek(seconds: number)`

Jumps to a time in the animation.

### `getSpeed(): number`

Returns the playback speed. 1 is normal speed.

### `setSpeed(speed: number)`

Sets the playback speed. 2 is twice as fast.

### `clone(): Sprite`

Returns a copy with its own playback state, at the same point in the same animation.

## State

### `isPlaying(): boolean`

Returns whether the animation is playing.

### `isPaused(): boolean`

Returns whether the animation is paused or stopped.

### `isFinished(): boolean`

Returns whether a `"once"` animation has reached its last frame.

### `getAnimation(): string?`

Returns the name of the current animation, or `null` if the sprite has none.

### `getAnimations(): list`

Returns the names of all animations.

### `getSlice(name: string): map?`

Returns a slice that was drawn in the editor, with its `name`, `x`, `y`, `width` and `height`, or `null` if there is no slice with that name. Positions are in pixels from the top-left corner of the frame.

```ghost
import { Sprite } from "lumen:image";

let hero = new Sprite("hero.sprite");

function getSwordArea(x, y) {
    let blade = hero.getSlice("blade");
    return { "x": x + blade.x, "y": y + blade.y, "width": blade.width, "height": blade.height };
}
```

### `getSlices(): list`

Returns all slices.

### `getFrame(): number`

Returns the number of the current frame, counted from 0.

### `getFrameCount(): number`

Returns the number of frames in the sprite.

### `getElapsed(): number`

Returns the current playback time, in seconds.

### `getLength(): number`

Returns the length of the animation, in seconds.

### `getWidth(): number`

Returns the width, in pixels.

### `getHeight(): number`

Returns the height, in pixels.

### `getDimensions(): list`

Returns the size as `[width, height]`.

### `getSheet(): Spritesheet`

Returns all frames as a `Spritesheet`.
