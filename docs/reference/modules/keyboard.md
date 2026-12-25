# lumen:keyboard

Reads the keyboard.

```ghost
import "lumen:keyboard";

let x = 100;

function update(dt) {
    if (keyboard.isDown("Left", "A")) { x -= 120 * dt; }
    if (keyboard.isDown("Right", "D")) { x += 120 * dt; }
}
```

Key names are `"A"`, `"Space"`, `"Left"`, `"Return"`, `"Escape"`, `"F1"` and so on. They aren't case-sensitive. Each
function accepts several keys and returns `true` if any of them matches. An unknown name is an error.

For menus and text fields, use the callbacks `keypressed()` and `textinput()` instead.

## Keys

### `isDown(...keys: string): boolean`

Returns whether a key is held down.

### `isUp(...keys: string): boolean`

Returns whether a key is not held down.

### `wasPressed(...keys: string): boolean`

Returns whether a key was pressed since the last frame. This is true once for each press, which suits jumping and shooting.

### `wasReleased(...keys: string): boolean`

Returns whether a key was released since the last frame.

## Text input

### `startTextInput()`

Starts text input. `textinput()` is called with the text that is typed, including accents and input methods. On touch devices, the on-screen keyboard appears.

### `stopTextInput()`

Stops text input.

### `isTextInputActive(): boolean`

Returns whether text input is active.
