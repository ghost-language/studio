# Sprites

Open a PNG or a `.sprite`, or make a new one with ⇧⌘N. It is Ctrl in place of ⌘ on Windows and Linux,
and Alt in place of ⌥.

What is set about a tool is over the canvas, the colours are on the left, the tools on the right, and
the layers and frames at the bottom. Everything that can be done is also in the palette (⌘K) and in
the menu at the right end of the band over the canvas.

## Tools

| Key | Tool | |
|---|---|---|
| B | Pencil | Shift draws a line from where it was last, and ⌘ too keeps to even angles. *Pixel-perfect* takes the corners out of thin lines, and *Steady* calms a shaky hand. |
| S | Spray | |
| E | Eraser | |
| I | Pick a colour | Alt does it with every tool that draws. |
| G | Fill | How different a colour can be, whether it has to touch, and whether all layers count |
| ⇧G | Gradient | Along a line or in a circle, smooth or in a pattern of dots |
| L, ⇧L | Line, curve | Shift keeps to even angles. |
| U, ⇧U | Rectangle, ellipse | Shift for a square or a circle, ⌘ from the middle. Space moves it while it is drawn. |
| D, ⇧D | Contour, polygon | A shape that is filled when it is closed, or only its line |
| T | Text | Click where it begins and type. It is a piece of its own at first, so it can be moved. The fonts are Silver, which games have too, and those in the folder of the game. |
| R, J | Blur, jumble | |
| ⇧C | Slice | Drag to mark a part of the sprite and give it a name. |
| M, ⇧S | Select a rectangle or an ellipse | Shift adds and Alt takes away. With both held, only what overlaps stays. |
| Q, ⇧Q | Lasso, polygonal lasso | |
| W | Magic wand | |
| V | Move | Pull the corners to scale, and turn it from outside them. Shift keeps its shape, Alt keeps its middle. |
| H, Z | Move the canvas, zoom | Space, or the middle button, moves it with every tool. |

The left button draws with the front colour and the right one with the back colour. X swaps them, and
`[` and `]` change the size of the brush.

**Inks** say what is done with the colour: *paint* it over, *replace* what is there, *keep* to what is
drawn already, go *behind* it, or *shade* through the colours that are marked in the palette (click
one, then Shift-click another).

**Any piece of a picture can be a brush**: select it and press ⇧B.

## Colours

Click a colour of the palette for the front, right-click for the back. Its menu has palettes to start
with, sorts them, makes one of the colours in the sprite, has the sprite use no others, and opens and
saves the files that sites such as Lospec have.

⌘U adjusts hue, saturation, brightness and contrast, ⇧R replaces a colour and ⇧O draws an outline. The
canvas shows it before it is done. All of them work on what is selected or picked, or on the layer.

## Layers, frames and animations

A row is a layer and a column is a frame. Drag over cels or numbers to pick several, and drag a cel to
move it (with ⌘, a copy goes there). Right-click for more. Double-click a layer to name it. A layer has
a blend mode and an opacity, and can be hidden, locked or in a group.

| Key | |
|---|---|
| ⌥N, ⌥B, ⌥M | A new frame: a copy, an empty one, or one with linked cels, which stay the same |
| ⌥C | Delete the frames |
| `,` and `.` | The frame before, and the next one |
| Enter | Play, or stop |
| F2 | Make an animation of the frames that are picked, with a name for the game |
| F3 | See through to the frames before, in red, and after, in blue |
| F7 | Show or hide the preview, which always plays |
| Tab | Hide the timeline |

⇧M mirrors whatever is drawn, ⇧T repeats the sprite as a tile while you draw, ⌘' hides the lines between
the pixels, and C changes the size of the canvas.

## Slices

A slice is a rectangle with a name, the same in every frame. A game asks for it: where a sword hits, or
where a hat goes. Take the Slice tool and drag to make one. Click one to choose it, pull its sides, and
set its name and numbers over the canvas. ⌫ deletes it.

```ghost
let hand = hero.getSlice("hand");
sword.draw(x + hand.x, y + hand.y);
```

## Reference image

*Reference Image…* in the menu over the canvas puts a picture under the sprite, to draw after. It keeps
its own size, so a photo stays sharp. Drag it to where it belongs, and set how large it is and how much of
it is seen. It is in the `.sprite`, and never in the picture or in the game.

## Tiles

A picture with a `.tiles` beside it is a sheet of tiles, and what is drawn keeps to them.
[maps.md](maps.md) says how.

## Saving

⌘S. A PNG stays a PNG for as long as it is one picture. Once it has layers or frames, it is kept as a
`.sprite` beside the PNG, and goes on to write the PNG for the game. A new sprite writes one from the
start, and the details on the right turn that off.

With several frames, the PNG has all of them in equal cells, as a game reads them. A sheet that was taken apart keeps its rows:

```ghost
let hero = new Spritesheet("resources/hero.png", 32, 32);
```

A game can also load the `.sprite` itself, which knows its animations by name:

```ghost
import { Sprite } from "lumen:image";

let cat = new Sprite("resources/cat.sprite");
cat.play("walk");
```

What isn't saved is put aside every few seconds, and is there again after the app was closed or has
crashed. A sprite that was changed in another app shows up at once. If it was changed here too, you are
asked which one stays.

## What is in a `.sprite`

It is a ZIP. Name it `.zip`, or open it with anything that unpacks those:

```
hero.sprite
  sprite.json      size, layers, frames, animations and palette
  sheet.png        every frame as it is seen, in a grid
  cels/1.png       what is drawn on one layer in one frame, and no larger than it has to be
  cels/2.png
  editor/reference.png  the picture to draw after, if there is one
```

```json
{
  "version": 1,
  "width": 32,
  "height": 32,
  "sheet": "sheet.png",
  "columns": 2,
  "exports": "hero.png",
  "frames": [{ "time": 240 }, { "time": 90 }],
  "animations": [
    { "name": "hop", "from": 0, "to": 1, "direction": "forward", "color": "#3e63dd" }
  ],
  "layers": [
    {
      "id": 1,
      "name": "body",
      "kind": "layer",
      "visible": true,
      "locked": false,
      "opacity": 255,
      "blend": "normal",
      "linked": false,
      "cels": [{ "frame": 0, "x": 6, "y": 11, "picture": "cels/1.png" }]
    }
  ],
  "palette": ["#1a1c2c", "#5d275d"]
}
```

`slices` are there if the sprite has any, each with `name`, `x`, `y`, `width` and `height`, and so is
`reference`. Frames count from 0, times are in milliseconds, and the lowest layer is the first. Two cels with the
same picture are linked. What a newer version has added stays in the file when it is saved here.
