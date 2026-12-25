# Maps and tiles

A map is made of three files, all of which can be read by a person:

```
island.png      the tiles, drawn beside each other
island.tiles    what is known of them: what is in the way, flags, auto tiles, animations, depth, values
island.map      layers of tiles, and objects
```

⇧⌘M makes a map, from a picture or from tiles that are there already. *New tileset…* in the palette
(⌘K) makes an empty picture for tiles and what goes with it. A map that was made with Tiled opens too,
and one press makes ours of it; the old file stays as it is. It is Ctrl in place of ⌘ on Windows and
Linux.

## Drawing the tiles

A picture that has a `.tiles` beside it opens in the editor for sprites, which then knows its tiles:

- **What is drawn stays in the tile where it began** (⇧I). Filling, mirroring and the wand do too, and
  *Move* moves what is in one tile. Turn it off for a tree that is two tiles tall.
- **⇧T has a tile go on in itself**: what leaves on the right comes in on the left. The
  preview on the right shows it three by three, so that every seam is seen while it is drawn. *Move* then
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
| 3 | Auto tiles | Grass, water or a path, whose edges are drawn by themselves. Choose how its tiles are laid out in the picture and press the first of them. More on this below. |
| 4 | Animations | Drag over the tiles that one shows one after the other. A press chooses one, for how long each is seen. |
| 5 | Depth | Drag over all of a tree or a house, and it stands: whoever is in front of its foot covers it, and whoever is behind it is covered. A press chooses one, to say how far its foot is over the bottom. |
| 6 | Values | Anything else, as a name and a value |

The right button takes away. So does pressing a shape, a flag or a side that is there already.

### Auto tiles

What a tile looks like depends on which of the eight tiles around it are of the same terrain. That
makes 47 shapes. They don't all have to be drawn, and it doesn't matter who laid them out:

| Layout | |
|---|---|
| 5 × 3 | A border around a middle, and the four inner corners on its right |
| 3 × 3, Corners | The same in two places. The corners are the ones around an island in the water. |
| 4 × 4 | A border around a middle, and single rows and columns beside it |
| 12 × 4 | All 47, as in Godot's template |
| 7 × 7 | All 47, where each goes on in the one beside it |
| RPG Maker | 2 × 3 tiles, whose quarters make up all the others |
| Middle | Drag over any number of tiles that are all in the middle |
| By hand | Press the parts of a tile where it goes on |

The layout is shown under the pointer before it is pressed, and the right button takes it away.

- **Make the other 34** draws the shapes that are missing from those that are there: a border, its
  middle and the inner corners are enough. They go under everything else in the picture, where they can
  be drawn on and undone, and are saved with the tiles. After drawing on the first ones, *Make them
  again* does so in the same places. Where a border is so wide that nothing would be left of a path of
  one tile, it is moved outwards there.
- **Try it** is a small map to draw on, which shows at once how the edges come together.
- **Shown as** is the tile that stands for all of them, at the pointer and wherever they are chosen. It
  is the middle one until another is chosen.
- **Chance** is for two or more tiles of one shape. The tile with a 5 comes up five times as often as
  one with a 1, such as plain grass and grass with a flower.
- **Goes on into** has a terrain without an edge towards another, as a path at its bridge.

## The map

| Key | Tool | |
|---|---|---|
| B | Stamp | One tile or a block of them, from the sheet under the map. With a terrain, it draws that. Shift goes on in a line. |
| E | Eraser | The right button erases with every tool. |
| I | Pick | Takes tiles from the map for the brush |
| G, L, U | Fill, line, rectangle | |
| M | Select | Shift adds, and Alt takes away. Pull what is selected to move it, with Alt for a copy. |
| O | Object | A point, a box or a polygon with a name, a kind and values |
| H | Move the map | Space, or the middle button, does it with every tool. |

X, Y and Z flip and turn the brush, and R picks from it at random. ⌘' shows the grid, ⇧S what is in the
way, and Tab hides the tiles.

**Brushes** that are needed again and again, such as a house, are saved with the bookmark over the map.
They are to the right of the tiles, and stay in the file of the map.

**An object** is a point, a box or a polygon. *Shape* changes it from one to another. Pull the corners of
a polygon, or the dot in the middle of a line to make another corner. The right button deletes one. Corners
go to half tiles, and with Alt to every pixel. *Add Link* gives an object a value that leads to another
one, which an arrow on the map shows: a switch to its gate, or one end of a tunnel to the other. A link
goes on leading there when the other object is renamed.

**A layer** has an opacity, a tint that its colors are multiplied with, and a parallax. That is how far it moves
in a game while the map moves by 100%: mountains in the distance have 50%, and what is right before the
eyes 130%. The editor always shows a layer where its tiles are.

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
    island.drawSorted([{ y: hero.y + 6, draw: drawHero }]);
}
```

`getObjectsAt(x, y)` answers the objects that a place is in, and `points` of an object has its corners, for
`canvas.polygon()`. A link is the name of the other object, for `getObject()`.

`drawSorted` draws the map and what is given to it from the back to the front: `y` is where somebody's
feet are, and *Depth* says it of the tiles. `drawBelow` and `drawAbove` draw some of the layers only.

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
  "depth": { "32": 16, "42": 0 },
  "values": { "46": { "says": "Welcome" } }
}
```

Tiles count from 0, from left to right and from the top down. A solid tile without a shape is in the
way as a whole, and a shape is its corners in pixels of the tile. A terrain says for each tile on which
sides it goes on, and has `often`, `joins`, `made`, `maker` and `shown` if they are needed: how often tiles
come up, the terrains it goes on into, the tiles that were made for it, the first of RPG Maker's, and
the one that stands for them all. `depth`
is how many pixels the foot of a tile is below its own bottom, which can be less than 0. `margin` and `spacing` are there if the picture has room around its tiles or between
them.

In a `.map` each layer has a `name`, whether it is `visible` and `locked`, and an `opacity`. One with
tiles names its sheet, says what `collision` it has (`tiles`, `all`, `nothing` or `open`), and has a text
for each row, with a number for each tile and `.` where there is none. One with objects has a list of
them, with `corners` for a polygon, which are counted from where the object is. `tint` and `parallax` are
there if they aren't as usual, and a link is `{ "object": "gate" }`. `brushes` are the saved ones, each with
its `tiles` and `rows`. What a newer version has added stays in both files when they are saved here.
