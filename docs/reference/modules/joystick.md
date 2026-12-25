# lumen:joystick

Reads gamepads. They are numbered from 1. A gamepad that isn't connected has no buttons pressed, so you don't need to check
first.

```ghost
import "lumen:joystick";

let x = 100;

function update(dt) {
    x += joystick.getAxis(1, "leftx") * 120 * dt;
    if (joystick.wasPressed(1, "a")) { joystick.vibrate(1, 0.5); }
}
```

Buttons use the names of an Xbox controller for all gamepads: `"a"`, `"b"`, `"x"`, `"y"`, `"start"`, `"back"`,
`"guide"`, `"leftshoulder"`, `"rightshoulder"`, `"leftstick"`, `"rightstick"`, `"dpup"`, `"dpdown"`, `"dpleft"` and
`"dpright"`.

### `isDown(pad: number, button: string): boolean`

Returns whether a button is held down.

### `isUp(pad: number, button: string): boolean`

Returns whether a button is not held down.

### `wasPressed(pad: number, button: string): boolean`

Returns whether a button was pressed since the last frame.

### `wasReleased(pad: number, button: string): boolean`

Returns whether a button was released since the last frame.

### `getAxis(pad: number, axis: string, ignored: number = 0.15): number`

Returns the position of an axis. `"leftx"`, `"lefty"`, `"rightx"` and `"righty"` range from -1 to 1, and `"triggerleft"` and `"triggerright"` from 0 to 1. Values smaller than `ignored`, the dead zone, count as 0.

### `vibrate(pad: number, strong: number, weak: number = strong, seconds: number = 0.2)`

Vibrates the gamepad. `strong` and `weak` set the two motors, from 0 to 1.

### `count: number`

The number of connected gamepads.

### `isConnected(pad: number): boolean`

Returns whether a gamepad with that number is connected.

### `getName(pad: number): string?`

Returns the name of the gamepad, or `null` if it isn't connected.
