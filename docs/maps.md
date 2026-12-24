# Maps and tiles

A map is made of three files, all of which can be read by a person:

```
island.png      the tiles, drawn beside each other
island.tiles    what is known of them: what is in the way, flags, terrains, animations, values
island.map      layers of tiles, and objects
```

⇧⌘M makes a map, from a picture or from tiles that are there already. *New tiles…* in the palette
(⌘K) makes an empty picture for tiles and what goes with it. A map that was made with Tiled opens too,
and one press makes ours of it; the old file stays as it is. It is Ctrl in place of ⌘ on Windows and
Linux.

## Drawing the tiles

A picture that has a `.tiles` beside it opens in the editor for sprites, which then knows its tiles:

- **What is drawn stays in the tile where it began** (⇧I). Filling, mirroring and the wand do too, and
  *Move* moves what is in one tile. Turn it off for a tree that is two tiles tall.
- **⇧T has a tile go on in itself**: what leaves on the right comes in on the left. The preview
  under the palette shows it three by three, so that every seam is seen while it is drawn. *Move* then
  goes around too, which brings the seam to the middle.
- **A tile that moves plays in the preview**, whichever of its pictures is drawn.
- **Select takes whole tiles**, and what is pulled goes from tile to tile.

The button with tiles in the band over the canvas goes to what is known of them, and the pencil there
goes back. A map shows what is drawn at once, before it is saved.

## What is known of a tile

| Key | | |
|---|---|---|
| 1 | Collision | Choose what part of a tile is in the way and press the tiles. Pull the corners of the large picture for any other shape, of up to 16 corners. *Only from above* makes a platform. |
| 2 | Flags | What a tile is, in names of your own: water, a ladder, something that hurts. A tile can have several. |
| 3 | Terrains | Grass, water or a path, whose edges are drawn by themselves. Drag over a block of tiles with a border, over the inner corners as a *hole*, or press single sides. |
| 4 | Animations | Drag over the tiles that one shows one after the other. A press chooses one, for how long each is seen. |
| 5 | Values | Anything else, as a name and a value |

The right button takes away. So does pressing a shape, a flag or a side that is there already.

## The map

| Key | Tool | |
|---|---|---|
| B | Stamp | One tile or a block of them, from the sheet under the map. With a terrain, it draws that. Shift goes on in a line. |
| E | Eraser | The right button erases with every tool. |
| I | Pick | Takes tiles from the map for the brush |
| G, L, U | Fill, line, rectangle | |
| M | Select | Shift adds, and Alt takes away. Pull what is selected to move it, with Alt for a copy. |
| O | Object | A point or a box with a name, a kind and values |
| H | Move the map | Space, or the middle button, does it with every tool. |

X, Y and Z flip and turn the brush, and R picks from it at random. ⇧G shows the grid, ⇧S what is in the
way, and Tab hides the tiles.

Each layer says what of it is in the way: the tiles that say so themselves, every one, none, or that it
*opens the way*, as a bridge does over a river.

## In a game

```ghost
import { Tilemap } from "lumen:map";

let island = new Tilemap("resources/island.map");

function update(dt) {
    let moved = island.move(hero.x, hero.y, 10, 6, x * 60 * dt, y * 60 * dt);
    hero.x = moved.x;
    hero.y = moved.y;
    if (island.hasFlag("water", hero.x, hero.y, 10, 6)) { swim(); }
}

function draw() {
    island.drawBelow("Above");
    drawHero();
    island.drawAbove("Ground");
}
```

`move` stops at what is in the way and slides along it, up and down slopes too. Save the map or its
tiles while the game runs, and the game has it at once. Lumen's README has the rest under *Tilemap*,
and `examples/10_maps` is a small one.

## The files

```json
{
  "version": 1,
  "picture": "island.png",
  "width": 16,
  "height": 16,
  "solid": [5, 8, 42],
  "shapes": { "42": "5,4 11,4 11,16 5,16" },
  "platforms": [9],
  "flags": [{ "name": "water", "color": "#2379ea", "tiles": [5, 8] }],
  "animations": [{ "tile": 5, "frames": [5, 6, 7, 6], "time": 260 }],
  "terrains": [{ "name": "Path", "color": "#c79a62", "tiles": { "12": "e se s" } }],
  "values": { "46": { "says": "Welcome" } }
}
```

Tiles count from 0, from left to right and from the top down. A solid tile without a shape is in the
way as a whole, and a shape is its corners in pixels of the tile. A terrain says for each tile on which
sides it goes on. `margin` and `spacing` are there if the picture has room around its tiles or between
them.

In a `.map` each layer has a `name`, whether it is `visible` and `locked`, and an `opacity`. One with
tiles names its sheet, says what `collision` it has (`tiles`, `all`, `nothing` or `open`), and has a text
for each row, with a number for each tile and `.` where there is none. One with objects has a list of
them. What a newer version has added stays in both files when they are saved here.
