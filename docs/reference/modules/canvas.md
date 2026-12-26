# lumen:canvas

Draws shapes and text, and sets colors, transforms and render targets.

```ghost
import "lumen:canvas";
import "lumen:color";

function draw() {
    canvas.setColor(color.orange);
    canvas.filledCircle(100, 80, 24);
    canvas.setColor(color.white);
    canvas.print("Hello!", 70, 120);
}
```

The origin is the top-left corner, with `x` to the right and `y` down. Call these functions from `draw()`.
The color, line width, blend mode, scissor and transform are reset before each frame. Only the font is kept.

This module also contains the classes `Target`, `Quad`, `Shader` and `Particles`.

## Shapes

### `rectangle(x: number, y: number, width: number, height: number)`

Draws the outline of a rectangle, with its top-left corner at `x` and `y`.

### `filledRectangle(x: number, y: number, width: number, height: number)`

Draws a filled rectangle.

```ghost
import "lumen:canvas";
import "lumen:color";

function drawHealth(health, most) {
    canvas.setColor(color.darkGray);
    canvas.filledRectangle(10, 10, 100, 8);
    canvas.setColor(color.red);
    canvas.filledRectangle(10, 10, 100 * health / most, 8);
}
```

### `circle(x: number, y: number, radius: number, corners?: number)`

Draws the outline of a circle around `x` and `y`. The number of corners is chosen so that it looks round. Set it to draw a regular polygon: 6 makes a hexagon.

### `filledCircle(x: number, y: number, radius: number, corners?: number)`

Draws a filled circle.

### `ellipse(x: number, y: number, radiusX: number, radiusY: number, corners?: number)`

Draws the outline of an ellipse, with a horizontal and a vertical radius.

### `filledEllipse(x: number, y: number, radiusX: number, radiusY: number, corners?: number)`

Draws a filled ellipse. Flat ones make good shadows.

### `arc(x: number, y: number, radius: number, start: number, end: number, corners?: number)`

Draws the outline of a slice of a circle, from one angle to another. Angles are in radians: 0 points right, and they increase clockwise.

### `filledArc(x: number, y: number, radius: number, start: number, end: number, corners?: number)`

Draws a filled slice of a circle.

```ghost
import "ghost:math";
import "lumen:canvas";

// Draws a cooldown as a pie chart.
function drawCooldown(share) {
    canvas.filledArc(40, 40, 16, -math.pi / 2, -math.pi / 2 + share * math.tau);
}
```

### `polygon(...points: number)`

Draws the outline of a polygon, from the `x` and `y` of each corner. It needs at least three corners. You can also pass a single list of numbers.

### `filledPolygon(...points: number)`

Draws a filled polygon, from the `x` and `y` of each corner.

```ghost
import "lumen:canvas";

function draw() {
    canvas.filledPolygon(50, 20, 80, 70, 20, 70);
}
```

### `line(...points: number)`

Draws a line through two or more points, from the `x` and `y` of each. You can also pass a single list of numbers.

### `point(...points: number)`

Draws one or more points, from the `x` and `y` of each. Set their size with `canvas.setPointSize()`.

## Text

### `print(text, x: number, y: number, rotation: number = 0, scaleX: number = 1, scaleY: number = scaleX, originX: number = 0, originY: number = 0)`

Draws text with its top-left corner at `x` and `y`. Values that aren't strings are converted.

### `printf(text, x: number, y: number, limit: number, align = "left", rotation: number = 0, scaleX: number = 1, scaleY: number = scaleX, originX: number = 0, originY: number = 0)`

Draws text, wrapped to a maximum width of `limit`. `align` is `"left"`, `"center"` or `"right"`.

```ghost
import "lumen:canvas";
import "lumen:window";

function draw() {
    canvas.printf("Press Space to start", 0, 80, window.width, "center");
}
```

### `setFont(font: Font)`

Sets the font for `print()` and `printf()`. Unlike the other settings, the font is kept between frames, so you can set it once in `load()`.

### `getFont(): Font`

Returns the current font.

### `resetFont()`

Switches back to the default font.

## Colors and lines

### `setColor(red: Color | number, green?: number, blue?: number, alpha: number = 1)`

Sets the drawing color: a `Color`, or red, green and blue from 0 to 255. Images and text are tinted with it, so set it to `color.white` to draw images in their own colors.

```ghost
import "lumen:canvas";
import "lumen:color";

function draw() {
    canvas.setColor(color.hex("#ffcc00"));
    canvas.filledCircle(40, 40, 20);
    canvas.setColor(255, 255, 255, 0.5);
    canvas.filledCircle(60, 40, 20);
}
```

### `getColor(): Color`

Returns the drawing color.

### `setBackgroundColor(red: Color | number, green?: number, blue?: number, alpha: number = 1)`

Sets the background color. It is kept until you change it, so you can set it once in `load()`.

### `clear(red?: Color | number, green?: number, blue?: number, alpha: number = 1)`

Fills everything with a color, or with the background color. The window is cleared automatically before each frame, but a `Target` isn't.

### `setLineWidth(width: number)`

Sets the width of lines and outlines, in pixels.

### `getLineWidth(): number`

Returns the width of lines and outlines, in pixels.

### `setPointSize(size: number)`

Sets the size of points, in pixels.

### `setBlendMode(mode: string)`

Sets how new pixels are combined with those below: `"alpha"` for normal drawing, `"add"` to brighten, such as for light and fire, `"multiply"` to darken, or `"none"` to replace.

## Transforms

Transforms apply to everything that is drawn afterwards, and they accumulate: a scale of 2 after a scale of 3 is a scale of 6. Use `canvas.push()` and `canvas.pop()` to limit them. This is how to make a camera:

```ghost
import "lumen:canvas";

let camera = { x: 0, y: 0 };

function draw() {
    canvas.push();
    canvas.scale(3);
    canvas.translate(-camera.x, -camera.y);
    // Draw the world here.
    canvas.pop();

    canvas.print("Score", 20, 20); // not affected by the camera
}
```

### `push(what = "transform")`

Saves the current transform until `canvas.pop()`. With `"all"`, it also saves the color, line width, point size, blend mode and scissor.

### `pop()`

Restores what the last `canvas.push()` saved.

### `translate(x: number, y: number)`

Moves everything that is drawn afterwards.

### `scale(x: number, y: number = x)`

Scales everything that is drawn afterwards. A negative scale mirrors it.

### `rotate(angle: number)`

Rotates everything that is drawn afterwards around the origin, in radians. To rotate around another point, move the origin there first with `canvas.translate()`.

### `shear(x: number, y: number)`

Slants everything that is drawn afterwards.

### `origin()`

Resets the transform, so that 0, 0 is the top-left corner of the screen.

### `toScreen(x: number, y: number): list`

Converts a position in the world to a position on the screen, as `[x, y]`.

### `toWorld(x: number, y: number): list`

Converts a position on the screen to a position in the world, as `[x, y]`. Use it to find what was clicked while a camera is active.

### `getVisible(): list`

Returns the visible part of the world as `[x, y, width, height]`. In a large world, only draw what is inside it.

```ghost
import "ghost:math";
import "lumen:canvas";

function drawGrid(size) {
    let [left, top, width, height] = canvas.getVisible();
    for (let x in math.floor(left / size)..math.ceil((left + width) / size)) {
        canvas.line(x * size, top, x * size, top + height);
    }
}
```

## Output

### `width: number`

The width of the window, or of the current `Target`.

### `height: number`

The height of the window, or of the current `Target`.

### `setTarget(target: Target? = null)`

Draws to a `Target` instead of the window. Call it without an argument to draw to the window again. A target starts without a transform.

### `setShader(shader: Shader? = null)`

Draws with a `Shader`. Call it without an argument to stop using a shader.

### `setScissor(x: number, y: number, width: number, height: number)`

Limits drawing to a rectangle, such as for a scrolling list. The rectangle goes through the transform like everything that is drawn, so inside a camera it is a place in the world.

### `clearScissor()`

Removes the scissor.

### `screenshot(path: string): string`

Saves a screenshot as a PNG in the game's save folder and returns its path.
