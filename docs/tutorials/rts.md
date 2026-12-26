# Make a real-time strategy game

Build a base, mine ore, raise an army, and flatten whoever lives on the other side of the map. This tutorial makes a
game in the manner of *Command & Conquer*, from an empty folder to a program that you can hand to a friend.

![The finished game](rts/finished.png)

You will write:

- a map that is a text file, with coasts, cliffs and roads that find their own corners
- a camera that moves over it and zooms, and clouds over what nobody has seen
- soldiers and vehicles that find their way, steer through curves, and leave tracks
- tanks that drive in one direction and aim in another
- a sidebar with construction, power, money and production
- factories and barracks with doors that their units come out of
- harvesters that work on their own
- weapons, armor, turrets and explosions
- buildings that snap to a grid, walls, gates, guard towers and sandbags
- an opponent that builds a base and attacks, by the same rules as you

It comes to about 2,900 lines of Ghost. Every chapter ends with something that runs. You should know the basics of the
language: if you don't, read [Your first game](../guides/first-game.md) and Ghost's
[tour](https://github.com/ghost-language/ghost/blob/HEAD/docs/tour.md) first.

| | |
| --- | --- |
| [1. The pictures](#1-the-pictures) | [7. Ore](#7-ore) |
| [2. The ground and the camera](#2-the-ground-and-the-camera) | [8. Shooting](#8-shooting) |
| [3. Soldiers and tanks](#3-soldiers-and-tanks) | [9. Walls and gates](#9-walls-and-gates) |
| [4. Finding the way](#4-finding-the-way) | [10. Clouds and the radar](#10-clouds-and-the-radar) |
| [5. Buildings with doors](#5-buildings-with-doors) | [11. The other side](#11-the-other-side) |
| [6. The sidebar](#6-the-sidebar) | [12. Hand it to somebody](#12-hand-it-to-somebody) |

### How to follow along

Make a folder called `rts`, and copy the folder
[`resources`](https://github.com/ghost-language/studio/tree/HEAD/examples/70_rts/resources) of the finished game into it.
It has the pictures, a map and five sounds. Everything else you write yourself.

Above each piece of code is the file it belongs to, and where in it:

- **is new**: make the file.
- **with the imports**: put it beside the other imports. If there is one like it for that module already, this one takes
  its place.
- **below the imports**: put it right after them.
- **at the top of**, **at the end of**: put it inside of that class, before or after everything else.
- **in place of**: this replaces the function or method of that name, with the comment above it. If the piece has more
  than one of them, the others are new.

If you lose your place, the finished game is in
[`examples/70_rts`](https://github.com/ghost-language/studio/tree/HEAD/examples/70_rts).

## 1. The pictures

The ground is from [Sunnyside World](https://danieldiggle.itch.io/sunnyside) by Daniel Diggle: the grass, the coast, the
cliffs, the paths, the trees and the clouds, on a grid of 16 by 16 pixels. The vehicles, the buildings and the sidebar
were drawn for this tutorial, in the colors of that pack so that they belong on its ground. If you make a game of your own
with the terrain, get the pack from its page and read what the artist allows there. The soldiers began as characters by
[AxulArt](https://axulart.itch.io/small-8-direction-characters).

There are three pictures in `resources`:

- `atlas.png` has the units, the buildings, the effects and the pictures on the buttons
- `ground.png` has the tiles of the terrain
- `panel.png` is the frame of the sidebar

Everything is drawn to one scale. A soldier is 16 pixels high, a tank is as long as three of them, and it just fits
through the door of the factory. Everything is also seen from the same place, half from the side and half from above. So
what lies on the ground looks half as deep as it is wide, which is why a tank is shorter when it drives up than when it
drives to the right. There are eight pictures of each vehicle, one for every 45 degrees.

### A tool to look at them

To draw the tank, the game has to know where in the atlas the tank is, in pixels. Nobody wants to count those, so the
first program is a tool that does.

**`viewer.gs`** is new:

```ghost
// Shows a picture with a grid over it. Draw a box around a part, and where that is gets
// copied. Turn the wheel to zoom, use the arrow keys to move, and Tab for the next picture.

import "ghost:math";
import "lumen:canvas";
import "lumen:color";
import "lumen:keyboard";
import "lumen:mouse";
import "lumen:system";
import "lumen:window";
import { Image } from "lumen:image";

const PICTURES = ["atlas", "ground", "panel"].map((it) => new Image(`resources/${it}.png`));
const CELL = 4;

let shown = 0;
let zoom = 3;
let left = 20;
let top = 50;
let start = [0, 0];

function load() {
    window.setTitle("Atlas");
    window.setMode(1280, 720);
    window.setResizable(true);
}

// The cell of the grid under the mouse, as a column and a row.
function cellUnderMouse() {
    return [((mouse.x - left) / zoom / CELL).floor(), ((mouse.y - top) / zoom / CELL).floor()];
}

function update(dt) {
    let step = 800 * dt;
    if (keyboard.isDown("Left")) { left += step; }
    if (keyboard.isDown("Right")) { left -= step; }
    if (keyboard.isDown("Up")) { top += step; }
    if (keyboard.isDown("Down")) { top -= step; }
    if (!mouse.isButtonDown("left")) { start = cellUnderMouse(); }
}

// The box from where the button went down to where the mouse is, in pixels of the picture.
function box() {
    let [column, row] = cellUnderMouse();
    let x = math.min(column, start[0]) * CELL;
    let y = math.min(row, start[1]) * CELL;
    let width = ((column - start[0]).abs() + 1) * CELL;
    let height = ((row - start[1]).abs() + 1) * CELL;
    return [x, y, width, height];
}

function describe() {
    let [x, y, width, height] = box();
    return `at: [${x}, ${y}], size: [${width}, ${height}]`;
}

function mousereleased(x, y, button) { system.setClipboardText(describe()); }

function wheelmoved(x, y) { zoom = math.clamp(zoom + math.sign(y), 1, 12); }

function keypressed(key, isRepeat) {
    if (key == "Tab") { shown = (shown + 1) % PICTURES.length(); }
}

function draw() {
    canvas.clear(90, 105, 136);
    canvas.push();
    canvas.translate(left, top);
    canvas.scale(zoom);
    let picture = PICTURES[shown];
    picture.draw(0, 0);

    let [width, height] = picture.getDimensions();
    canvas.setLineWidth(1 / zoom);
    canvas.setColor(24, 20, 37, 0.15);
    for (let x in 0..(width / CELL).floor()) { canvas.line(x * CELL, 0, x * CELL, height); }
    for (let y in 0..(height / CELL).floor()) { canvas.line(0, y * CELL, width, y * CELL); }
    canvas.setColor(color.white);
    canvas.rectangle(...box());
    canvas.pop();

    canvas.setColor(24, 20, 37, 0.8);
    canvas.filledRectangle(0, 0, window.width, 30);
    canvas.setColor(color.white);
    canvas.print(describe(), 12, 5);
}
```

A file with another name than `main.gs` can be run by naming it:

```bash
lumen viewer.gs
```

![The atlas in the viewer](rts/viewer.png)

Draw a box around a tank. The line at the top says where it is, and the same text is on the clipboard now, ready to be
pasted.

Look at how the tank is drawn. There is a hull, and **a turret on a row of its own**. Both are there in 32 directions,
so a tank can turn smoothly, and can aim to its left while it drives to its right. A factory has a hole where its door
is. Whatever is drawn before the factory can be seen through it, and that is how a tank will drive out.

### Where everything is

Now the one file that knows the atlas. It has a table, and three functions that use it.

**`art.gs`** is new:

```ghost
// Where every picture is in the atlas. Another atlas needs other numbers here, and
// nothing else in the game changes.

import "ghost:math";
import { Image } from "lumen:image";

const atlas = new Image("resources/atlas.png");

// How wide and high a cell of the map is.
export const TILE = 16;

// How far it is from a picture of the first side to the same one of the second.
const OTHER_SIDE = 804;

// Buildings have three frames of being built, one of the finished building, and one of it with
// holes in its walls.
export const FINISHED = 3;
export const DAMAGED = 4;

// `at` is where the first picture is, and `middle` the place in it that stands on the ground at
// the `x` and `y` of a unit, or in the middle of the cells of a building. `frame` is how far it is
// to the next frame, `turn` how far to the next direction, and `turns` how many directions there
// are, beginning at the right and going on clockwise.
const PICTURES = {
    tank: { at: [0, 0], size: [72, 64], middle: [36, 42], frame: [0, 64], turn: [72, 0], turns: 8 },
    tankTurret: { at: [0, 686], size: [72, 48], middle: [36, 42], turn: [72, 0], turns: 8 },
    buggy: { at: [0, 256], size: [56, 52], middle: [28, 36], frame: [0, 52], turn: [56, 0], turns: 8 },
    buggyTurret: { at: [576, 686], size: [56, 40], middle: [28, 36], turn: [56, 0], turns: 8 },
    harvester: { at: [576, 0], size: [72, 64], middle: [36, 42], frame: [0, 64], turn: [72, 0], turns: 8 },
    gun: { at: [0, 734], size: [56, 40], middle: [28, 32], turn: [56, 0], turns: 8 },
    gunner: { at: [448, 734], size: [40, 40], middle: [20, 60], turn: [40, 0], turns: 8 },
    rifle: { at: [448, 256], size: [24, 24], middle: [12, 19], frame: [0, 24], turn: [24, 0], turns: 8 },
    rocket: { at: [640, 256], size: [24, 24], middle: [12, 19], frame: [0, 24], turn: [24, 0], turns: 8 },

    yard: { at: [0, 464], size: [96, 116], middle: [48, 88], frame: [96, 0] },
    power: { at: [832, 256], size: [64, 98], middle: [32, 72], frame: [64, 0] },
    barracks: { at: [480, 580], size: [64, 80], middle: [32, 52], frame: [64, 0] },
    refinery: { at: [0, 580], size: [96, 106], middle: [48, 78], frame: [96, 0] },
    factory: { at: [480, 464], size: [96, 108], middle: [48, 81], frame: [96, 0] },
    turret: { at: [940, 580], size: [38, 30], middle: [19, 17], frame: [38, 0] },
    tower: { at: [800, 580], size: [28, 54], middle: [14, 45], frame: [28, 0] },
    // Walls and sandbags have a frame for each way that others can be beside them.
    wall: { at: [768, 734], size: [16, 32], middle: [8, 22], frame: [16, 0] },
    sandbags: { at: [224, 774], size: [20, 28], middle: [10, 18], frame: [20, 0] },
    // Four frames of a gate that opens: one across, and one up and down.
    gate: { at: [0, 774], size: [56, 30], middle: [28, 18], frame: [56, 0] },
    gateDown: { at: [960, 464], size: [16, 80], middle: [8, 45], frame: [16, 0] },
    // What slides up in a door.
    factoryDoor: { at: [1028, 1608], size: [42, 33], middle: [21, 33] },
    refineryDoor: { at: [1070, 1608], size: [36, 33], middle: [18, 33] },
    barracksDoor: { at: [1106, 1608], size: [14, 20], middle: [7, 20] },

    ore: { at: [220, 1664], size: [20, 20], middle: [10, 12], frame: [20, 0] },
    scorch: { at: [140, 1664], size: [40, 24], middle: [20, 12], frame: [40, 0] },
    blast: { at: [0, 1608], size: [56, 56], middle: [28, 40], frame: [56, 0] },
    pop: { at: [0, 1664], size: [28, 28], middle: [14, 16], frame: [28, 0] },
    flame: { at: [916, 1664], size: [12, 12], middle: [6, 11], frame: [12, 0] },
    smoke: { at: [340, 1664], size: [16, 16], middle: [8, 12], frame: [16, 0] },
    dust: { at: [964, 1664], size: [12, 12], middle: [6, 8], frame: [12, 0] },
    flash: { at: [1012, 1664], size: [11, 9], middle: [5, 4], frame: [11, 0] },
    missile: { at: [404, 1664], size: [16, 16], middle: [8, 8], turn: [16, 0], turns: 16 },
    bullet: { at: [660, 1664], size: [16, 16], middle: [8, 8], turn: [16, 0], turns: 16 },
    shell: { at: [1120, 1608], size: [5, 5], middle: [2, 2] },
};

// The slabs under a building: nine tiles, for its corners, its edges and its middle.
const PAD = [448, 1608];

// The frames that a soldier goes through, and how many of them there are in a second.
const POSES = {
    idle: { frames: [0], speed: 1 },
    walk: { frames: [1, 0, 2, 0], speed: 8 },
    shoot: { frames: [3, 3, 4], speed: 8 },
    fall: { frames: [5], speed: 1 },
};

// The pictures on the buttons, in this order.
const ICONS = [
    "power", "refinery", "barracks", "factory", "turret", "sandbags", "wall", "gate", "tower",
    "rifle", "rocket", "buggy", "tank", "harvester",
];

// Everything is seen from halfway up, so what lies on the ground looks half as deep as it is wide.
const DEPTH = 0.5;

// Which of the eight directions on the ground is the nearest to one on the screen.
function headingOf(angle) {
    let onGround = math.atan2(math.sin(angle) / DEPTH, math.cos(angle));
    return ((onGround / math.tau * 8).round() + 8) % 8;
}

// How far right and down something is that is so far ahead of whoever points there. A barrel
// ends where it does in the picture, so this has the same eight directions.
export function ahead(angle, distance) {
    let onGround = headingOf(angle) / 8 * math.tau;
    return [math.cos(onGround) * distance, math.sin(onGround) * distance * DEPTH];
}

// Draws a picture so that its middle is at `x` and `y`. The angle is in radians: 0 is right,
// and a quarter of a turn further is down.
export function drawPicture(name, x, y, side = 0, angle = 0, frame = 0) {
    let { at, size, middle, frame: next, turn, turns } = PICTURES[name];
    let [left, top] = at;
    if (frame > 0) {
        left += next[0] * frame;
        top += next[1] * frame;
    }
    if (turns != null) {
        // Shots fly through the air, and have more directions than what drives on the ground.
        let row = turns == 8 ? headingOf(angle) : ((angle / math.tau * turns).round() + turns) % turns;
        left += turn[0] * row;
        top += turn[1] * row;
    }
    let picture = atlas.clip(left, top + side * OTHER_SIDE, size[0], size[1]);
    picture.draw(x.round() - middle[0], y.round() - middle[1]);
}

// How far a picture goes up from its middle.
export function heightOf(name) { return PICTURES[name].middle[1]; }

// One slab for each cell, so that whatever stands side by side lines up.
export function drawPad(left, top, columns, rows) {
    for (let row in 0..<rows) {
        for (let column in 0..<columns) {
            let x = column == 0 ? 0 : column == columns - 1 ? 2 : 1;
            let y = row == 0 ? 0 : row == rows - 1 ? 2 : 1;
            let slab = atlas.clip(PAD[0] + x * TILE, PAD[1] + y * TILE, TILE, TILE);
            slab.draw(left + column * TILE, top + row * TILE);
        }
    }
}

export function drawIcon(kind, x, y) { atlas.clip(496 + ICONS.indexOf(kind) * 38, 1608, 38, 41).draw(x, y); }

// The frame of a pose at a time. One that doesn't repeat stays at its last.
export function frameOf(pose, time, repeats = true) {
    let { frames, speed } = POSES[pose];
    let step = (time * speed).floor();
    return frames[repeats ? step % frames.length() : math.min(step, frames.length() - 1)];
}
```

Frames are always the same distance from each other, and so are directions. That is why a picture needs only its first
frame and those distances. An angle becomes one of the 32 directions by rounding, so the rest of the game can work with
exact angles and never has to think about rows in an atlas.

`clip()` cuts a part out of the atlas. It costs nothing, as Lumen keeps every part that it has cut out before.

### Check it

A parade shows the pictures in motion and for both sides. If something is cut off or in the wrong place, you see it here
and not in the middle of a battle.

**`parade.gs`** is new:

```ghost
// Shows everything in art.gs, to check the numbers.

import "ghost:math";
import "lumen:canvas";
import "lumen:timer";
import "lumen:window";
import { DAMAGED, drawPad, drawPicture, FINISHED, frameOf, TILE } from "./art";

const POSES = ["idle", "walk", "shoot", "fall"];
const VEHICLES = ["buggy", "tank", "harvester"];
// How many cells each of them covers.
const BUILDINGS = {
    yard: [6, 3], power: [4, 3], refinery: [6, 3], barracks: [4, 3], factory: [6, 3], turret: [2, 2], tower: [1, 1],
};

function load() {
    window.setTitle("Parade");
    window.setLogicalSize(640, 360);
    window.setPixelPerfect(true);
    window.setMode(1280, 720);
}

function draw() {
    canvas.clear(99, 199, 77);
    for (let side in 0..1) {
        drawBuildings(side, 96 + side * 178);
        drawUnits(side, 142 + side * 178);
    }
}

// Every step of being built, then the finished building, and then one with holes in its walls.
function drawBuildings(side, y) {
    let frame = [0, 1, 2, FINISHED, FINISHED, DAMAGED][(timer.time * 1.5).floor() % 6];
    let x = 4;
    for (let kind, [columns, rows] in BUILDINGS) {
        let half = math.max(columns * TILE / 2, 20);
        x += half;
        if (columns > 1) { drawPad(x - columns * TILE / 2, y - rows * TILE / 2, columns, rows); }
        drawPicture(kind, x, y, side, 0, frame);
        x += half + 5;
    }
}

// The hulls turn one way and the turrets the other, so that each is seen at every angle.
function drawUnits(side, y) {
    let time = timer.time;
    let pose = POSES[(time / 2).floor() % POSES.length()];
    for (let turn in 0..7) {
        let angle = turn / 8 * math.tau;
        drawPicture("rifle", 14 + turn * 22, y, side, angle, frameOf(pose, time));
        drawPicture("rocket", 14 + turn * 22, y + 24, side, angle, frameOf(pose, time));
    }
    for (let index, kind in VEHICLES) {
        let x = 210 + index * 60;
        let frame = (time * 10).floor() % 4;
        drawPicture(kind, x, y + 12, side, time, frame);
        if (kind != "harvester") { drawPicture(kind + "Turret", x, y + 12, side, -time); }
    }
    for (let joins in 0..<16) {
        drawPicture("wall", 370 + joins % 8 * 34, y + (joins / 8).floor() * 34, side, 0, joins);
    }
}
```

![The pictures of both sides](rts/parade.png)

The turrets turn against their hulls, and the walls show all 16 ways in which they can meet. Those come in chapter 9.

## 2. The ground and the camera

### A map is a text file

Open `resources/level.txt`. Each character is a **cell** of 16 by 16 pixels:

| | | | |
| --- | --- | --- | --- |
| `.` | grass | `~` | the sea |
| `:` | a path | `=` | a lake |
| `o` | ore | `#` | a hill |
| `1` `2` | where the two sides begin | `^` | trees |

This is its lower left corner:

```
~~~...^^^..........:::::................:::::...
~~~...^^...........:::::..............::::::::..
~~~~...............:::::..........::::::::::::::
~~~~................::::.........:::::::::::::::
~~~~~...........1............::::::::::......:::
~~~~~.......::::::::....:::::::::::::::.......::
~~~~~......:::::::::::::::::::::::...oo.........
~~~~~~....:::::::::::::::::::::::....ooo........
~~~~~~....:::::::::::::::::::::::....oooo.......
```

It is 144 cells wide and 108 high, and you can change it in any editor.

The class `World` holds all that is known about the cells. **A cell is one number.** 0 is the top left, 1 is right of
it, and each row goes on where the last one ended. That may look odd at first, but it pays off everywhere: a list has
one entry for each cell, a unit is in one cell, and a path is a list of numbers.

**`world.gs`** is new:

```ghost
// The map, what stands on it, and what the player has seen of it.
//
// A cell is one number: 0 is the top left, 1 is right of it, and each row goes on where the
// last one ended. All that is known about the cells is in lists with one entry for each.

import "lumen:filesystem";
import { TILE } from "./art";

// The eight ways out of a cell: right, and on clockwise.
export const WAYS = [[1, 0], [1, 1], [0, 1], [-1, 1], [-1, 0], [-1, -1], [0, -1], [1, -1]];

// Nobody gets through a hill, water, the sea or trees.
const BLOCKED = "#=~^";

const ORE_IN_A_CELL = 300;

class World {
    columns = 0;
    rows = 0;
    map = [];
    isBlocked = [];
    ore = [];
    units = [];
    buildings = [];
    seen = [];
    starts = [];

    load(path) {
        let lines = filesystem.readAsset(path).trim().split("\n").map((it) => it.trim());
        this.columns = lines[0].length();
        this.rows = lines.length();
        this.map = lines.join("").split("");
        this.isBlocked = this.map.map((it) => BLOCKED.contains(it));
        this.ore = this.map.map((it) => it == "o" ? ORE_IN_A_CELL : 0);
        this.units = this.map.map((it) => null);
        this.buildings = this.map.map((it) => null);
        this.seen = this.map.map((it) => false);
        this.starts = ["1", "2"].map((it) => this.map.indexOf(it));
    }

    get width() { return this.columns * TILE; }
    get height() { return this.rows * TILE; }

    cell(column, row) { return row * this.columns + column; }
    column(cell) { return cell % this.columns; }
    row(cell) { return (cell / this.columns).floor(); }

    has(column, row) {
        return column >= 0 and row >= 0 and column < this.columns and row < this.rows;
    }

    // The cell there, or the nearest one if that is outside.
    inside(column, row) {
        return this.cell(column.clamp(0, this.columns - 1), row.clamp(0, this.rows - 1));
    }

    // The cell at a place in the world, or `null` outside of it.
    cellAt(x, y) {
        let column = (x / TILE).floor();
        let row = (y / TILE).floor();
        return this.has(column, row) ? this.cell(column, row) : null;
    }

    middle(cell) {
        return [(this.column(cell) + 0.5) * TILE, (this.row(cell) + 0.5) * TILE];
    }

    // Whether there is no sea beside a cell.
    isAlike(cell) {
        return WAYS.every(([across, down]) => {
            return this.map[this.inside(this.column(cell) + across, this.row(cell) + down)] != "~";
        });
    }
}

export const world = new World();
```

`units`, `buildings` and `seen` are empty for now. Later they say who is on a cell, what is built there, and whether the
player has seen it.

The last line makes the only `World` there is. Each file that says `import { world } from "./world";` gets that same
one.

### Tiles that find their own corners

The map says *hill* and nothing else. It doesn't say *the left end of a cliff*, and you shouldn't have to. The game
works that out, and there is a trick to it that keeps it short.

Don't put a tile on a cell. Put it **where four cells meet**, half a cell further left and up. Each of its corners then
lies in another cell, and each of those is either hill or not. That makes 16 cases:

| Corner that is missing | Counts |
| --- | --- |
| top left | 1 |
| top right | 2 |
| bottom left | 4 |
| bottom right | 8 |

The sum is the number of the tile in its row. 0 is hill on all four sides, 3 is an edge at the top, and 15 is nothing at
all. The land in the sea, the hills, the paths and the lakes are all drawn by the same few lines, and in chapter 10 the
clouds are, too.

The ground is thousands of tiles, and it never changes. A `Target` is a picture that the game draws itself, so the
ground is drawn on one when the game begins, and after that it is a single picture.

**`ground.gs`** is new:

```ghost
// What the ground looks like. It is put together from the tiles once, into one large picture.
// After that a frame only has to draw that picture, however much there is on it.

import { Target } from "lumen:canvas";
import "lumen:canvas";
import "lumen:color";
import { Image } from "lumen:image";
import { drawPicture, TILE } from "./art";
import { world } from "./world";

const tiles = new Image("resources/ground.png");

// The tiles of one kind of ground stand in a row, one for each way that corners can be missing.
// `size` is that of a tile with all that hangs around it, such as a cliff, and `before` is how
// much of that is on its left and above it.
const LAND = { at: [0, 0], size: [48, 96], before: [16, 16] };
const HILL = { at: [0, 96], size: [48, 96], before: [16, 32] };
const PATH = { at: [0, 192], size: [16, 16], before: [0, 0] };
const WATER = { at: [0, 224], size: [16, 16], before: [0, 0] };

const TREES = [
    [0, 272, 32, 34], [32, 272, 32, 34], [128, 272, 28, 43], [96, 272, 32, 34], [184, 272, 28, 43],
];

class Ground {
    private picture = null;
    private tracks = [];

    paint() {
        this.picture = new Target(world.width, world.height);
        this.tracks = [];
        canvas.setTarget(this.picture);
        for (let y in 0..world.height / 64) {
            for (let x in 0..world.width / 64) { tiles.clip(320, 192, 64, 64).draw(x * 64, y * 64); }
        }
        this.paintAll(LAND, (cell) => world.map[cell] != "~");
        for (let cell in 0..<world.map.length()) { this.paintGrass(cell); }
        this.paintAll(PATH, (cell) => world.map[cell] == ":");
        this.paintAll(WATER, (cell) => world.map[cell] == "=");
        this.paintAll(HILL, (cell) => world.map[cell] == "#");
        canvas.setTarget();
    }

    private paintAll(kind, isThere) {
        for (let row in 0..world.rows) {
            for (let column in 0..world.columns) { this.drawCorner(kind, column, row, isThere); }
        }
    }

    // Draws the tile that lies where four cells meet: half a cell further left and up than the
    // cell itself. Which tile that is depends on which of the four are of this kind.
    private drawCorner(kind, column, row, isThere) {
        let missing = 0;
        if (!isThere(world.inside(column - 1, row - 1))) { missing += 1; }
        if (!isThere(world.inside(column, row - 1))) { missing += 2; }
        if (!isThere(world.inside(column - 1, row))) { missing += 4; }
        if (!isThere(world.inside(column, row))) { missing += 8; }
        if (missing == 15) { return; }
        let { at, size, before } = kind;
        let x = column * TILE - TILE / 2 - before[0];
        let y = row * TILE - TILE / 2 - before[1];
        tiles.clip(at[0] + missing * size[0], at[1], size[0], size[1]).draw(x, y);
    }

    // Tufts and flowers. What a cell gets is always the same, but nobody sees a pattern.
    private paintGrass(cell) {
        let column = world.column(cell);
        let row = world.row(cell);
        let pick = (column * column * 31 + row * row * 17 + column * row * 7) % 101;
        if (!".o^".contains(world.map[cell]) or !world.isAlike(cell)) { return; }
        let x = column * TILE;
        let y = row * TILE;
        tiles.clip((column + row) % 2 * TILE, 240, TILE, TILE).draw(x, y);
        if (pick < 16) { tiles.clip((2 + pick % 6) * TILE, 240, TILE, TILE).draw(x, y); }
        if (pick > 40 and pick < 52) { tiles.clip((pick - 41) * TILE, 256, TILE, TILE).draw(x, y); }
    }

    // What drives over the grass wears it down, and what explodes burns it.
    mark(x, y, width, height) { this.tracks.push([x, y, width, height]); }
    scorch(x, y) { this.tracks.push([x, y]); }

    // All of it goes into the picture at once, as changing the target takes time.
    update() {
        if (this.tracks.isEmpty()) { return; }
        canvas.setTarget(this.picture);
        for (let [x, y, width, height] in this.tracks) {
            if (width == null) {
                canvas.setColor(color.white);
                drawPicture("scorch", x, y, 0, 0, (x + y).round() % 2);
            } else {
                canvas.setColor(74, 47, 53, 0.06);
                canvas.filledRectangle(x - width / 2, y - height / 2, width, height);
            }
        }
        canvas.setColor(color.white);
        canvas.setTarget();
        this.tracks = [];
    }

    draw() { this.picture.draw(0, 0); }
}

export const ground = new Ground();

// A tree on a cell. It is drawn with the units, so that they can be behind it.
export class Tree {
    x;
    y;
    private picture;

    constructor(cell) {
        let [x, y] = world.middle(cell);
        this.x = x;
        this.y = y;
        this.picture = TREES[(cell * 7 + world.row(cell) * 3) % TREES.length()];
    }

    draw() {
        let [left, top, width, height] = this.picture;
        tiles.clip(left, top, width, height).draw(this.x - width / 2, this.y + 9 - height);
    }
}
```

The order in `paint` is from the bottom to the top: the sea, the land with its coast, grass, paths, lakes, and then the
hills over all of it. A cliff hangs down below its cell, so it has to come last.

`mark` and `scorch` are for later. Vehicles will leave tracks and explosions burns, and because those go into the same
picture, they stay for the whole game and cost nothing.

Trees are not part of the ground. A tank can be behind a tree, so they are drawn together with the tanks.

### The camera

The world is 2,304 pixels wide, and the screen shows a part of it. The camera knows which, and how large.

The player turns the wheel to look closer or to see more, but not every zoom looks good. At 0.7, some pixels of a tank
would be two pixels wide on the screen and others one, and the tank would shimmer while it drives. So `step` only takes
those where a pixel of a picture is a whole number of pixels on the screen. Which ones that are depends on the size of
the window, and `window.scale` says how large it draws everything.

**`camera.gs`** is new:

```ghost
// Which part of the world is on the screen.

import "ghost:math";
import "lumen:canvas";
import "lumen:keyboard";
import "lumen:mouse";
import "lumen:window";
import { TILE } from "./art";
import { world } from "./world";

// How much of the screen shows the world. The rest is the sidebar.
export const VIEW = { width: 512, height: 360 };

const SPEED = 420;
const EDGE = 3;

// How large the world is drawn: 1 is as large as the sidebar, and less shows more of it.
const USUAL = 0.6;
const LEAST = 0.4;
const MOST = 2;

class Camera {
    x = 0;
    y = 0;
    zoom = 1;

    // The zoom that the player asked for, and how far the wheel turned towards the next one.
    private wanted = USUAL;
    private turned = 0;

    // Whether the mouse was ever here. Before that it is at 0, 0, which is an edge.
    hasMouse = false;

    // How much of the world is on the screen.
    get width() { return VIEW.width / this.zoom; }
    get height() { return VIEW.height / this.zoom; }

    // Every pixel of a picture covers a whole number of pixels on the screen, so that all of them
    // have the same size. That is why there are steps, and why they depend on the window.
    private step(zoom) {
        let least = (LEAST * window.scale).ceil();
        let most = math.max(least, (MOST * window.scale).floor());
        return math.clamp((zoom * window.scale).round(), least, most);
    }

    // Turns the wheel. What is under the mouse stays there.
    turnWheel(turns) {
        this.turned += turns;
        let steps = math.sign(this.turned) * this.turned.abs().floor();
        if (steps == 0) { return; }
        this.turned -= steps;
        let [x, y] = this.toWorld(mouse.x, mouse.y);
        this.wanted = this.step(this.step(this.wanted) / window.scale + steps / window.scale) / window.scale;
        this.zoom = this.wanted;
        this.moveTo(x - mouse.x / this.zoom, y - mouse.y / this.zoom);
    }

    update(dt) {
        // The window may have another size by now.
        this.zoom = this.step(this.wanted) / window.scale;
        let isAtEdge = (it) => this.hasMouse and window.focused and it;
        let across = 0;
        let down = 0;
        if (keyboard.isDown("Left") or isAtEdge(mouse.x < EDGE)) { across -= 1; }
        if (keyboard.isDown("Right") or isAtEdge(mouse.x >= window.width - EDGE)) { across += 1; }
        if (keyboard.isDown("Up") or isAtEdge(mouse.y < EDGE)) { down -= 1; }
        if (keyboard.isDown("Down") or isAtEdge(mouse.y >= window.height - EDGE)) { down += 1; }
        let distance = SPEED * dt / this.zoom;
        this.moveTo(this.x + across * distance, this.y + down * distance);
    }

    // Moves the top left corner, but never past the end of the world.
    moveTo(x, y) {
        this.x = math.clamp(x, 0, world.width - this.width);
        this.y = math.clamp(y, 0, world.height - this.height);
    }

    lookAt(x, y) {
        this.zoom = this.step(this.wanted) / window.scale;
        this.moveTo(x - this.width / 2, y - this.height / 2);
    }

    // What is in the world at a place on the screen.
    toWorld(x, y) { return [x / this.zoom + this.x, y / this.zoom + this.y]; }

    // Whether something there is on the screen, or a part of it.
    shows(x, y, margin = 0) {
        let isAcross = x >= this.x - margin and x <= this.x + this.width + margin;
        return isAcross and y >= this.y - margin and y <= this.y + this.height + margin;
    }

    // Between these two, everything is drawn in the world, and only in its part of the screen.
    begin() {
        canvas.push("all");
        canvas.scale(this.zoom);
        canvas.translate(-this.x.round(), -this.y.round());
        this.onlyBelow(this.y.round());
    }

    end() { canvas.pop(); }

    // From here on, only what is below a height in the world is drawn.
    onlyBelow(y) {
        let top = math.max(y.round(), this.y.round());
        let bottom = this.y.round() + this.height;
        canvas.setScissor(this.x.round(), top, this.width, math.max(0, bottom - top));
    }

    // Calls a function for every place on the screen where four cells meet.
    eachCorner(act) {
        let left = (this.x / TILE).floor();
        let top = (this.y / TILE).floor();
        let right = ((this.x + this.width) / TILE).floor() + 1;
        let bottom = ((this.y + this.height) / TILE).floor() + 1;
        for (let row in top..bottom) {
            for (let column in left..right) { act(column, row); }
        }
    }
}

export const camera = new Camera();
```

### The game itself

**`main.gs`** is new:

```ghost
// A real-time strategy game in the manner of the classics: mine ore, build a base, and
// destroy the other one. docs/tutorials/rts.md says how it is made, step by step.
//
//   select   left button, or draw a box     all of a kind      double click
//   send     right button                   fight on the way   hold A
//   groups   Ctrl and a number, then the number alone
//   look     arrow keys, the edges of the screen, or the radar
//   zoom     the wheel
//   turn     R, while a gate is placed      again              R, once it is over
//   full screen   F11

import "lumen:canvas";
import "lumen:color";
import "lumen:mouse";
import "lumen:window";
import { drawPicture } from "./art";
import { camera, VIEW } from "./camera";
import { ground, Tree } from "./ground";
import { world } from "./world";

let trees = [];

function load() {
    window.setTitle("Dust and Ore");
    window.setLogicalSize(640, 360);
    window.setPixelPerfect(true);
    window.setMode(1280, 720);
    window.setResizable(true);
    begin();
}

function begin() {
    world.load("resources/level.txt");
    ground.paint();
    plantTrees();
    camera.lookAt(...world.middle(world.starts[0]));
}

function plantTrees() {
    trees = [];
    for (let cell, it in world.map) {
        if (it == "^") { trees.push(new Tree(cell)); }
    }
}

function update(dt) {
    camera.update(dt);
}

function draw() {
    camera.begin();
    ground.draw();
    drawOre();
    drawThings();
    camera.end();
}

function drawOre() {
    camera.eachCorner((column, row) => {
        let cell = world.inside(column, row);
        let ore = world.ore[cell];
        if (ore <= 0) { return; }
        // There are three heaps, each in two ways.
        let frame = (ore / 101).floor() * 2 + (column + row) % 2;
        drawPicture("ore", ...world.middle(cell), 0, 0, frame);
    });
}

// Whatever is further down is nearer, so it is drawn later and hides what is behind it.
function drawThings() {
    let shown = trees.filter((it) => camera.shows(it.x, it.y, 90));
    for (let thing in shown.sort((a, b) => a.y - b.y)) { thing.draw(); }
}

function mousemoved(x, y, byX, byY) { camera.hasMouse = true; }

function wheelmoved(x, y) {
    if (mouse.x < VIEW.width) { camera.turnWheel(y); }
}

function keypressed(key, isRepeat) {
    if (isRepeat) { return; }
    if (key == "F11") { window.toggleFullscreen(); }
}
```

The game draws on 640 by 360 pixels, and Lumen makes each of them two by two in the window. In full screen it takes as
many as fit. The sidebar always has that size, and the camera has its own.

`turnWheel` keeps what is under the mouse where it is. That one line, the last one in it, is why it feels like moving
towards something, and not like changing a number.

```bash
lumen --watch .
```

![The island where the first side begins](rts/2.png)

The right side stays black until the sidebar is there. Move with the arrow keys or the edges of the window, and
zoom with the wheel. With `--watch`, whatever you save from now on is in the running game right away.

**Try it:** draw a lake into `level.txt` with a few `=`, and start the game again. Its shore comes by itself.

## 3. Soldiers and tanks

### What everything costs and can do

All numbers of the game are in one file, so that you can balance it without looking for them. It is long, and there is
nothing to understand about it yet. Copy it, and come back when a number bothers you.

**`data.gs`** is new:

```ghost
// What everything costs, needs and can do. To change the balance, change this file.

// `versus` is how much of the damage gets through to each sort of armor. `barrel` is how far
// the end of the barrel is from the middle, `up` how high it is, `kick` how far a shot pushes it
// back, and `turn` how fast it can be aimed, in radians a second.
const RIFLE = {
    range: 6, damage: 6, reload: 0.6, shot: "bullet", speed: 340, barrel: 11, up: 4, kick: 0, turn: 14,
    versus: { soldier: 1, vehicle: 0.3, building: 0.25 },
};
const ROCKET = {
    range: 8, damage: 24, reload: 1.8, shot: "missile", speed: 180, barrel: 9, up: 6, kick: 0, turn: 14,
    versus: { soldier: 0.3, vehicle: 1, building: 0.8 },
};
const MACHINE_GUN = {
    range: 6.5, damage: 7, reload: 0.35, shot: "bullet", speed: 380, barrel: 17, up: 23, kick: 1, turn: 9,
    versus: { soldier: 1, vehicle: 0.4, building: 0.2 },
};
const CANNON = {
    range: 8, damage: 28, reload: 1.5, shot: "shell", speed: 300, barrel: 32, up: 20, kick: 2, turn: 4,
    versus: { soldier: 0.4, vehicle: 1, building: 1 },
};
const TWIN_CANNON = {
    range: 8, damage: 28, reload: 1.5, shot: "shell", speed: 300, barrel: 24, up: 12, kick: 2, turn: 4,
    versus: { soldier: 0.4, vehicle: 1, building: 1 },
};
const LOOKOUT_GUN = {
    range: 9, damage: 7, reload: 0.3, shot: "bullet", speed: 380, barrel: 11, up: 35, kick: 0, turn: 9,
    versus: { soldier: 1, vehicle: 0.35, building: 0.2 },
};

// `power` is what a building makes, or takes if it is below zero. `size`, `sight` and `range`
// are in cells. `turret` is the picture of what turns on top. Units come out of the `door`
// into the cell below the column that it names. `y` is where its sill is, below the middle of the
// building. `fires` are the places where it burns once it is badly damaged.
export const BUILDINGS = {
    yard: {
        name: "Construction Yard", size: [6, 3], cost: 0, health: 1200, power: 20, sight: 15,
        fires: [[4, -7], [36, 20]],
    },
    power: {
        name: "Power Plant", size: [4, 3], cost: 300, health: 400, power: 100, sight: 9,
        needs: ["yard"], fires: [[-21, -7], [11, -9]],
    },
    refinery: {
        name: "Refinery", size: [6, 3], cost: 1200, health: 700, power: -40, sight: 10,
        needs: ["yard", "power"], door: { column: 1, y: 19, width: 36, height: 33 },
        fires: [[-21, -25], [36, 9]],
    },
    barracks: {
        name: "Barracks", size: [4, 3], cost: 300, health: 500, power: -20, sight: 10,
        needs: ["yard", "power"], door: { column: 1, y: 19, width: 14, height: 20 },
        fires: [[-11, -17], [2, -4]],
    },
    factory: {
        name: "War Factory", size: [6, 3], cost: 1000, health: 800, power: -40, sight: 10,
        needs: ["yard", "refinery"], door: { column: 2, y: 19, width: 42, height: 33 },
        fires: [[-7, -33], [35, -11]],
    },
    turret: {
        name: "Gun Turret", size: [2, 2], cost: 400, health: 400, power: -20, sight: 12,
        needs: ["yard", "barracks"], weapon: TWIN_CANNON, turret: "gun",
    },
    sandbags: {
        name: "Sandbags", size: [1, 1], cost: 20, health: 120, power: 0, sight: 2,
        needs: ["yard", "barracks"], isFence: true,
    },
    wall: {
        name: "Stone Wall", size: [1, 1], cost: 60, health: 400, power: 0, sight: 2,
        needs: ["yard", "barracks"], isFence: true,
    },
    gate: {
        name: "Gate", size: [3, 1], cost: 150, health: 400, power: 0, sight: 3,
        needs: ["yard", "barracks"], isFence: true, isGate: true, turned: "gateDown",
    },
    // The same one for a wall that goes up and down.
    gateDown: {
        name: "Gate", size: [1, 3], cost: 150, health: 400, power: 0, sight: 3,
        needs: ["yard", "barracks"], isFence: true, isGate: true, turned: "gate",
    },
    tower: {
        name: "Guard Tower", size: [1, 1], cost: 250, health: 250, power: 0, sight: 14,
        needs: ["yard", "barracks"], weapon: LOOKOUT_GUN, turret: "gunner",
    },
};

// `speed` is in pixels a second and `turn` in radians a second. `needs` is the building that a
// unit comes out of. `tracks` is how far those of a vehicle are from its middle, and `mount` where
// its turret is, ahead of the middle.
export const UNITS = {
    rifle: {
        name: "Rifleman", needs: ["barracks"], cost: 100, health: 50, speed: 28, turn: 14,
        sight: 9, armor: "soldier", weapon: RIFLE,
    },
    rocket: {
        name: "Rocket Soldier", needs: ["barracks"], cost: 250, health: 45, speed: 24, turn: 14,
        sight: 10, armor: "soldier", weapon: ROCKET,
    },
    buggy: {
        name: "Buggy", needs: ["factory"], cost: 400, health: 120, speed: 72, turn: 8,
        sight: 13, armor: "vehicle", tracks: 12, weapon: MACHINE_GUN, turret: "buggyTurret", mount: -5,
    },
    tank: {
        name: "Tank", needs: ["factory"], cost: 700, health: 300, speed: 42, turn: 5,
        sight: 10, armor: "vehicle", tracks: 14, weapon: CANNON, turret: "tankTurret", mount: 0,
    },
    harvester: {
        name: "Harvester", needs: ["factory"], cost: 900, health: 400, speed: 42, turn: 5,
        sight: 8, armor: "vehicle", tracks: 14,
    },
};

export function dataOf(kind) { return BUILDINGS[kind] ?? UNITS[kind]; }

// How many credits of work are done in a second.
export const BUILD_SPEED = 80;
```

### A thing, and a unit

Units and buildings have a lot in common: a side, a place, health, and maybe a weapon. That is a `Thing`. It has **two
angles**: `angle` is where it points, and `aim` where its weapon does.

**`thing.gs`** is new:

```ghost
// What units and buildings have in common: they belong to a side, can be hurt, and may
// have a weapon.

import "ghost:math";
import "lumen:canvas";
import "lumen:color";
import { ahead, drawPicture } from "./art";

// Turns an angle towards another one, the short way around, by no more than `most`.
export function turned(angle, wanted, most) {
    let by = wanted - angle;
    by -= (by / math.tau).round() * math.tau;
    return angle + by.clamp(-most, most);
}

export class Thing {
    x = 0;
    y = 0;
    health = 0;
    isDead = false;

    // Which way it points, and which way its weapon does.
    angle = math.pi / 2;
    aim = math.pi / 2;

    // How far the barrel is pushed back by a shot. It comes forward again.
    private recoil = 0;

    constructor(readonly side, readonly kind, readonly data) {
        this.health = data.health;
    }

    get share() { return this.health / this.data.health; }

    // Whoever has no turret turns all of itself.
    aimAt(angle, dt) {
        this.aim = turned(this.aim, angle, this.data.weapon.turn * dt);
        if (this.data.turret == null) { this.angle = this.aim; }
    }

    // Where its turret is, which on a buggy is behind the middle.
    get mount() {
        let [x, y] = ahead(this.angle, this.data.mount ?? 0);
        return [this.x.round() + x.round(), this.y.round() + y.round()];
    }

    drawTurret() {
        let [x, y] = this.mount;
        let [backX, backY] = ahead(this.aim, -this.recoil);
        drawPicture(this.data.turret, x + backX, y + backY, this.side.index, this.aim);
    }

    drawHealth(width, top) {
        let left = (this.x - width / 2).round();
        canvas.setColor(24, 20, 37);
        canvas.filledRectangle(left - 1, top.round() - 1, width + 2, 4);
        canvas.setColor(this.share > 0.5 ? color.green : this.share > 0.25 ? color.yellow : color.red);
        canvas.filledRectangle(left, top.round(), math.max(1, (width * this.share).round()), 2);
        canvas.setColor(color.white);
    }
}
```

`turned` is the most important function for how the game feels. Nothing in it ever snaps to an angle: it turns a bit in
each frame, and the short way around. The line with `math.tau` takes care of the second part, as 350 degrees to the
right are 10 to the left.

`aimAt` turns the weapon. A soldier has no turret, so all of it turns.

**`unit.gs`** is new:

```ghost
// Soldiers and vehicles: how they get around, and what they do on their own.

import "ghost:math";
import "ghost:random";
import "lumen:canvas";
import "lumen:color";
import { ahead, drawPicture, frameOf, TILE } from "./art";
import { UNITS } from "./data";
import { Thing } from "./thing";
import { world } from "./world";

export class Unit extends Thing {
    isBuilding = false;
    isFence = false;

    // The cell that it is on, or on its way into. Nobody else can have that one.
    cell;

    private time = random.random(0, 5);
    private pose = "idle";
    // How far it has gone, which moves the tracks and leaves some behind.
    driven = 0;

    constructor(side, kind, cell) {
        super(side, kind, UNITS[kind]);
        this.cell = cell;
        let [x, y] = world.middle(cell);
        this.x = x;
        this.y = y;
        world.units[cell] = this;
        side.sees(cell, this.data.sight);
    }

    get isSoldier() { return this.data.armor == "soldier"; }

    nearestCell(cell) { return this.cell; }

    update(dt) { this.time += dt; }

    draw() { this.drawSelf(); }

    drawSelf() {
        let frame = this.isSoldier ? frameOf(this.pose, this.time) : (this.driven / 2).floor() % 4;
        drawPicture(this.kind, this.x, this.y, this.side.index, this.angle, frame);
        if (this.data.turret != null) { this.drawTurret(); }
    }

    // Four corners around it, and its health above.
    drawSelection() {
        let width = this.isSoldier ? 18 : 48;
        let height = this.isSoldier ? 21 : 44;
        let left = this.x.round() - width / 2;
        let top = this.y.round() + (this.isSoldier ? 4 : 16) - height;
        canvas.setColor(color.white);
        for (let [x, y] in [[0, 0], [1, 0], [0, 1], [1, 1]]) {
            let edge = [left + x * (width - 1), top + y * (height - 1)];
            canvas.filledRectangle(edge[0] - x * 3, edge[1], 4, 1);
            canvas.filledRectangle(edge[0], edge[1] - y * 3, 1, 4);
        }
        this.drawHealth(this.isSoldier ? 14 : 34, top - 5);
    }
}
```

A tank is two pictures: the hull at `angle`, and then the turret at `aim`. The random `time` at the beginning keeps the
soldiers from breathing all at once.

### Two sides

**`side.gs`** is new:

```ghost
// One of the two sides: its money, its power, what it has and what it is making. The player
// and the computer have one each, and the rules are the same for both.

import { Unit } from "./unit";

export class Side {
    units = [];
    enemy = null;

    constructor(readonly index, readonly isPlayer) {}

    // Chapter 10 lets the player see something here.
    sees(cell, sight) {}

    addUnit(kind, cell) {
        let unit = new Unit(this, kind, cell);
        this.units.push(unit);
        return unit;
    }

    update(dt) {
        for (let unit in this.units) { unit.update(dt); }
    }
}
```

### Selecting

Everything that the mouse does in the world is in one class. A click selects one unit, a box all that are in it, and a
double click all of the same kind.

**`pointer.gs`** is new:

```ghost
// What the mouse does in the world: selecting, giving orders, and placing buildings.

import "ghost:math";
import "lumen:canvas";
import "lumen:color";
import "lumen:keyboard";
import "lumen:mouse";
import { TILE } from "./art";
import { camera, VIEW } from "./camera";

export class Pointer {
    selected = [];
    private groups = {};

    // Where in the world the button went down, while a box is drawn.
    private start = null;

    constructor(private side) {}

    pressed(x, y, button, clicks) {
        if (button != "left") { return; }
        if (clicks == 2) { this.selectAlike(x, y); } else { this.start = [x, y]; }
    }

    released(button) {
        if (button != "left" or this.start == null) { return; }
        let [left, top, width, height] = this.box();
        this.start = null;
        if (width < 4 and height < 4) {
            let unit = this.unitAt(left, top, this.side);
            this.selected = unit == null ? [] : [unit];
            return;
        }
        let inside = this.side.units.filter((it) => {
            return it.x >= left and it.x <= left + width and it.y >= top and it.y <= top + height;
        });
        // A box around an army leaves the harvesters to their work.
        let armed = inside.filter((it) => it.data.weapon != null);
        this.selected = armed.isEmpty() ? inside : armed;
    }

    // The box that is drawn with the mouse, as `[x, y, width, height]`.
    private box() {
        let [x, y] = camera.toWorld(math.min(mouse.x, VIEW.width), mouse.y);
        let [startX, startY] = this.start;
        return [math.min(x, startX), math.min(y, startY), (x - startX).abs(), (y - startY).abs()];
    }

    // All of the same kind that are on the screen.
    private selectAlike(x, y) {
        let unit = this.unitAt(x, y, this.side);
        if (unit == null) { return; }
        this.selected = this.side.units.filter((it) => it.kind == unit.kind and camera.shows(it.x, it.y));
    }

    // Ctrl and a number remember what is selected, and the number alone selects it again.
    group(key) {
        if (keyboard.isDown("Left Ctrl", "Right Ctrl", "Left GUI", "Right GUI")) {
            this.groups[key] = this.selected;
        } else if (this.groups.has(key)) {
            this.selected = this.groups[key].filter((it) => !it.isDead);
        }
    }

    private unitAt(x, y, side) {
        // What is seen of a unit is above the place where it stands.
        let distance = (it) => math.distance(it.x, it.y - (it.isSoldier ? 7 : 10), x, y);
        let near = side.units.filter((it) => distance(it) < (it.isSoldier ? 10 : 20));
        return near.sort((a, b) => distance(a) - distance(b)).first();
    }

    // Until there is somebody to shoot at, everybody aims at the mouse.
    update(dt) {
        let [x, y] = camera.toWorld(mouse.x, mouse.y);
        for (let unit in this.side.units) { unit.aimAt(math.angle(unit.x, unit.y, x, y), dt); }
    }

    // This is drawn in the world.
    draw() {
        for (let unit in this.selected) { unit.drawSelection(); }
        if (this.start != null) {
            canvas.setColor(color.white);
            canvas.rectangle(...this.box());
        }
    }
}
```

### Put them on the map

**`main.gs`**, with the imports:

```ghost
import { Pointer } from "./pointer";
import { Side } from "./side";
```

**`main.gs`**, below the imports:

```ghost
let sides = [];
let pointer;
```

**`main.gs`**, in place of `begin`:

```ghost
function begin() {
    world.load("resources/level.txt");
    ground.paint();
    plantTrees();
    sides = [new Side(0, true), new Side(1, false)];
    sides[0].enemy = sides[1];
    sides[1].enemy = sides[0];
    let start = world.starts[0];
    for (let step in 0..<5) { sides[0].addUnit("rifle", start + step * 2); }
    for (let step in 0..<3) { sides[0].addUnit("tank", start + world.columns * 3 + step * 4); }
    sides[0].addUnit("buggy", start + world.columns * 6 + 2);
    pointer = new Pointer(sides[0]);
    camera.lookAt(...world.middle(start));
}
```

**`main.gs`**, in place of `update`:

```ghost
function update(dt) {
    camera.update(dt);
    for (let side in sides) { side.update(dt); }
    pointer.update(dt);
}
```

**`main.gs`**, in place of `draw`:

```ghost
function draw() {
    camera.begin();
    ground.draw();
    drawOre();
    drawThings();
    pointer.draw();
    camera.end();
}
```

**`main.gs`**, in place of `drawThings`:

```ghost
// Whatever is further down is nearer, so it is drawn later and hides what is behind it.
function drawThings() {
    let things = trees;
    for (let side in sides) { things = things.concat(side.units); }
    let shown = things.filter((it) => camera.shows(it.x, it.y, 90));
    for (let thing in shown.sort((a, b) => a.y - b.y)) { thing.draw(); }
}
```

**`main.gs`**, in place of `keypressed`:

```ghost
function mousepressed(x, y, button, clicks) {
    if (x < VIEW.width) { pointer.pressed(...camera.toWorld(x, y), button, clicks); }
}

function mousereleased(x, y, button) { pointer.released(button); }

function keypressed(key, isRepeat) {
    if (isRepeat) { return; }
    if (key == "F11") { window.toggleFullscreen(); }
    if ("123456789".contains(key)) { pointer.group(key); }
}
```

![Tanks that aim at the mouse](rts/3.png)

Move the mouse around the tanks. The turrets follow it, each at its own pace, while the hulls stay where they are.

**Try it:** change `turn` of the `CANNON` from 4 to 1, and to 10. That one number decides how heavy a tank is.

## 4. Finding the way

A click with the right button should send somebody somewhere. For that a unit needs three things: a place to go to, a
way there, and somebody who steers.

### What the map knows about getting around

**`world.gs`**, with the imports:

```ghost
import "ghost:math";
```

**`world.gs`**, at the top of `World`:

```ghost
    // How many of the cells around each are blocked. Vehicles keep away from those.
    narrow = [];
```

**`world.gs`**, in place of `load` in `World`:

```ghost
    load(path) {
        let lines = filesystem.readAsset(path).trim().split("\n").map((it) => it.trim());
        this.columns = lines[0].length();
        this.rows = lines.length();
        this.map = lines.join("").split("");
        this.isBlocked = this.map.map((it) => BLOCKED.contains(it));
        this.ore = this.map.map((it) => it == "o" ? ORE_IN_A_CELL : 0);
        this.units = this.map.map((it) => null);
        this.buildings = this.map.map((it) => null);
        this.narrow = this.map.map((it) => 0);
        for (let cell, it in this.isBlocked) {
            if (it) { this.addNarrow(cell, 1); }
        }
        this.seen = this.map.map((it) => false);
        this.starts = ["1", "2"].map((it) => this.map.indexOf(it));
    }
```

**`world.gs`**, at the end of `World`:

```ghost
    private addNarrow(cell, by) {
        for (let [across, down] in WAYS) {
            let beside = this.inside(this.column(cell) + across, this.row(cell) + down);
            this.narrow[beside] += by;
        }
    }

    // Puts a building on its cells, or takes it away from there. A gate is no obstacle.
    fill(cells, building) {
        for (let cell in cells) {
            let gone = this.buildings[cell];
            if (gone != null and !gone.isGate) { this.addNarrow(cell, -1); }
            if (building != null and !building.isGate) { this.addNarrow(cell, 1); }
            this.buildings[cell] = building;
        }
    }

    // How many steps it is from one cell to another, if nothing is in the way.
    steps(a, b) {
        let across = (this.column(a) - this.column(b)).abs();
        let down = (this.row(a) - this.row(b)).abs();
        return math.max(across, down);
    }

    // Whether a unit could go there. Some buildings let some units through.
    isOpen(cell, unit = null) {
        if (this.isBlocked[cell]) { return false; }
        let building = this.buildings[cell];
        return building == null or (unit != null and building.lets(unit));
    }

    isFree(cell, unit = null) { return this.units[cell] == null and this.isOpen(cell, unit); }

    // Whether two units would touch if they were in these cells. A vehicle is three cells wide
    // and two deep.
    touches(unit, cell, other, there) {
        let across = (this.column(cell) - this.column(there)).abs();
        let down = (this.row(cell) - this.row(there)).abs();
        if (unit.isSoldier and other.isSoldier) { return cell == there; }
        if (unit.isSoldier or other.isSoldier) { return across < 2 and down < 1; }
        return across < 3 and down < 2;
    }

    // Who is in the way of a unit that wants to go to a cell, or `null`. Whoever touches it
    // already is not in the way as long as they don't get any closer.
    blocker(unit, cell) {
        for (let down in -1..1) {
            for (let across in -2..2) {
                let there = this.inside(this.column(cell) + across, this.row(cell) + down);
                let other = this.units[there];
                if (other == null or there == unit.cell or !this.touches(unit, cell, other, there)) { continue; }
                if (there == cell or this.steps(there, cell) < this.steps(there, unit.cell)) { return other; }
            }
        }
        return null;
    }

    // The nearest cells to one that are free, going around whatever is in the way.
    freeCells(start, count) {
        let found = [];
        let queue = [start];
        let known = {};
        known[start] = true;
        let next = 0;
        while (next < queue.length() and found.length() < count) {
            let cell = queue[next];
            next++;
            if (this.isFree(cell)) { found.push(cell); }
            for (let [across, down] in WAYS) {
                let column = this.column(cell) + across;
                let row = this.row(cell) + down;
                let beside = this.cell(column, row);
                if (this.has(column, row) and !known.has(beside) and !this.isBlocked[beside]) {
                    known[beside] = true;
                    queue.push(beside);
                }
            }
        }
        return found;
    }

    // A place for each unit, as near to a cell as there is room, so that none of them touch.
    placesFor(units, near) {
        let cells = this.freeCells(near, units.length() * 9 + 9);
        let taken = [];
        return units.map((unit) => {
            let place = cells.find((it) => !taken.some(([other, there]) => this.touches(unit, it, other, there)));
            taken.push([unit, place ?? near]);
            return place ?? near;
        });
    }
```

There is **one unit on each cell**, and it takes the next cell before it drives there. So units never have to be pushed
apart, and there is no need to work out who bumps into whom.

A tank is three cells long, though. So a vehicle also needs the cells around its own to be free of others: `blocker`
answers who is too near to a place, and `placesFor` hands out places that are far enough apart. `narrow` counts how many
cells around each one are blocked, and vehicles take a wide way before a narrow one, so that they don't drive with a
track inside of a wall.

### The path

The way from one cell to another is found with **A\***. It keeps a list of cells to look at and always takes the most
promising one: the one where the way so far, plus the way that is left if nothing is in between, is the shortest.

**`path.gs`** is new:

```ghost
// The way from one cell to another: A*, which looks at the most promising cell first.

import "ghost:math";
import { WAYS, world } from "./world";

const DIAGONAL = 1.4;
const NARROW = 0.6;

// After looking at this many cells it gives up, and goes as near as it can.
const ENOUGH = 3000;

// The cells that are still to be looked at. The one with the lowest score is always first:
// the two below entry `n` are at `2n + 1` and `2n + 2`, and neither is lower than it.
class Heap {
    private cells = [];
    private scores = [];

    isEmpty() { return this.cells.isEmpty(); }

    push(cell, score) {
        let { cells, scores } = this;
        let at = cells.length();
        cells.push(cell);
        scores.push(score);
        while (at > 0) {
            let above = ((at - 1) / 2).floor();
            if (scores[above] <= score) { break; }
            cells[at] = cells[above];
            scores[at] = scores[above];
            at = above;
        }
        cells[at] = cell;
        scores[at] = score;
    }

    pop() {
        let { cells, scores } = this;
        let first = cells[0];
        let cell = cells.pop();
        let score = scores.pop();
        let count = cells.length();
        if (count == 0) { return first; }
        let at = 0;
        while (at * 2 + 1 < count) {
            let below = at * 2 + 1;
            if (below + 1 < count and scores[below + 1] < scores[below]) { below++; }
            if (scores[below] >= score) { break; }
            cells[at] = cells[below];
            scores[at] = scores[below];
            at = below;
        }
        cells[at] = cell;
        scores[at] = score;
        return first;
    }
}

// How long the way would be with nothing on it. It is never more than the real one.
function guess(cell, goal) {
    let across = (world.column(cell) - world.column(goal)).abs();
    let down = (world.row(cell) - world.row(goal)).abs();
    return math.max(across, down) + (DIAGONAL - 1) * math.min(across, down);
}

// The cells to go through, with the next one last, so that `pop()` takes it. If there is no
// way, it leads as near as possible. With `avoidsUnits` it goes around everybody.
export function findPath(unit, goal, avoidsUnits = false) {
    let start = unit.cell;
    let costs = {};
    let before = {};
    let isDone = {};
    let isVehicle = !unit.isSoldier;
    let looked = 0;
    let open = new Heap();
    let nearest = start;
    let least = guess(start, goal);
    costs[start] = 0;
    open.push(start, least);

    while (!open.isEmpty() and looked < ENOUGH) {
        let cell = open.pop();
        if (cell == goal) {
            nearest = goal;
            break;
        }
        if (isDone.has(cell)) { continue; }
        isDone[cell] = true;
        looked++;

        let left = guess(cell, goal);
        if (left < least) {
            nearest = cell;
            least = left;
        }

        for (let [across, down] in WAYS) {
            let column = world.column(cell) + across;
            let row = world.row(cell) + down;
            if (!world.has(column, row)) { continue; }
            let beside = world.cell(column, row);
            if (beside != goal) {
                if (!world.isOpen(beside, unit)) { continue; }
                if (avoidsUnits and world.blocker(unit, beside) != null) { continue; }
            }
            let isDiagonal = across != 0 and down != 0;
            // Nobody squeezes through between two corners.
            let hasRoom = world.isOpen(cell + across, unit) and world.isOpen(beside - across, unit);
            if (isDiagonal and !hasRoom) { continue; }
            let cost = costs[cell] + (isDiagonal ? DIAGONAL : 1);
            // A vehicle needs more room than its cell, so it goes along walls only if it has to.
            if (isVehicle) { cost += math.min(world.narrow[beside], 3) * NARROW; }
            if (cost < (costs[beside] ?? math.infinity)) {
                costs[beside] = cost;
                before[beside] = cell;
                open.push(beside, cost + guess(beside, goal));
            }
        }
    }

    let path = [];
    let cell = nearest;
    while (cell != start) {
        path.push(cell);
        cell = before[cell];
    }
    // The goal may be a rock or a building. Then the way ends beside it.
    if (!path.isEmpty() and !world.isOpen(path[0], unit)) { path.removeAt(0); }
    return path;
}
```

`ENOUGH` matters more than it looks. If you send thirty tanks to a place that nobody can reach, each of them would look
at the whole island before it gives up. This way they go as near as they can.

### Effects and news

Two small helpers come first. `effects` has all that is only there for a moment. Each effect is a function that gets how
much of its time is over.

**`effects.gs`** is new:

```ghost
// Shots, explosions, and all else that is only there for a moment.

import "lumen:canvas";
import "lumen:color";
import { drawPicture } from "./art";
import { camera } from "./camera";

class Effects {
    // What lies on the ground, and what is above everything.
    private low = [];
    private high = [];

    clear() {
        this.low = [];
        this.high = [];
    }

    // Shows something for some seconds: `draw` gets how much of the time is over, from 0 to 1.
    // An age below zero is one that is still to come.
    show(seconds, draw, delay = 0) { this.high.push({ seconds, draw, age: -delay / seconds }); }

    // A small cloud that rises and is gone.
    puff(kind, x, y) {
        if (!camera.shows(x, y, 10)) { return; }
        this.show(0.45, (share) => drawPicture(kind, x, y - share * 5, 0, 0, (share * 3.99).floor()));
    }

    // A ring that closes in on where somebody was sent.
    mark(x, y, tint) {
        this.show(0.4, (share) => {
            let size = 12 - 8 * share;
            canvas.setColor(tint);
            canvas.ellipse(x, y, size, size * 0.7);
            canvas.setColor(color.white);
        });
    }

    update(dt) {
        let goOn = (shows) => {
            for (let show in shows) { show.age += dt / show.seconds; }
            return shows.filter((it) => it.age < 1);
        };
        this.low = goOn(this.low);
        this.high = goOn(this.high);
    }

    drawLow() {
        for (let show in this.low) { show.draw(show.age); }
    }

    drawHigh() {
        for (let show in this.high) {
            if (show.age >= 0) { show.draw(show.age); }
        }
    }
}

export const effects = new Effects();
```

**`news.gs`** is new:

```ghost
// What the player is told, one line at a time, and what they hear.

import "lumen:canvas";
import "lumen:color";
import { Source } from "lumen:audio";

const SOUNDS = {
    click: new Source("resources/click.wav"),
    shot: new Source("resources/shot.wav"),
    blast: new Source("resources/blast.wav"),
    ready: new Source("resources/ready.wav"),
    alarm: new Source("resources/alarm.wav"),
};

let news = { text: "", left: 0 };

export function play(name) { SOUNDS[name].play(); }

export function tell(text, sound = null) {
    news = { text, left: 3 };
    if (sound != null) { play(sound); }
}

export function updateNews(dt) { news.left -= dt; }

export function drawNews() {
    if (news.left <= 0) { return; }
    let width = canvas.getFont().getWidth(news.text) + 14;
    canvas.setColor(24, 20, 37, 0.75);
    canvas.filledRectangle(6, 6, width, 20);
    canvas.setColor(color.white);
    canvas.print(news.text, 13, 6);
}
```

### Steering

Now the part that makes a tank a tank. **It only ever moves where it points.** To go somewhere else, it has to turn
first, and while it turns it is slow. The code for that is short: how far it gets depends on the cosine of the angle
between where it points and where it wants to go. Straight ahead that is 1, to the side it is 0, and a tank with its
goal behind it turns on the spot.

**`unit.gs`**, with the imports:

```ghost
import { effects } from "./effects";
import { ground } from "./ground";
import { findPath } from "./path";
import { Thing, turned } from "./thing";
```

**`unit.gs`**, below the imports:

```ghost
// How many paths may still be looked for in this frame. Of thirty tanks that are sent off
// together, the last leaves ten frames after the first, and nobody notices.
export const paths = { left: 0 };
```

**`unit.gs`**, at the top of `Unit`:

```ghost
    // Where it is going, or `null`, and the cells on the way there with the next one last.
    goal = null;
    private path = null;

    // Whether it stops to fight whoever it meets on its way.
    isHunting = false;

    // Places to go through before it goes to the middle of its cell, such as a door.
    lane = [];
    // The building that it is still inside of, and whether it drives backwards.
    home = null;
    isBacking = false;

    private wait = 0;
    private tries = 0;
```

**`unit.gs`**, in place of `update` in `Unit`:

```ghost
    update(dt) {
        this.time += dt;
        this.wait -= dt;
        // Nobody goes through a door that isn't open.
        if (this.home != null and !this.home.opens()) { return; }
        let isMoving = this.move(dt);
        this.pose = isMoving ? "walk" : "idle";
        if (isMoving or this.wait > 0) { return; }
        if (this.goal != null) { this.advance(); } else { this.idle(dt); }
    }

    // Goes on to the next place in its lane or to the middle of its cell, and answers whether
    // it is not there yet.
    move(dt) {
        let [x, y] = this.lane.first() ?? world.middle(this.cell);
        let distance = math.distance(this.x, this.y, x, y);
        // Whoever goes on from here cuts the corner.
        let isPassing = this.lane.isEmpty() and this.path != null and !this.path.isEmpty();
        if (distance <= (isPassing ? TILE * 0.4 : 0.5)) {
            if (this.lane.isEmpty()) { return false; }
            this.lane.shift();
            return true;
        }
        this.driveTo(x, y, distance, dt);
        return true;
    }

    private driveTo(x, y, distance, dt) {
        let wanted = math.angle(this.x, this.y, x, y);
        let front = this.isBacking ? wanted + math.pi : wanted;
        let before = this.angle;
        // The last bit is too short to turn for.
        if (distance > 3) { this.angle = turned(this.angle, front, this.data.turn * dt); }
        // A turret stays on the vehicle, and turns along with it.
        this.aim += this.angle - before;

        // It only gets ahead as far as it points there, so it slows down in a curve, and turns on
        // the spot for what is behind it.
        let ahead = distance > 3 ? math.max(0, math.cos(front - this.angle)) : 1;
        let step = math.min(distance, this.data.speed * ahead * ahead * dt);
        let heading = distance > 3 ? this.angle + (this.isBacking ? math.pi : 0) : wanted;
        this.x += math.cos(heading) * step;
        this.y += math.sin(heading) * step;
        this.leaveTracks(step + (this.angle - before).abs() * 6);
    }

    private leaveTracks(step) {
        let before = (this.driven / 5).floor();
        this.driven += step;
        if (this.isSoldier or (this.driven / 5).floor() == before) { return; }
        // The tracks are to its left and its right, which is ahead for somebody a quarter turned.
        let [x, y] = ahead(this.angle, 1);
        for (let by in [-this.data.tracks, this.data.tracks]) {
            ground.mark(this.x - y * 2 * by, this.y + x / 2 * by, 5, 4);
        }
        if (random.integer(1, 3) == 1) { effects.puff("dust", this.x - x * 24, this.y - y * 24); }
    }
```

`move` is what makes the curves. Whoever goes on after this cell doesn't drive to its middle, but takes the next cell as
soon as the middle is near. So a path of straight pieces and sharp corners is driven as one smooth line.

`lane`, `home` and `isBacking` are for doors, which come in the next chapter.

### Going there

**`unit.gs`**, at the end of `Unit`:

```ghost
    moveTo(goal, isHunting = false) {
        this.goal = goal;
        this.isHunting = isHunting;
        this.path = null;
        this.tries = 0;
        this.wait = 0;
    }

    // What it does with nothing else to do. Harvesters have something.
    idle(dt) {}

    // Takes the next cell on the way, if nobody is on it.
    private advance() {
        if (this.path == null) {
            if (paths.left <= 0) { return; }
            paths.left--;
            this.path = findPath(this, this.goal, this.tries > 0);
        }
        if (this.path.isEmpty()) {
            this.arrive();
            return;
        }

        let next = this.path.last();
        let other = world.blocker(this, next);
        if (!world.isOpen(next, this)) {
            // Somebody built something there, so it needs another path.
            this.path = null;
        } else if (other != null) {
            this.waitFor(other);
        } else if (this.isShutOut()) {
            this.wait = 0.1;
        } else {
            this.path.pop();
            this.tries = 0;
            this.enter(next);
        }
    }

    // Whether one of the next three cells is in a gate that is still shut. That far ahead, because
    // the front of a vehicle gets there long before its middle.
    private isShutOut() {
        let near = this.path.slice(math.max(0, this.path.length() - 3));
        return near.some((it) => world.buildings[it]?.isShut ?? false);
    }

    private enter(next) {
        world.units[this.cell] = null;
        world.units[next] = this;
        this.cell = next;
        this.side.sees(next, this.data.sight);
    }

    private arrive() {
        this.goal = null;
        this.path = null;
        this.wait = 0.5;
    }

    // Somebody is in the way. First they are asked to move, then a way around them is looked
    // for, and after some tries this is near enough.
    private waitFor(other) {
        if (other.side == this.side) { other.makeWay(this, this.path.last()); }
        this.tries++;
        if (this.tries > 6 or (this.tries > 1 and this.path.length() == 1)) {
            this.arrive();
            return;
        }
        this.path = null;
        this.wait = 0.25;
    }

    // Goes to the nearest place where it doesn't touch a unit that wants to go to a cell.
    makeWay(unit, cell) {
        if (this.goal != null) { return; }
        let place = world.freeCells(this.cell, 40).find((it) => {
            return !world.touches(this, it, unit, cell) and !world.touches(this, it, unit, unit.cell);
        });
        if (place != null) { this.moveTo(place); }
    }
```

`waitFor` is all the politeness that an army needs. Somebody who just stands in the way is asked to step aside. If they
are on their way themselves, waiting for a moment is often enough. After that a way around them is looked for, and
whoever has tried six times calls it near enough.

### Giving the order

**`pointer.gs`**, with the imports:

```ghost
import { effects } from "./effects";
import { play } from "./news";
import { world } from "./world";
```

**`pointer.gs`**, in place of `pressed` in `Pointer`:

```ghost
    pressed(x, y, button, clicks) {
        if (button == "right") {
            this.command(x, y);
        } else if (clicks == 2) {
            this.selectAlike(x, y);
        } else {
            this.start = [x, y];
        }
    }

    // Sends whoever is selected to a place.
    command(x, y) {
        let cell = world.cellAt(x, y);
        if (this.selected.isEmpty() or cell == null) { return; }
        play("click");
        this.send(cell, false);
        effects.mark(x, y, color.green);
    }

    // Everybody gets a place of their own. Whoever is nearest gets the first one, and vehicles
    // choose before soldiers, who can stand in between.
    private send(cell, isHunting) {
        let steps = (it) => world.steps(it.cell, cell) + (it.isSoldier ? 1000 : 0);
        let units = this.selected.sort((a, b) => steps(a) - steps(b));
        for (let index, place in world.placesFor(units, cell)) { units[index].moveTo(place, isHunting); }
    }
```

From now on a turret looks ahead, so the mouse has to let go of it:

**`pointer.gs`**, in place of `update` in `Pointer`:

```ghost
    update() { this.selected = this.selected.filter((it) => !it.isDead); }
```

**`main.gs`**, with the imports:

```ghost
import { effects } from "./effects";
import { drawNews, tell, updateNews } from "./news";
import { paths } from "./unit";
```

**`main.gs`**, in place of `update`:

```ghost
function update(dt) {
    updateNews(dt);
    camera.update(dt);
    paths.left = 2;
    for (let side in sides) { side.update(dt); }
    effects.update(dt);
    ground.update();
    pointer.update();
}
```

**`main.gs`**, in place of `draw`:

```ghost
function draw() {
    camera.begin();
    ground.draw();
    drawOre();
    effects.drawLow();
    drawThings();
    effects.drawHigh();
    pointer.draw();
    camera.end();
    drawNews();
}
```

![Tanks on their way, with their tracks behind them](rts/4.png)

Draw a box around everybody and send them across the island. Send a tank to a place right behind it, and watch it turn.

**Try it:** set `turn` of the tank to 1, or take the cosine out of `driveTo`, and you see what each of them is for.

## 5. Buildings with doors

A building fills several cells, and it is in `world.buildings` at each of them. `world.isOpen` looks there already, so
units go around buildings from the moment there are any.

The interesting part is the door. In many games a new tank just appears beside the factory. Here the shutter goes up,
and the tank drives out. It takes four pictures, one over the other:

1. the dark inside of the building
2. the unit that is in there, which is the building's `guest`
3. the shutter, as far down as it still is
4. the building, which has a hole where its door is

As soon as the unit is through the door, it has to be *in front of* the building. So its lower part, all that is below
the doorstep, is drawn once more at the end.

**`building.gs`** is new:

```ghost
// Buildings: they fill cells, some have a door that units come out of, and some shoot.

import "ghost:math";
import "lumen:canvas";
import "lumen:color";
import { drawPad, drawPicture, FINISHED, heightOf, TILE } from "./art";
import { camera } from "./camera";
import { BUILDINGS } from "./data";
import { Thing } from "./thing";
import { world } from "./world";

// How long it goes up for after it was placed.
const RISING = 1.5;

export class Building extends Thing {
    isBuilding = true;
    isSoldier = false;
    cells;
    private age = 0;

    // The cell in front of its door, and the unit that is inside.
    exit = null;
    guest = null;
    private isLeaving = false;

    // How far its door or gate is open, from 0 to 1, and for how long it still has to be.
    private open = 0;
    private untilShut = 0;

    // `cell` is its top left corner.
    constructor(side, kind, readonly cell) {
        super(side, kind, BUILDINGS[kind]);
        let [columns, rows] = this.data.size;
        this.cells = footprint(kind, cell);
        world.fill(this.cells, this);
        for (let it in this.cells) { side.sees(it, this.data.sight); }
        this.x = (world.column(cell) + columns / 2) * TILE;
        this.y = (world.row(cell) + rows / 2) * TILE;
        this.exit = exitOf(kind, cell);
    }

    get isFence() { return this.data.isFence ?? false; }
    get isGate() { return this.data.isGate ?? false; }

    // Whether a unit gets through. Chapter 9 has some that let one.
    lets(unit) { return false; }

    // The part of it that is nearest to a cell, which is what others walk up to.
    nearestCell(cell) {
        let [columns, rows] = this.data.size;
        let left = world.column(this.cell);
        let top = world.row(this.cell);
        let column = world.column(cell).clamp(left, left + columns - 1);
        let row = world.row(cell).clamp(top, top + rows - 1);
        return world.cell(column, row);
    }

    // For what is there from the start, and doesn't have to be built first.
    finish() { this.age = RISING; }

    update(dt) {
        this.age += dt;
        this.untilShut -= dt;
        this.open = math.clamp(this.open + (this.untilShut > 0 ? 3 : -3) * dt, 0, 1);
        this.watchGuest();
    }

    // Opens its door or gate for a moment, and answers whether it is all the way open by now.
    opens() {
        this.untilShut = 0.4;
        return this.open >= 1;
    }

    // Where the door is on the ground, and a place behind it where a vehicle is out of sight.
    private get doorway() { return [world.middle(this.exit)[0], this.y + this.data.door.y]; }
    get inside() {
        let [x, y] = this.doorway;
        return [x, y - 21];
    }

    // Lets a unit out: through the door, and then into the cell in front of it.
    release(unit) {
        let [x, y] = this.doorway;
        this.guest = unit;
        this.isLeaving = true;
        unit.home = this;
        unit.lane = [[x, y + 13]];
        unit.x = x;
        // A soldier only has to be behind the door, and a vehicle further back than it is long.
        unit.y = y - (unit.isSoldier ? 6 : 21);
    }

    // Forgets the unit once it is out of the door, or no more.
    private watchGuest() {
        if (this.guest == null) { return; }
        if (this.guest.isDead or (this.isLeaving and this.guest.y > this.y + this.data.door.y + 12)) {
            this.guest.home = null;
            this.guest = null;
        }
    }

    // Which frame it is: those of being built, and then the finished one.
    private get frame() {
        return this.isFence ? 0 : math.min(FINISHED, (this.age / RISING * FINISHED).floor());
    }

    // Whether all of it lies on the ground, so that whoever is there is in front of it. Chapter 9
    // has something that does.
    private get isFlat() { return false; }

    // The slabs that it stands on. They are drawn before everything else, as they lie on the ground.
    drawGround() {
        if (this.isFlat) { this.drawSelf(); }
        let [columns, rows] = this.data.size;
        if (this.cells.length() > 1 and !this.isFence) {
            drawPad(world.column(this.cell) * TILE, world.row(this.cell) * TILE, columns, rows);
        }
    }

    private drawSelf() { drawPicture(this.kind, this.x, this.y, this.side.index, 0, this.frame); }

    draw() {
        if (this.isFlat) { return; }
        let hasDoor = this.data.door != null and this.age >= RISING;
        if (hasDoor) { this.drawInside(); }
        this.drawSelf();
        // What is out of the door already is in front of the building.
        if (hasDoor and this.guest != null) {
            camera.onlyBelow(this.y + this.data.door.y);
            this.guest.drawSelf();
            camera.onlyBelow(0);
        }
        if (this.data.turret != null and this.age >= RISING) { this.drawTurret(); }
    }

    // The picture of the building has a hole where its door is. Behind that is the dark, then
    // whoever comes out, and then the shutter, which slides up.
    private drawInside() {
        let { width, height } = this.data.door;
        let [x, y] = this.doorway;
        canvas.setColor(38, 28, 44);
        canvas.filledRectangle(x - width / 2, y - height, width, height);
        canvas.setColor(color.white);
        if (this.guest != null) { this.guest.drawSelf(); }
        drawPicture(this.kind + "Door", x, y - (this.open * height).round());
    }

    drawSelection() {
        let [columns] = this.data.size;
        this.drawHealth(columns * TILE - 4, this.y - heightOf(this.kind) - 5);
    }
}

// The cells that a building would cover, or `null` if a part of it would be outside.
export function footprint(kind, cell) {
    let [columns, rows] = BUILDINGS[kind].size;
    let left = world.column(cell);
    let top = world.row(cell);
    if (!world.has(left + columns - 1, top + rows - 1)) { return null; }
    let cells = [];
    for (let row in 0..<rows) {
        for (let column in 0..<columns) { cells.push(world.cell(left + column, top + row)); }
    }
    return cells;
}

// The cell in front of the door that a building would have, or `null` if it has none.
export function exitOf(kind, cell) {
    let { door, size } = BUILDINGS[kind];
    return door == null ? null : cell + world.cell(door.column, size[1]);
}
```

`release` is the way out. The unit gets a `lane`, which is a list of places to go through before anything else: here it
is one right in front of the door. It asks its `home` in every frame whether the door is open, and that question is also
what keeps it open. Once the unit is outside, nobody asks anymore, and the shutter comes down.

A unit that is inside must not be drawn by itself:

**`unit.gs`**, in place of `draw` in `Unit`:

```ghost
    // Those who are still inside are drawn by the building, behind its door.
    draw() {
        if (this.home == null) { this.drawSelf(); }
    }
```

**`side.gs`**, with the imports:

```ghost
import { Building } from "./building";
```

**`side.gs`**, at the top of `Side`:

```ghost
    buildings = [];
```

**`side.gs`**, in place of `update` in `Side`:

```ghost
    addBuilding(kind, cell) {
        let building = new Building(this, kind, cell);
        this.buildings.push(building);
        return building;
    }

    update(dt) {
        for (let building in this.buildings) { building.update(dt); }
        for (let unit in this.units) { unit.update(dt); }
    }
```

`drawPad` lays slabs of concrete below a building, one for each of its cells. They show which ground it takes, and they
are drawn before everything else, as they lie flat.

Each side begins with a construction yard and three riflemen below it. The factory and its tank are only here to try the
door.

**`main.gs`**, in place of `begin`:

```ghost
function begin() {
    world.load("resources/level.txt");
    ground.paint();
    plantTrees();
    effects.clear();
    sides = [new Side(0, true), new Side(1, false)];
    sides[0].enemy = sides[1];
    sides[1].enemy = sides[0];
    for (let index, side in sides) {
        let start = world.starts[index];
        side.addBuilding("yard", start).finish();
        for (let cell in world.freeCells(start + world.columns * 6, 3)) { side.addUnit("rifle", cell); }
    }
    let factory = sides[0].addBuilding("factory", world.starts[0] + 6);
    factory.finish();
    let tank = sides[0].addUnit("tank", factory.exit);
    factory.release(tank);
    tank.moveTo(factory.exit + world.columns * 3 + 4);
    pointer = new Pointer(sides[0]);
    camera.lookAt(...world.middle(world.starts[0]));
    tell("Welcome, commander");
}
```

**`main.gs`**, in place of `drawThings`:

```ghost
// Whatever is further down is nearer, so it is drawn later and hides what is behind it.
function drawThings() {
    let things = trees;
    for (let side in sides) {
        for (let building in side.buildings) { building.drawGround(); }
        things = things.concat(side.buildings).concat(side.units);
    }
    let shown = things.filter((it) => camera.shows(it.x, it.y, 90));
    for (let thing in shown.sort((a, b) => a.y - b.y)) { thing.draw(); }
}
```

![A tank drives out of the factory](rts/5.png)

Send the riflemen to the other side of the yard, and they walk around it, and behind its crane.

## 6. The sidebar

This is the heart of a game like *Command & Conquer*. A click starts the work, the money drains away while it goes on, a
finished building waits until you place it, and a finished unit comes out of a door.

### Making things

The rules are in `Side`, and nothing about them is on the screen. That way the computer can play by the same ones in
chapter 11.

A side has three **lines**, one each for buildings, soldiers and vehicles. They work at the same time, and each makes
one thing after the other.

**`side.gs`**, with the imports:

```ghost
import "ghost:math";
import { Building, exitOf, footprint } from "./building";
import { BUILDINGS, BUILD_SPEED, dataOf, UNITS } from "./data";
import { tell } from "./news";
import { world } from "./world";
```

**`side.gs`**, below the imports:

```ghost
// How far from its other buildings a side can build.
const NEARBY = 5;

// Something that is being made, and what is waiting for its turn after it.
class Line {
    kind = null;
    paid = 0;
    isReady = false;
    waiting = [];

    next() {
        this.kind = this.waiting.shift();
        this.paid = 0;
        this.isReady = false;
    }
}
```

**`side.gs`**, at the top of `Side`:

```ghost
    credits = 5000;
    lines = { building: new Line(), soldier: new Line(), vehicle: new Line() };
```

**`side.gs`**, in place of `update` in `Side`:

```ghost
    update(dt) {
        for (let _, line in this.lines) { this.work(line, dt); }
        for (let building in this.buildings) { building.update(dt); }
        for (let unit in this.units) { unit.update(dt); }
    }

    hasBuilding(kind) { return this.buildings.some((it) => it.kind == kind); }

    get powerMade() { return this.buildings.reduce((sum, it) => sum + math.max(0, it.data.power), 0); }

    get powerUsed() { return this.buildings.reduce((sum, it) => sum - math.min(0, it.data.power), 0); }

    get hasPower() { return this.powerMade >= this.powerUsed; }

    lineOf(kind) {
        return BUILDINGS.has(kind) ? this.lines.building : this.lines[UNITS[kind].armor];
    }

    isOffered(kind) { return dataOf(kind).needs.every((it) => this.hasBuilding(it)); }

    order(kind) {
        let line = this.lineOf(kind);
        if (!this.isOffered(kind)) { return; }
        // One building at a time, but as many units in a row as somebody likes.
        if (line.kind != null and BUILDINGS.has(kind)) { return; }
        line.waiting.push(kind);
        if (line.kind == null) { line.next(); }
    }

    // Takes back the last order of a kind. What was paid for it already comes back.
    cancel(kind) {
        let line = this.lineOf(kind);
        let last = line.waiting.reverse().indexOf(kind);
        if (last >= 0) {
            line.waiting.removeAt(line.waiting.length() - 1 - last);
        } else if (line.kind == kind) {
            this.credits += line.paid;
            line.next();
        }
    }

    private work(line, dt) {
        if (line.kind == null or line.isReady) { return; }
        let { name, cost, isFence } = dataOf(line.kind);
        // Without enough power everything takes twice as long. Without money it stands still.
        let part = BUILD_SPEED * dt * (this.hasPower ? 1 : 0.5);
        part = math.min(part, cost - line.paid, this.credits);
        this.credits -= part;
        line.paid += part;
        // Adding up many small parts comes out a tiny bit below the cost.
        if (line.paid < cost - 0.001) { return; }

        if (BUILDINGS.has(line.kind)) {
            line.isReady = true;
            if (isFence == null) { this.say("Construction complete", "ready"); }
        } else if (this.deliver(line.kind)) {
            this.say(`${name} ready`, "ready");
            line.next();
        }
    }

    say(text, sound) {
        if (this.isPlayer) { tell(text, sound); }
    }
```

Nothing is paid at once. `work` takes a little money in each frame, up to what is there, so you can start a refinery
with half the money and finish it with what comes in. This is what gives these games their rhythm.

A finished unit needs a door. `deliver` looks for a building that has one free, puts the unit inside, and tells it to
drive on a bit once it is out. If somebody stands in front of the door, they are asked to go, and it tries again in the
next frame.

**`side.gs`**, at the end of `Side`:

```ghost
    // Finds a door for a new unit to come out of. Answers whether there was one.
    private deliver(kind) {
        let home = this.buildings.find((it) => {
            if (it.kind != UNITS[kind].needs[0] or it.guest != null) { return false; }
            return world.isOpen(it.exit) and this.blockerOf(kind, it.exit) == null;
        });
        if (home == null) {
            this.clearExits(kind);
            return false;
        }
        let unit = this.addUnit(kind, home.exit);
        home.release(unit);
        // It goes a bit further, so that there is room for the next one.
        let near = world.inside(world.column(home.exit), world.row(home.exit) + 3);
        let [place] = world.placesFor([unit], near);
        unit.moveTo(place);
        return true;
    }

    // What the map has to know about a unit that isn't there yet, and who is in its way.
    private newcomer(kind, exit) { return { isSoldier: UNITS[kind].armor == "soldier", cell: exit }; }
    private blockerOf(kind, exit) {
        return world.units[exit] ?? world.blocker(this.newcomer(kind, exit), exit);
    }

    // Asks whoever stands in front of a door to go somewhere else.
    private clearExits(kind) {
        for (let { kind: other, exit } in this.buildings) {
            if (other != UNITS[kind].needs[0]) { continue; }
            this.blockerOf(kind, exit)?.makeWay(this.newcomer(kind, exit), exit);
        }
    }

    canBuildOn(cell) { return world.isFree(cell) and world.ore[cell] == 0; }

    // Whether a building can stand there: on free ground, near another one of this side, and
    // with nothing in front of a door.
    canPlace(kind, cell) {
        let cells = footprint(kind, cell);
        if (cells == null or !cells.every((it) => this.canBuildOn(it))) { return false; }
        let exit = exitOf(kind, cell);
        if (exit != null and !world.isOpen(exit)) { return false; }
        if (this.buildings.some((it) => it.exit != null and cells.contains(it.exit))) { return false; }
        // Every cell counts, so that it can be as far away on one side as on the other.
        let isNear = (cell, other) => world.steps(other.nearestCell(cell), cell) <= NEARBY;
        return this.buildings.some((other) => cells.some((it) => isNear(it, other)));
    }

    place(kind, cell) {
        this.addBuilding(kind, cell);
        this.lines.building.next();
    }
```

### Showing it

The panel is one picture with fifteen wells in it. The left column has the base, the middle one what guards it, and the
right one the units.

**`sidebar.gs`** is new:

```ghost
// The right side of the screen: the radar, the money, the power, and what can be made.

import "ghost:math";
import "lumen:canvas";
import "lumen:color";
import { Image } from "lumen:image";
import "lumen:mouse";
import { drawIcon } from "./art";
import { VIEW } from "./camera";
import { BUILDINGS, dataOf } from "./data";
import { play } from "./news";

const panel = new Image("resources/panel.png");

// Three columns of buttons: the base, what guards it, and the units.
const COLUMNS = [
    ["power", "refinery", "barracks", "factory"],
    ["turret", "sandbags", "wall", "gate", "tower"],
    ["rifle", "rocket", "buggy", "tank", "harvester"],
];
const LEFT = VIEW.width + 3;
const FIRST = 132;
const WIDTH = 41;
const HEIGHT = 45;

export class Sidebar {
    constructor(private side, private pointer) {}

    pressed(x, y, button) {
        let kind = this.kindAt(x, y);
        if (kind != null and this.side.isOffered(kind)) { this.pressedButton(kind, button); }
    }

    // What is on the button at a place, or `null`.
    private kindAt(x, y) {
        let column = ((x - LEFT) / WIDTH).floor();
        let row = ((y - FIRST) / HEIGHT).floor();
        return row < 0 ? null : COLUMNS[column]?.[row];
    }

    private pressedButton(kind, button) {
        play("click");
        let line = this.side.lineOf(kind);
        if (button == "right") {
            this.side.cancel(kind);
            this.pointer.placing = null;
        } else if (line.isReady and line.kind == kind) {
            this.pointer.placing = kind;
        } else {
            this.side.order(kind);
        }
    }

    draw() {
        panel.draw(VIEW.width, 0);
        canvas.setColor(color.hex("#ffcb52"));
        canvas.printf(this.side.credits.round(), VIEW.width, 98, 118, "right");
        this.drawPower();
        for (let column, kinds in COLUMNS) {
            for (let row, kind in kinds) { this.drawButton(kind, LEFT + column * WIDTH, FIRST + row * HEIGHT); }
        }
        this.drawHint();
    }

    // How much of the power is used: green while there is enough.
    private drawPower() {
        let { powerMade: made, powerUsed: used } = this.side;
        let most = math.max(made, used, 1);
        canvas.setColor(this.side.hasPower ? color.hex("#63c74d") : color.hex("#e23a43"));
        canvas.filledRectangle(VIEW.width + 18, 121, (104 * used / most).round(), 4);
        canvas.setColor(color.white);
        canvas.filledRectangle(VIEW.width + 17 + (104 * made / most).round(), 120, 1, 6);
    }

    private drawButton(kind, x, y) {
        let isOffered = this.side.isOffered(kind);
        let line = this.side.lineOf(kind);
        let isNow = line.kind == kind;

        canvas.setColor(255, 255, 255, isOffered ? 1 : 0.25);
        drawIcon(kind, x + 1, y + 2);

        if (isNow and line.isReady) {
            canvas.setColor(24, 20, 37, 0.75);
            canvas.filledRectangle(x + 2, y + 14, 36, 15);
            canvas.setColor(color.hex("#ffcb52"));
            canvas.printf("Place", x, y + 12, 41, "center");
        } else if (isNow) {
            // The shadow goes up as the work gets done.
            canvas.setColor(24, 20, 37, 0.6);
            let left = 1 - line.paid / dataOf(kind).cost;
            canvas.filledRectangle(x + 2, y + 2, 36, (39 * left).round());
        }
        canvas.setColor(color.white);
        let count = line.waiting.filter((it) => it == kind).length() + (isNow ? 1 : 0);
        if (count > 1) { canvas.print(count, x + 4, y); }
    }

    // The name and the price of what the mouse is on, or what is missing for it.
    private drawHint() {
        let kind = mouse.x < VIEW.width ? null : this.kindAt(mouse.x, mouse.y);
        if (kind == null) { return; }
        let { name, cost, needs } = dataOf(kind);
        let missing = needs.find((it) => !this.side.hasBuilding(it));
        let text = missing == null ? `${name}  $${cost}` : `${name}  needs a ${BUILDINGS[missing].name}`;
        let width = canvas.getFont().getWidth(text) + 14;
        canvas.setColor(24, 20, 37, 0.75);
        canvas.filledRectangle(VIEW.width - width - 6, VIEW.height - 26, width, 20);
        canvas.setColor(color.white);
        canvas.print(text, VIEW.width - width + 1, VIEW.height - 26);
    }
}
```

The sidebar only reads from `Side` and calls `order` and `cancel`. It keeps nothing of its own, so it can never show
something that isn't true.

### Placing a building

A building always stands on whole cells. Its `size` says how many, its picture is drawn around the middle of them, and
its door is in the middle of one. So whatever you put beside each other lines up, and a wall meets the next piece exactly.

The mouse is hardly ever at the corner of a cell. `corner` takes the place where the top left corner of the building
would be and looks up the cell there, and that is all there is to snapping. While you place something, the grid is drawn
over the ground.

**`pointer.gs`**, with the imports:

```ghost
import { drawPicture, FINISHED, TILE } from "./art";
import { footprint } from "./building";
import { BUILDINGS } from "./data";
```

**`pointer.gs`**, at the top of `Pointer`:

```ghost
    // The building that is about to be placed, or `null`.
    placing = null;
```

**`pointer.gs`**, in place of `pressed` in `Pointer`:

```ghost
    pressed(x, y, button, clicks) {
        if (this.placing != null) {
            if (button == "right") { this.placing = null; } else { this.build(x, y); }
        } else if (button == "right") {
            this.command(x, y);
        } else if (clicks == 2) {
            this.selectAlike(x, y);
        } else {
            this.start = [x, y];
        }
    }

    // The cell for the top left corner of a building with the mouse at its middle. A building only
    // ever stands on whole cells, so this is where it snaps to.
    private corner(x, y) {
        let [columns, rows] = BUILDINGS[this.placing].size;
        return world.cellAt(x - (columns - 1) * TILE / 2, y - (rows - 1) * TILE / 2);
    }

    private build(x, y) {
        let cell = this.corner(x, y);
        if (cell == null or !this.side.canPlace(this.placing, cell)) { return; }
        this.side.place(this.placing, cell);
        this.placing = null;
        play("click");
    }

    // The cells of the map, which are only shown while they matter.
    private drawGrid() {
        canvas.setColor(24, 20, 37, 0.12);
        camera.eachCorner((column, row) => {
            canvas.filledRectangle(column * TILE - 1, row * TILE, 1, TILE - 1);
            canvas.filledRectangle(column * TILE - 1, row * TILE - 1, TILE, 1);
        });
        canvas.setColor(color.white);
    }

    // The building under the mouse, on cells that are green if it can stand there.
    private drawPlacing() {
        this.drawGrid();
        let cell = this.corner(...camera.toWorld(mouse.x, mouse.y));
        let cells = cell == null ? null : footprint(this.placing, cell);
        if (cells == null) { return; }
        let canPlace = this.side.canPlace(this.placing, cell);
        for (let it in cells) {
            let [x, y] = world.middle(it);
            // Yellow is good ground that is too far away.
            let tint = canPlace ? color.green : this.side.canBuildOn(it) ? color.yellow : color.red;
            canvas.setColor(tint.withAlpha(0.45));
            canvas.filledRectangle(x - TILE / 2, y - TILE / 2, TILE - 1, TILE - 1);
        }
        let [columns, rows] = BUILDINGS[this.placing].size;
        let x = (world.column(cell) + columns / 2) * TILE;
        let y = (world.row(cell) + rows / 2) * TILE;
        canvas.setColor(255, 255, 255, 0.6);
        drawPicture(this.placing, x, y, this.side.index, 0, FINISHED);
        canvas.setColor(color.white);
    }
```

**`pointer.gs`**, in place of `draw` in `Pointer`:

```ghost
    // This is drawn in the world.
    draw() {
        for (let unit in this.selected) { unit.drawSelection(); }
        if (mouse.x < VIEW.width) {
            let cell = world.cellAt(...camera.toWorld(mouse.x, mouse.y));
            if (cell != null) { world.buildings[cell]?.drawSelection(); }
        }
        if (this.start != null) {
            canvas.setColor(color.white);
            canvas.rectangle(...this.box());
        }
        if (this.placing != null and mouse.x < VIEW.width) { this.drawPlacing(); }
    }
```

This also shows the health of the building under the mouse.

**`main.gs`**, with the imports:

```ghost
import { Sidebar } from "./sidebar";
```

**`main.gs`**, below the imports:

```ghost
let sidebar;
```

**`main.gs`**, in place of `begin`:

```ghost
function begin() {
    world.load("resources/level.txt");
    ground.paint();
    plantTrees();
    effects.clear();
    sides = [new Side(0, true), new Side(1, false)];
    sides[0].enemy = sides[1];
    sides[1].enemy = sides[0];
    for (let index, side in sides) {
        let start = world.starts[index];
        side.addBuilding("yard", start).finish();
        for (let cell in world.freeCells(start + world.columns * 6, 3)) { side.addUnit("rifle", cell); }
    }
    pointer = new Pointer(sides[0]);
    sidebar = new Sidebar(sides[0], pointer);
    camera.lookAt(...world.middle(world.starts[0]));
    tell("Build a power plant");
}
```

**`main.gs`**, in place of `draw`:

```ghost
function draw() {
    camera.begin();
    ground.draw();
    drawOre();
    effects.drawLow();
    drawThings();
    effects.drawHigh();
    pointer.draw();
    camera.end();

    sidebar.draw();
    drawNews();
}
```

**`main.gs`**, in place of `mousepressed`:

```ghost
function mousepressed(x, y, button, clicks) {
    if (x < VIEW.width) {
        pointer.pressed(...camera.toWorld(x, y), button, clicks);
    } else {
        sidebar.pressed(x, y, button);
    }
}
```

**`main.gs`**, in place of `keypressed`:

```ghost
function keypressed(key, isRepeat) {
    if (isRepeat) { return; }
    if (key == "F11") { window.toggleFullscreen(); }
    if (key == "Escape") {
        pointer.placing = null;
        pointer.selected = [];
    }
    if ("123456789".contains(key)) { pointer.group(key); }
}
```

![Placing a power plant](rts/6.png)

Build a power plant, then barracks, then a few soldiers, and watch the door. What you can't have yet is pale, and the
hint at the bottom says what is missing for it. Keep an eye on the bar: once a side uses more power than it makes, the
bar turns red and all work takes twice as long.

The space at the top is for the radar. Now you run out of money, and nothing brings any in.

## 7. Ore

### What the map gives

**`world.gs`**, at the end of `World`:

```ghost
    // The nearest cell with ore where nobody else is, or `null`.
    findOre(unit) {
        let best = null;
        let least = math.infinity;
        for (let cell, ore in this.ore) {
            if (ore > 0 and this.buildings[cell] == null) {
                let steps = this.steps(unit.cell, cell);
                if (steps < least and this.blocker(unit, cell) == null) {
                    best = cell;
                    least = steps;
                }
            }
        }
        return best;
    }

    // Takes up to so much ore out of a cell, and answers how much there was.
    takeOre(cell, wanted) {
        let taken = math.min(wanted, this.ore[cell]);
        this.ore[cell] -= taken;
        return taken;
    }
```

### The harvester

A harvester is a unit that always knows what to do next. `Unit` calls `idle` whenever it stands still with nowhere to
go, so that is the only place where it has to decide.

**`harvester.gs`** is new:

```ghost
// The vehicle that a side lives on. It looks for ore, fills up, brings it to a refinery, and
// begins again, without being told.

import "ghost:math";
import "ghost:random";
import "lumen:canvas";
import "lumen:color";
import { ahead } from "./art";
import { effects } from "./effects";
import { Unit } from "./unit";
import { world } from "./world";

// How many credits fit in, and how many it takes and gives in a second.
const LOAD = 700;
const MINING = 120;
const EMPTYING = 400;

export class Harvester extends Unit {
    private cargo = 0;
    private isFull = false;

    constructor(side, cell) { super(side, "harvester", cell); }

    idle(dt) {
        if (this.home != null) {
            this.empty(dt);
        } else if (this.isFull) {
            this.deliver();
        } else {
            this.mine(dt);
        }
    }

    private mine(dt) {
        if (world.ore[this.cell] > 0) {
            this.cargo += world.takeOre(this.cell, MINING * dt);
            this.isFull = this.cargo >= LOAD;
            this.driven += 12 * dt;
            if (random.integer(1, 12) == 1) {
                let [x, y] = ahead(this.angle, 28);
                effects.puff("dust", this.x + x + random.integer(-6, 6), this.y + y);
            }
            return;
        }
        let ore = world.findOre(this);
        if (ore != null) { this.moveTo(ore); } else { this.isFull = this.cargo > 0; }
    }

    // Drives to the door of a refinery, and in if nobody is.
    private deliver() {
        let refinery = this.side.nearest("refinery", this.cell);
        if (refinery == null) { return; }
        if (this.cell != refinery.exit) {
            this.moveTo(refinery.exit);
        } else if (refinery.guest == null) {
            refinery.admit(this);
        }
    }

    private empty(dt) {
        let part = math.min(this.cargo, EMPTYING * dt);
        this.cargo -= part;
        this.side.credits += part;
        if (this.cargo > 0) { return; }
        // It leaves backwards, as there is no room to turn.
        this.isFull = false;
        this.isBacking = true;
        this.home.release(this);
    }

    // It waits inside with nowhere to go, which is not the middle of its cell.
    move(dt) {
        if (this.home != null and this.lane.isEmpty() and !this.isBacking) { return false; }
        let isMoving = super.move(dt);
        if (!isMoving) { this.isBacking = false; }
        return isMoving;
    }

    // It moves often enough by itself.
    makeWay(unit, cell) {}

    drawSelection() {
        super.drawSelection();
        canvas.setColor(color.yellow);
        let width = (34 * math.min(1, this.cargo / LOAD)).round();
        canvas.filledRectangle(this.x.round() - 17, this.y.round() + 17, width, 2);
        canvas.setColor(color.white);
    }
}
```

There is no list of steps in here, only the question of what is true now. That makes it hard to break: send it somewhere
else, take its ore away, destroy its refinery, and it goes on with whatever makes sense from there.

It drives into the refinery through the same kind of door that a tank comes out of. There is no room to turn in there,
so it leaves backwards, which takes one word: `isBacking` turns the angle by half a turn in `driveTo`.

**`building.gs`**, at the end of `Building`:

```ghost
    // Lets a unit in that stands in front of it.
    admit(unit) {
        this.guest = unit;
        this.isLeaving = false;
        unit.home = this;
        unit.lane = [this.inside];
    }
```

**`side.gs`**, with the imports:

```ghost
import { Harvester } from "./harvester";
```

**`side.gs`**, in place of `addUnit` in `Side`:

```ghost
    addUnit(kind, cell) {
        let unit = kind == "harvester" ? new Harvester(this, cell) : new Unit(this, kind, cell);
        this.units.push(unit);
        return unit;
    }

    // The nearest building of a kind, or `null`.
    nearest(kind, cell) {
        let steps = (it) => world.steps(cell, it.nearestCell(cell));
        return this.buildings.filter((it) => it.kind == kind).sort((a, b) => steps(a) - steps(b)).first();
    }
```

**`side.gs`**, in place of `addBuilding` in `Side`:

```ghost
    addBuilding(kind, cell) {
        let building = new Building(this, kind, cell);
        this.buildings.push(building);
        // A refinery comes with somebody to work for it.
        if (kind == "refinery") {
            let cells = world.freeCells(building.exit, 1);
            if (!cells.isEmpty()) { this.addUnit("harvester", cells[0]); }
        }
        return building;
    }
```

![A harvester backs out of the refinery](rts/7.png)

Build a refinery near the ore, and money comes in. How near makes a real difference, and that is the first decision that
this game asks of you.

## 8. Shooting

### Shots and explosions

A shot is on its way for a moment, and does its damage when it gets there. It follows its target, so it always hits:
whether somebody dodged is hard to see with soldiers this small, and misses would only look like mistakes.

It begins at the end of the barrel. `barrel` in the data is how far that is from the middle, and `up` how high, which is
why the shots of a guard tower come from its top.

**`effects.gs`**, with the imports:

```ghost
import "ghost:math";
import "ghost:random";
import { ahead, drawPicture, frameOf } from "./art";
import { play } from "./news";
```

**`effects.gs`**, below the imports:

```ghost
class Shot {
    x;
    y;
    private angle;
    private weapon;
    private flown = 0;

    constructor(shooter, private target) {
        this.weapon = shooter.data.weapon;
        this.angle = shooter.aim;
        // It begins where the barrel ends.
        let [x, y] = shooter.mount;
        let [across, down] = ahead(this.angle, this.weapon.barrel);
        this.x = x + across;
        this.y = y + down - this.weapon.up;
    }

    // Answers whether it still flies.
    update(dt) {
        let x = this.target.x;
        let y = this.target.y - (this.target.isSoldier ? 7 : 12);
        let distance = math.distance(this.x, this.y, x, y);
        let step = this.weapon.speed * dt;
        if (distance <= step + 4) {
            let armor = this.target.isBuilding ? "building" : this.target.data.armor;
            this.target.hurt(this.weapon.damage * this.weapon.versus[armor]);
            if (this.weapon.damage > 10) { effects.blast(x, y, true); } else { effects.puff("dust", x, y); }
            return false;
        }
        this.angle = math.angle(this.x, this.y, x, y);
        this.x += math.cos(this.angle) * step;
        this.y += math.sin(this.angle) * step;
        let puffs = (this.flown / 9).floor();
        this.flown += step;
        if (this.weapon.shot == "missile" and (this.flown / 9).floor() > puffs) {
            effects.puff("smoke", this.x, this.y);
        }
        return true;
    }

    draw() { drawPicture(this.weapon.shot, this.x, this.y, 0, this.angle); }
}
```

**`effects.gs`**, at the top of `Effects`:

```ghost
    private shots = [];
```

**`effects.gs`**, in place of `clear` in `Effects`:

```ghost
    clear() {
        this.shots = [];
        this.low = [];
        this.high = [];
    }

    fire(shooter, target) {
        let shot = new Shot(shooter, target);
        this.shots.push(shot);
        let { x, y } = shot;
        this.show(0.09, (share) => drawPicture("flash", x, y, 0, 0, (share * 2.99).floor()));
        this.hear("shot", shooter);
    }

    // Only what happens on the screen is heard.
    hear(sound, thing) {
        if (camera.shows(thing.x, thing.y)) { play(sound); }
    }

    blast(x, y, isSmall = false, delay = 0) {
        if (isSmall) {
            this.show(0.35, (share) => drawPicture("pop", x, y, 0, 0, (share * 4.99).floor()), delay);
        } else {
            this.show(0.75, (share) => drawPicture("blast", x, y, 0, 0, (share * 7.99).floor()), delay);
        }
    }

    // Something that is badly damaged smokes.
    smoke(thing, up) {
        if (random.integer(1, 7) == 1) {
            let x = thing.x + random.integer(-4, 4);
            let y = thing.y - up;
            this.show(0.9, (share) => {
                drawPicture("smoke", x + share * 5, y - share * 18, 0, 0, (share * 3.99).floor());
            });
        }
    }

    // A soldier who falls, and lies there for a while.
    fall(unit) {
        let { kind, x, y, angle } = unit;
        let side = unit.side.index;
        let draw = (share) => {
            canvas.setColor(255, 255, 255, math.min(1, (1 - share) * 4));
            drawPicture(kind, x, y, side, angle, frameOf("fall", share * 5, false));
            canvas.setColor(color.white);
        };
        this.low.push({ seconds: 5, draw, age: 0 });
    }
```

**`effects.gs`**, in place of `update` in `Effects`:

```ghost
    update(dt) {
        this.shots = this.shots.filter((it) => it.update(dt));
        let goOn = (shows) => {
            for (let show in shows) { show.age += dt / show.seconds; }
            return shows.filter((it) => it.age < 1);
        };
        this.low = goOn(this.low);
        this.high = goOn(this.high);
    }
```

**`effects.gs`**, in place of `drawHigh` in `Effects`:

```ghost
    drawHigh() {
        for (let shot in this.shots) { shot.draw(); }
        for (let show in this.high) {
            if (show.age >= 0) { show.draw(show.age); }
        }
    }
```

### Aiming

Tanks, soldiers and turrets fight in the same way, so it goes into `Thing`: aim at what you were told to, or else at the
nearest enemy in range, and shoot **once the barrel points there**. That last part is what makes the turrets worth it. A
tank with an enemy behind it needs a second before its first shot, and a buggy that drives around it can use that.

**`thing.gs`**, with the imports:

```ghost
import { effects } from "./effects";
import { world } from "./world";
```

**`thing.gs`**, at the top of `Thing`:

```ghost
    // What it was told to attack, and what it shoots at.
    target = null;
    foe = null;
    private untilLook = 0;
    private untilShot = 0;
```

**`thing.gs`**, at the end of `Thing`:

```ghost
    hurt(damage) {
        if (this.isDead) { return; }
        this.health -= damage;
        this.side.wasHurt(this);
        if (this.health <= 0) {
            this.isDead = true;
            this.die();
        }
    }

    // How far it is to another, in cells.
    private reach(other) {
        let near = other.nearestCell(this.cell);
        let across = world.column(this.cell) - world.column(near);
        let down = world.row(this.cell) - world.row(near);
        return math.hypot(across, down);
    }

    private canHit(other) { return !other.isDead and this.reach(other) <= this.data.weapon.range; }

    // Aims at somebody in range and shoots, and answers who that is. It is `null` if nobody is.
    fight(dt) {
        if (this.data.weapon == null) { return null; }
        this.untilShot -= dt;
        this.untilLook -= dt;
        this.recoil = math.max(0, this.recoil - 12 * dt);

        if (this.target != null and this.canHit(this.target)) {
            this.foe = this.target;
        } else if (this.untilLook <= 0) {
            // Looking around takes time, so nobody does it in every frame.
            this.untilLook = 0.25;
            this.foe = this.nearestEnemy();
        }
        if (this.foe != null and !this.canHit(this.foe)) { this.foe = null; }
        if (this.foe == null) {
            this.aimAt(this.angle, dt);
            return null;
        }

        let wanted = math.angle(this.x, this.y, this.foe.x, this.foe.y);
        this.aimAt(wanted, dt);
        if (this.untilShot <= 0 and math.cos(wanted - this.aim) > 0.99) {
            this.untilShot = this.data.weapon.reload;
            this.recoil = this.data.weapon.kick;
            effects.fire(this, this.foe);
        }
        return this.foe;
    }

    // Whoever moves goes first, then what shoots, and fences only when nothing else is there.
    private nearestEnemy() {
        let { units, buildings } = this.side.enemy;
        return this.nearestOf(units)
            ?? this.nearestOf(buildings.filter((it) => it.data.weapon != null))
            ?? this.nearestOf(buildings.filter((it) => !it.isFence))
            ?? (this.isPassing ? null : this.nearestOf(buildings));
    }

    // Whether it is on its way to somewhere, and shouldn't stop for every fence.
    get isPassing() { return false; }

    private nearestOf(things) {
        let best = null;
        let least = this.data.weapon.range;
        for (let other in things) {
            let reach = this.reach(other);
            if (!other.isDead and reach <= least) {
                best = other;
                least = reach;
            }
        }
        return best;
    }
```

`math.cos(wanted - this.aim) > 0.99` is the question whether two angles are nearly the same. A cosine doesn't care how
often somebody has turned around, so there is nothing to go wrong with 350 and 10 degrees.

Whoever has a turret can shoot on the way, and everybody else has to stand still for it. When a unit stands still, or
was told to attack, or to fight on its way, it stops for the enemy. On a plain move it keeps going, so that you can
always get your tanks out of a fight.

**`unit.gs`**, in place of `moveTo` in `Unit`:

```ghost
    moveTo(goal, isHunting = false) {
        this.goal = goal;
        this.target = null;
        this.isHunting = isHunting;
        this.path = null;
        this.tries = 0;
        this.wait = 0;
    }

    attack(target) {
        this.moveTo(target.nearestCell(this.cell));
        this.target = target;
    }
```

**`unit.gs`**, in place of `update` in `Unit`:

```ghost
    update(dt) {
        this.time += dt;
        this.wait -= dt;
        // Nobody goes through a door that isn't open.
        if (this.home != null and !this.home.opens()) { return; }
        let isMoving = this.move(dt);
        this.pose = isMoving ? "walk" : "idle";
        // A turret can shoot on the way. Everybody else has to stand still for it.
        if (isMoving and (this.data.turret == null or this.home != null)) { return; }

        if (this.target != null) { this.chase(); }
        let foe = this.fight(dt);
        if (isMoving) { return; }
        let isStaying = this.goal == null or foe == this.target or (this.isHunting and !this.isCrowded());
        if (foe != null and isStaying) {
            this.pose = "shoot";
            return;
        }
        if (this.wait > 0) { return; }
        if (this.goal != null) { this.advance(); } else { this.idle(dt); }
    }

    get isPassing() { return this.goal != null; }

    // Whether another vehicle is right behind it. It then drives on a bit, to give it room.
    private isCrowded() {
        if (this.isSoldier) { return false; }
        return this.side.units.some((other) => {
            if (other.isSoldier or world.steps(other.cell, this.cell) > 3) { return false; }
            return world.steps(other.cell, this.goal) > world.steps(this.cell, this.goal);
        });
    }

    // Goes after its target when that has moved, and stops once it is gone.
    private chase() {
        if (this.target.isDead) {
            this.moveTo(null);
            return;
        }
        let cell = this.target.nearestCell(this.cell);
        if (this.goal == null or world.steps(cell, this.goal) > 1) {
            this.goal = cell;
            this.path = null;
        }
    }
```

**`unit.gs`**, in place of `drawSelf` in `Unit`:

```ghost
    die() {
        world.units[this.cell] = null;
        if (this.isSoldier) {
            effects.fall(this);
        } else {
            effects.blast(this.x, this.y);
            ground.scorch(this.x, this.y);
            effects.hear("blast", this);
        }
    }

    drawSelf() {
        let frame = this.isSoldier ? frameOf(this.pose, this.time) : (this.driven / 2).floor() % 4;
        drawPicture(this.kind, this.x, this.y, this.side.index, this.angle, frame);
        if (this.data.turret != null) { this.drawTurret(); }
        if (!this.isSoldier and this.share < 0.4) { effects.smoke(this, 18); }
    }
```

Buildings that are badly damaged have holes in the roof and burn at the places in `fires`, and a turret needs power.

**`building.gs`**, with the imports:

```ghost
import "ghost:random";
import { DAMAGED, drawPad, drawPicture, FINISHED, heightOf, TILE } from "./art";
import { effects } from "./effects";
import { ground } from "./ground";
```

**`building.gs`**, in place of `update` in `Building`:

```ghost
    update(dt) {
        this.age += dt;
        if (this.age > RISING and (this.side.hasPower or this.data.power == 0)) { this.fight(dt); }
        this.untilShut -= dt;
        this.open = math.clamp(this.open + (this.untilShut > 0 ? 3 : -3) * dt, 0, 1);
        this.watchGuest();
    }

    die() {
        effects.hear("blast", this);
        if (this.guest != null) { this.guest.home = null; }
        world.fill(this.cells, null);
        for (let cell in this.cells) {
            let [x, y] = world.middle(cell);
            if (this.isFence) {
                effects.blast(x, y, true);
            } else if (random.integer(1, 5) < 4) {
                // Not all of it at once, nor in a neat row.
                x += random.integer(-6, 6);
                y += random.integer(-12, 4);
                effects.blast(x, y, false, random.random(0, 0.6));
                ground.scorch(x, y);
            }
        }
    }
```

**`building.gs`**, in place of `draw` in `Building`:

```ghost
    draw() {
        if (this.isFlat) { return; }
        let hasDoor = this.data.door != null and this.age >= RISING;
        if (hasDoor) { this.drawInside(); }
        this.drawSelf();
        // What is out of the door already is in front of the building.
        if (hasDoor and this.guest != null) {
            camera.onlyBelow(this.y + this.data.door.y);
            this.guest.drawSelf();
            camera.onlyBelow(0);
        }
        if (this.data.turret != null and this.age >= RISING) { this.drawTurret(); }
        if (this.isBurning and !this.isFence) { this.drawFires(); }
    }

    private drawFires() {
        for (let index, [x, y] in this.data.fires ?? []) {
            drawPicture("flame", this.x + x, this.y + y, 0, 0, (this.age * 8 + index * 2).floor() % 4);
        }
        effects.smoke(this, 24);
    }
```

**`building.gs`**, in place of `frame` in `Building`:

```ghost
    private get isBurning() { return this.share < 0.5 and this.age >= RISING; }

    // Which frame it is: those of being built, the finished one, and the one with holes in it.
    private get frame() {
        if (this.isFence) { return 0; }
        let step = (this.age / RISING * FINISHED).floor();
        return step < FINISHED ? step : this.isBurning ? DAMAGED : FINISHED;
    }
```

### Who is gone, and who has to know

**`side.gs`**, at the top of `Side`:

```ghost
    private untilAlarm = 0;
```

**`side.gs`**, in place of `update` in `Side`:

```ghost
    update(dt) {
        this.untilAlarm -= dt;
        for (let _, line in this.lines) { this.work(line, dt); }
        for (let building in this.buildings) { building.update(dt); }
        for (let unit in this.units) { unit.update(dt); }
    }
```

**`side.gs`**, at the end of `Side`:

```ghost
    wasHurt(thing) {
        if (this.untilAlarm > 0 or !(thing.isBuilding or thing.kind == "harvester")) { return; }
        this.untilAlarm = 15;
        this.say(thing.isBuilding ? "Our base is under attack" : "Harvester under attack", "alarm");
    }

    // Lets go of what was destroyed.
    bury() {
        this.units = this.units.filter((it) => !it.isDead);
        this.buildings = this.buildings.filter((it) => !it.isDead);
    }
```

Damage is only done while the shots fly. So the dead are buried right after that, and none of them ever has another
turn.

**`main.gs`**, in place of `update`:

```ghost
function update(dt) {
    updateNews(dt);
    camera.update(dt);
    paths.left = 2;
    for (let side in sides) { side.update(dt); }
    effects.update(dt);
    ground.update();
    for (let side in sides) { side.bury(); }
    pointer.update();
}
```

### Attack!

A click with the right button on an enemy is an attack now. With A held down, everybody fights whoever they meet on the
way.

**`pointer.gs`**, in place of `command` in `Pointer`:

```ghost
    // Sends whoever is selected to a place, or to attack who is there.
    command(x, y) {
        let cell = world.cellAt(x, y);
        if (this.selected.isEmpty() or cell == null) { return; }
        play("click");
        let enemy = this.enemyAt(x, y);
        if (enemy != null) {
            let armed = this.selected.filter((it) => it.data.weapon != null);
            for (let unit in armed) { unit.attack(enemy); }
            effects.mark(enemy.x, enemy.y, color.red);
            return;
        }
        let isHunting = keyboard.isDown("A");
        this.send(cell, isHunting);
        effects.mark(x, y, isHunting ? color.red : color.green);
    }

    private enemyAt(x, y) {
        let unit = this.unitAt(x, y, this.side.enemy);
        if (unit != null) { return unit; }
        let building = world.buildings[world.cellAt(x, y)];
        return building?.side == this.side.enemy ? building : null;
    }
```

![Tanks fire at the other base while they drive](rts/8.png)

The other side has a yard and three riflemen in the upper right corner, and does nothing yet. Build a few tanks and pay
them a visit.

**Try it:** change one number in `versus` and save. `--watch` puts it into the running battle.

## 9. Walls and gates

The middle column of the sidebar has four more things to guard a base with. The **guard tower** is done already: it is a
building with a weapon and a turret, and its turret is a soldier with a gun. The other three are fences.

- A **wall** stops everybody.
- A **gate** is a wall that opens for its own side.
- **Sandbags** stop vehicles. Soldiers get over them, and are hurt only half as much while they are there.

All of that fits into one question that the map asks already: does this building let that unit through? `findPath` asks
it for every cell, so your tanks find the gate by themselves, and the enemy's look for a way around.

**`building.gs`**, in place of `lets` in `Building`:

```ghost
    get isShut() { return this.isGate and this.open < 1; }

    // Whether a unit gets through: everybody of its own side through a gate, and soldiers over
    // sandbags.
    lets(unit) {
        if (this.isGate) { return unit.side == this.side; }
        return this.kind == "sandbags" and unit.isSoldier;
    }
```

**`building.gs`**, in place of `update` in `Building`:

```ghost
    update(dt) {
        this.age += dt;
        if (this.age > RISING and (this.side.hasPower or this.data.power == 0)) { this.fight(dt); }
        if (this.isGate and this.hasVisitor()) { this.opens(); }
        this.untilShut -= dt;
        this.open = math.clamp(this.open + (this.untilShut > 0 ? 3 : -3) * dt, 0, 1);
        this.watchGuest();
    }

    // Whether one of its own side is on its way near a gate, or in it.
    private hasVisitor() {
        return this.side.units.some((it) => {
            let steps = world.steps(it.cell, this.nearestCell(it.cell));
            return steps < (it.goal != null ? 4 : it.isSoldier ? 1 : 2);
        });
    }
```

A gate opens when somebody of its side comes near. `Unit.advance` has asked for `isShut` since chapter 4, so they wait
until it is open. An open gate has sunk into the ground, so it is drawn with the slabs, below whoever drives over it.

**`building.gs`**, in place of `isFlat` in `Building`:

```ghost
    // Whether all of it lies on the ground, so that whoever is there is in front of it. An open gate
    // does.
    private get isFlat() { return this.isGate and !this.isShut; }
```

### Walls that join

A wall looks different depending on what is beside it: 16 ways again, and the same trick as with the ground. Each
neighbor counts 1, 2, 4 or 8, and the sum is the frame.

**`building.gs`**, in place of `frame` in `Building`:

```ghost
    // Which frame it is. Fences look at who is beside them.
    private get frame() {
        if (this.isGate) { return (this.open * 3).floor(); }
        if (!this.isFence) {
            let step = (this.age / RISING * FINISHED).floor();
            return step < FINISHED ? step : this.isBurning ? DAMAGED : FINISHED;
        }
        let joins = [[1, 0], [0, 1], [-1, 0], [0, -1]].map(([across, down]) => {
            return world.buildings[this.cell + world.cell(across, down)]?.kind == this.kind;
        });
        let [right, below, left, above] = joins;
        return (right ? 1 : 0) + (below ? 2 : 0) + (left ? 4 : 0) + (above ? 8 : 0);
    }
```

**`unit.gs`**, at the end of `Unit`:

```ghost
    // Sandbags stop half of what is shot at a soldier behind them.
    hurt(damage) {
        let isCovered = this.isSoldier and world.buildings[this.cell]?.kind == "sandbags";
        super.hurt(isCovered ? damage / 2 : damage);
    }
```

### Building a long one

Nobody wants to place forty pieces of a wall. So a new piece goes on by itself to the last one, if that is in a straight
line and not too far away, and the next piece is ordered right after it. You click on the corners, and the wall is
there.

A gate is three cells wide, as a tank has to fit through. It may be placed over your own wall and takes the place of
those three pieces, and `fit` turns it by itself if the wall goes up and down. Where there is no wall, R turns it.

**`side.gs`**, below the imports:

```ghost
// How far apart two pieces of a wall can be for the gap between them to be filled.
const GAP = 6;
```

**`side.gs`**, in place of `canPlace` in `Side`:

```ghost
    // Whether a cell is a piece of its own wall, which makes room for a gate.
    isWall(cell) {
        let building = world.buildings[cell];
        return building?.kind == "wall" and building.side == this;
    }

    // Whether a building can stand there: on free ground, near another one of this side, and
    // with nothing in front of a door.
    canPlace(kind, cell) {
        let cells = footprint(kind, cell);
        let { isGate = false } = BUILDINGS[kind];
        let isGood = (it) => this.canBuildOn(it) or (isGate and this.isWall(it));
        if (cells == null or !cells.every(isGood)) { return false; }
        let exit = exitOf(kind, cell);
        if (exit != null and !world.isOpen(exit)) { return false; }
        if (this.buildings.some((it) => it.exit != null and cells.contains(it.exit))) { return false; }
        // Every cell counts, so that it can be as far away on one side as on the other.
        let isNear = (cell, other) => world.steps(other.nearestCell(cell), cell) <= NEARBY;
        return this.buildings.some((other) => cells.some((it) => isNear(it, other)));
    }
```

**`building.gs`**, at the end of `Building`:

```ghost
    // Takes it away without a bang, to make room for something else.
    remove() {
        this.isDead = true;
        world.fill(this.cells, null);
    }
```

**`side.gs`**, in place of `place` in `Side`:

```ghost
    place(kind, cell) {
        for (let it in this.gapsTo(kind, cell)) {
            let { cost } = BUILDINGS[kind];
            if (this.credits < cost) { break; }
            this.credits -= cost;
            this.addBuilding(kind, it);
        }
        for (let it in footprint(kind, cell)) { world.buildings[it]?.remove(); }
        this.addBuilding(kind, cell);
        this.lines.building.next();
    }

    // A wall goes on by itself to the next piece of the same kind in a straight line.
    gapsTo(kind, cell) {
        let cells = [];
        if (kind != "wall" and kind != "sandbags") { return cells; }
        for (let [across, down] in [[1, 0], [0, 1], [-1, 0], [0, -1]]) {
            let gap = [];
            for (let step in 1..GAP) {
                let column = world.column(cell) + across * step;
                let row = world.row(cell) + down * step;
                if (!world.has(column, row)) { break; }
                let next = world.cell(column, row);
                let other = world.buildings[next];
                if (other?.kind == kind and other.side == this) {
                    cells = cells.concat(gap);
                    break;
                }
                if (!this.canPlace(kind, next)) { break; }
                gap.push(next);
            }
        }
        return cells;
    }
```

**`pointer.gs`**, in place of `build` in `Pointer`:

```ghost
    // Turns a gate that is about to be placed, for a wall that goes the other way.
    turn() { this.placing = BUILDINGS[this.placing]?.turned ?? this.placing; }

    // A gate over a wall turns by itself, so that it fits in.
    private fit(x, y) {
        let cell = world.cellAt(x, y);
        if (!(BUILDINGS[this.placing].isGate ?? false) or cell == null) { return; }
        let isWall = (across, down) => this.side.isWall(cell + world.cell(across, down));
        let isAcross = isWall(-1, 0) or isWall(1, 0);
        let isDown = isWall(0, -1) or isWall(0, 1);
        if (isAcross != isDown) { this.placing = isDown ? "gateDown" : "gate"; }
    }

    private build(x, y) {
        this.fit(x, y);
        let cell = this.corner(x, y);
        let { isReady } = this.side.lines.building;
        if (!isReady or cell == null or !this.side.canPlace(this.placing, cell)) { return; }
        this.side.place(this.placing, cell);
        play("click");
        // Nobody wants just one piece of a wall, so the next one is ordered already.
        let { isFence = false, isGate = false } = BUILDINGS[this.placing];
        if (isFence and !isGate) {
            this.side.order(this.placing);
        } else {
            this.placing = null;
        }
    }
```

**`pointer.gs`**, in place of `drawPlacing` in `Pointer`:

```ghost
    // The building under the mouse, on cells that are green if it can stand there.
    private drawPlacing() {
        this.drawGrid();
        this.fit(...camera.toWorld(mouse.x, mouse.y));
        let cell = this.corner(...camera.toWorld(mouse.x, mouse.y));
        let cells = cell == null ? null : footprint(this.placing, cell);
        if (cells == null) { return; }
        let canPlace = this.side.canPlace(this.placing, cell);
        if (canPlace) { cells = cells.concat(this.side.gapsTo(this.placing, cell)); }
        for (let it in cells) {
            let [x, y] = world.middle(it);
            // Yellow is good ground that is too far away.
            let tint = canPlace ? color.green : this.side.canBuildOn(it) ? color.yellow : color.red;
            canvas.setColor(tint.withAlpha(0.45));
            canvas.filledRectangle(x - TILE / 2, y - TILE / 2, TILE - 1, TILE - 1);
        }
        let [columns, rows] = BUILDINGS[this.placing].size;
        let x = (world.column(cell) + columns / 2) * TILE;
        let y = (world.row(cell) + rows / 2) * TILE;
        canvas.setColor(255, 255, 255, 0.6);
        let isFence = BUILDINGS[this.placing].isFence ?? false;
        drawPicture(this.placing, x, y, this.side.index, 0, isFence ? 0 : FINISHED);
        canvas.setColor(color.white);
    }
```

**`main.gs`**, in place of `keypressed`:

```ghost
function keypressed(key, isRepeat) {
    if (isRepeat) { return; }
    if (key == "F11") { window.toggleFullscreen(); }
    if (key == "R") { pointer.turn(); }
    if (key == "Escape") {
        pointer.placing = null;
        pointer.selected = [];
    }
    if ("123456789".contains(key)) { pointer.group(key); }
}
```

![A wall with a gate, sandbags and a guard tower](rts/9.png)

The enemy ignores walls as long as there is something better to shoot at. That was in `nearestEnemy` all along: first
what moves, then what shoots, then buildings, and fences last. If you leave no way in, though, they come as near as they
can, and then the wall is the only thing left.

## 10. Clouds and the radar

At the beginning the island lies under clouds, and whoever goes somewhere lifts them in a circle around themselves. What
was seen once stays seen, as in the first of these games.

**`world.gs`**, at the end of `World`:

```ghost
    // Lifts the clouds in a circle around a cell.
    reveal(cell, sight) {
        for (let down in -sight..sight) {
            for (let across in -sight..sight) {
                let column = this.column(cell) + across;
                let row = this.row(cell) + down;
                let isNear = across * across + down * down <= sight * sight + 1;
                if (isNear and this.has(column, row)) { this.seen[this.cell(column, row)] = true; }
            }
        }
    }
```

Units and buildings have called `side.sees` all along, each time they entered a cell. Now it does something:

**`side.gs`**, in place of `sees` in `Side`:

```ghost
    // Only for the player are there clouds to lift.
    sees(cell, sight) {
        if (this.isPlayer) { world.reveal(cell, sight); }
    }
```

**`side.gs`**, in place of `canBuildOn` in `Side`:

```ghost
    canBuildOn(cell) {
        return world.isFree(cell) and world.ore[cell] == 0 and (world.seen[cell] or !this.isPlayer);
    }
```

The clouds are one more kind of ground, with the same corners as a hill. Below them is a second row of tiles for their
shadow.

**`ground.gs`**, below the imports:

```ghost
const CLOUD = { at: [0, 320], size: [16, 16], before: [0, 0] };
const SHADOW = { at: [0, 336], size: [16, 16], before: [0, -6] };
```

**`ground.gs`**, at the end of `Ground`:

```ghost
    // What nobody has seen yet is under clouds.
    drawClouds(camera) {
        for (let kind in [SHADOW, CLOUD]) {
            camera.eachCorner((column, row) => {
                this.drawCorner(kind, column, row, (cell) => !world.seen[cell]);
            });
        }
    }
```

They are drawn over the whole world, so they hide everything without anything else having to know of them. Two leaks are
left. It must not be possible to find the enemy by clicking around in the clouds, or by the health of a building under
the mouse:

**`pointer.gs`**, in place of `enemyAt` in `Pointer`:

```ghost
    private enemyAt(x, y) {
        let cell = world.cellAt(x, y);
        if (!world.seen[cell]) { return null; }
        let unit = this.unitAt(x, y, this.side.enemy);
        if (unit != null) { return unit; }
        let building = world.buildings[cell];
        return building?.side == this.side.enemy ? building : null;
    }
```

**`pointer.gs`**, in place of `draw` in `Pointer`:

```ghost
    // This is drawn in the world.
    draw() {
        for (let unit in this.selected) { unit.drawSelection(); }
        if (mouse.x < VIEW.width) {
            let cell = world.cellAt(...camera.toWorld(mouse.x, mouse.y));
            if (cell != null and world.seen[cell]) { world.buildings[cell]?.drawSelection(); }
        }
        if (this.start != null) {
            canvas.setColor(color.white);
            canvas.rectangle(...this.box());
        }
        if (this.placing != null and mouse.x < VIEW.width) { this.drawPlacing(); }
    }
```

### The radar

The radar is a second `Target`, with one pixel for each cell. A cell is painted when it is seen for the first time, and
again when its ore is gone, so there is hardly ever anything to do. Only the dots for units and buildings are drawn in
every frame.

**`sidebar.gs`**, with the imports:

```ghost
import { Target } from "lumen:canvas";
import { drawIcon, TILE } from "./art";
import { camera, VIEW } from "./camera";
import { world } from "./world";
```

**`sidebar.gs`**, below the imports:

```ghost
// What the radar shows: each kind of ground, ore, and the two sides.
const GROUND = {
    ".": color.hex("#63c74d"), ":": color.hex("#e4a672"), "#": color.hex("#3e8948"),
    "^": color.hex("#265c42"), "=": color.hex("#32dce8"), "~": color.hex("#0099db"),
};
const ORE = color.hex("#ffcb52");
const TINTS = [color.hex("#1e4fd5"), color.hex("#e23a43")];
const CLOUD = color.hex("#dcebf2");
const DARK = color.hex("#181425");

// Where the radar is on the screen.
const RADAR = { x: VIEW.width + 3, y: 3, width: 122, height: 91 };
```

**`sidebar.gs`**, at the top of `Sidebar`:

```ghost
    // One pixel for each cell. A cell is painted once it was seen, and again when its ore is gone.
    private radar = new Target(world.columns, world.rows);
    private painted = {};
    private untilRadar = 0;
    private scale = RADAR.width / world.columns;
```

**`sidebar.gs`**, in place of `constructor` in `Sidebar`:

```ghost
    constructor(private side, private pointer) {
        canvas.setTarget(this.radar);
        canvas.clear(CLOUD);
        canvas.setTarget();
    }
```

**`sidebar.gs`**, in place of `pressed` in `Sidebar`:

```ghost
    pressed(x, y, button) {
        if (y < RADAR.y + RADAR.height) {
            let cellsAcross = (x - RADAR.x) / this.scale;
            let cellsDown = (y - RADAR.y) / this.scale;
            this.pressedRadar(cellsAcross * TILE, cellsDown * TILE, button);
            return;
        }
        let kind = this.kindAt(x, y);
        if (kind != null and this.side.isOffered(kind)) { this.pressedButton(kind, button); }
    }

    // The left button looks at a place, and the right one sends somebody there.
    private pressedRadar(x, y, button) {
        if (button == "right") { this.pointer.command(x, y); } else { camera.lookAt(x, y); }
    }

    update(dt) {
        this.untilRadar -= dt;
        if (this.untilRadar > 0) { return; }
        this.untilRadar = 0.5;
        canvas.setTarget(this.radar);
        for (let cell, isSeen in world.seen) {
            if (!isSeen) { continue; }
            let kind = world.ore[cell] > 0 ? "o" : world.map[cell];
            if (this.painted[cell] == kind) { continue; }
            this.painted[cell] = kind;
            canvas.setColor(kind == "o" ? ORE : GROUND[kind] ?? GROUND["."]);
            canvas.filledRectangle(world.column(cell), world.row(cell), 1, 1);
        }
        canvas.setTarget();
        canvas.setColor(color.white);
    }

    // The radar needs power, like everything else.
    private drawRadar() {
        let { x, y, width, height } = RADAR;
        if (!this.side.hasPower) {
            canvas.setColor(DARK);
            canvas.filledRectangle(x, y, width, height);
            canvas.setColor(color.white);
            canvas.printf("No power", x, y + 36, width, "center");
            return;
        }
        this.radar.draw(x, y, 0, this.scale);
        for (let side in [this.side, this.side.enemy]) {
            canvas.setColor(TINTS[side.index]);
            for (let thing in side.buildings.concat(side.units)) {
                if (!world.seen[thing.cell]) { continue; }
                let [columns, rows] = thing.data.size ?? [1, 1];
                let left = x + world.column(thing.cell) * this.scale;
                let top = y + world.row(thing.cell) * this.scale;
                let width = math.max(2, columns * this.scale);
                canvas.filledRectangle(left, top, width, math.max(2, rows * this.scale));
            }
        }
        canvas.setColor(color.white);
        let small = this.scale / TILE;
        let left = x + (camera.x * small).round() + 0.5;
        let top = y + (camera.y * small).round() + 0.5;
        canvas.rectangle(left, top, camera.width * small - 1, camera.height * small - 1);
    }
```

**`sidebar.gs`**, in place of `draw` in `Sidebar`:

```ghost
    draw() {
        this.drawRadar();
        panel.draw(VIEW.width, 0);
        canvas.setColor(color.hex("#ffcb52"));
        canvas.printf(this.side.credits.round(), VIEW.width, 98, 118, "right");
        this.drawPower();
        for (let column, kinds in COLUMNS) {
            for (let row, kind in kinds) { this.drawButton(kind, LEFT + column * WIDTH, FIRST + row * HEIGHT); }
        }
        this.drawHint();
    }
```

**`main.gs`**, in place of `update`:

```ghost
function update(dt) {
    updateNews(dt);
    camera.update(dt);
    paths.left = 2;
    for (let side in sides) { side.update(dt); }
    effects.update(dt);
    ground.update();
    for (let side in sides) { side.bury(); }
    pointer.update();
    sidebar.update(dt);
}
```

**`main.gs`**, in place of `draw`:

```ghost
function draw() {
    camera.begin();
    ground.draw();
    drawOre();
    effects.drawLow();
    drawThings();
    effects.drawHigh();
    ground.drawClouds(camera);
    pointer.draw();
    camera.end();

    sidebar.draw();
    drawNews();
}
```

![The island under its clouds, and the radar](rts/10.png)

A click on the radar takes you there, and one with the right button sends whoever is selected. Like everything else, it
needs power.

## 11. The other side

Your opponent thinks once a second, and does three things: build, train, attack. It uses the methods of `Side` that your
clicks use. It pays the same prices, needs the same power, and loses its income if you destroy its harvesters.

It cheats in one way only: it knows where you are.

**`side.gs`**, at the end of `Side`:

```ghost
    count(kind) { return this.buildings.concat(this.units).filter((it) => it.kind == kind).length(); }

    // Walls alone are no base.
    get isBeaten() { return this.buildings.every((it) => it.isFence); }
```

**`commander.gs`** is new:

```ghost
// The computer. It looks at its side once a second, and does what a player could do: it
// orders, places and sends. It gets nothing for free.

import "ghost:math";
import "ghost:random";
import { BUILDINGS } from "./data";
import { world } from "./world";

// What it builds, in this order. Whatever is destroyed is built again.
const PLAN = [
    "power", "refinery", "barracks", "tower", "factory", "power", "turret", "refinery", "tower",
    "power", "turret", "tower", "turret",
];

export class Commander {
    private untilThought = 0;

    // How long it is until the next attack, and how many have to be there for it.
    private untilWave = 180;
    private wave = 6;

    constructor(private side) {}

    update(dt) {
        this.untilThought -= dt;
        this.untilWave -= dt;
        if (this.untilThought > 0 or this.side.isBeaten or this.side.enemy.isBeaten) { return; }
        this.untilThought = 1;
        this.build();
        this.train();
        this.attack();
    }

    private build() {
        let line = this.side.lines.building;
        if (line.isReady) {
            let cell = this.findPlace(line.kind);
            if (cell != null) { this.side.place(line.kind, cell); }
        } else if (line.kind == null) {
            let kind = this.nextInPlan();
            if (kind != null) { this.side.order(kind); }
        }
    }

    // The first building of the plan that it doesn't have.
    private nextInPlan() {
        let left = {};
        for (let kind in PLAN) {
            left[kind] = (left[kind] ?? this.side.count(kind)) - 1;
            if (left[kind] < 0 and this.side.isOffered(kind)) { return kind; }
        }
        return null;
    }

    // A place near one of its buildings, with room to drive around it. Buildings are high, and hide
    // what is right behind them, so there is more room above and below than on the sides. If it finds
    // none this time, it tries again in a second.
    private findPlace(kind) {
        let { buildings } = this.side;
        for (let _ in 1..100) {
            let near = buildings[random.integer(0, buildings.length() - 1)];
            let column = world.column(near.cell) + random.integer(-10, 10);
            let row = world.row(near.cell) + random.integer(-10, 10);
            if (!this.hasRoom(kind, column, row)) { continue; }
            let cell = world.cell(column, row);
            if (this.side.canPlace(kind, cell)) { return cell; }
        }
        return null;
    }

    private hasRoom(kind, column, row) {
        let [columns, rows] = BUILDINGS[kind].size;
        for (let y in row - 3..row + rows + 2) {
            for (let x in column - 2..column + columns + 1) {
                if (!world.has(x, y) or !world.isOpen(world.cell(x, y))) { return false; }
            }
        }
        return true;
    }

    private train() {
        let { soldier, vehicle } = this.side.lines;
        if (vehicle.kind == null) {
            let isPoor = this.side.count("harvester") < 3;
            this.side.order(isPoor ? "harvester" : random.integer(1, 3) == 1 ? "buggy" : "tank");
        }
        // The buildings should not have to wait for the soldiers.
        if (soldier.kind == null and this.side.credits > 400) {
            this.side.order(random.integer(1, 3) == 1 ? "rocket" : "rifle");
        }
    }

    // Once it is time and enough of them stand around, they go. The next wave is a larger one.
    private attack() {
        let idle = this.side.units.filter((it) => {
            return it.data.weapon != null and it.goal == null and it.foe == null;
        });
        let home = idle.filter((it) => !it.isHunting);
        // Whoever can't afford a full wave goes with what there is after another minute.
        let isEnough = home.length() >= this.wave or this.untilWave < -60;
        if (this.untilWave <= 0 and isEnough and !home.isEmpty()) {
            this.untilWave = 60;
            this.wave = math.min(this.wave + 2, 24);
            for (let unit in home) { this.hunt(unit); }
        }
        // Those who are out already look for the next building.
        for (let unit in idle) {
            if (unit.isHunting) { this.hunt(unit); }
        }
    }

    private hunt(unit) {
        let steps = (it) => world.steps(unit.cell, it.nearestCell(unit.cell));
        let buildings = this.side.enemy.buildings.filter((it) => !it.isFence);
        let nearest = buildings.sort((a, b) => steps(a) - steps(b)).first();
        if (nearest != null) { unit.moveTo(nearest.nearestCell(unit.cell), true); }
    }
}
```

The plan is a list, and the computer always builds the first thing on it that it doesn't have. So there is no need to
say what happens when you destroy its power plant: the plant is missing again, and gets built.

### Winning and losing

A side with nothing left but walls has lost.

**`main.gs`**, with the imports:

```ghost
import { Commander } from "./commander";
```

**`main.gs`**, below the imports:

```ghost
let commander;
```

**`main.gs`**, in place of `begin`:

```ghost
function begin() {
    world.load("resources/level.txt");
    ground.paint();
    plantTrees();
    effects.clear();
    sides = [new Side(0, true), new Side(1, false)];
    sides[0].enemy = sides[1];
    sides[1].enemy = sides[0];
    for (let index, side in sides) {
        let start = world.starts[index];
        side.addBuilding("yard", start).finish();
        for (let cell in world.freeCells(start + world.columns * 6, 3)) { side.addUnit("rifle", cell); }
    }
    commander = new Commander(sides[1]);
    pointer = new Pointer(sides[0]);
    sidebar = new Sidebar(sides[0], pointer);
    camera.lookAt(...world.middle(world.starts[0]));
    tell("Build a power plant");
}
```

**`main.gs`**, in place of `update`:

```ghost
function isOver() { return sides.some((it) => it.isBeaten); }

function update(dt) {
    updateNews(dt);
    camera.update(dt);
    if (!isOver()) {
        paths.left = 2;
        for (let side in sides) { side.update(dt); }
        commander.update(dt);
    }
    effects.update(dt);
    ground.update();
    for (let side in sides) { side.bury(); }
    pointer.update();
    sidebar.update(dt);
}
```

The effects go on when it is over, so that the last building still blows up while everybody else stands still.

**`main.gs`**, in place of `draw`:

```ghost
function draw() {
    camera.begin();
    ground.draw();
    drawOre();
    effects.drawLow();
    drawThings();
    effects.drawHigh();
    ground.drawClouds(camera);
    pointer.draw();
    camera.end();

    sidebar.draw();
    drawNews();
    if (isOver()) { drawEnd(); }
}

function drawEnd() {
    canvas.setColor(24, 20, 37, 0.75);
    canvas.filledRectangle(0, 140, VIEW.width, 64);
    canvas.setColor(color.white);
    let words = sides[0].isBeaten ? "Your base is gone" : "Mission accomplished";
    canvas.printf(words, 0, 152, VIEW.width, "center");
    canvas.printf("Press R to play again", 0, 172, VIEW.width, "center");
}
```

**`main.gs`**, in place of `mousepressed`:

```ghost
function mousepressed(x, y, button, clicks) {
    if (isOver()) { return; }
    if (x < VIEW.width) {
        pointer.pressed(...camera.toWorld(x, y), button, clicks);
    } else {
        sidebar.pressed(x, y, button);
    }
}
```

**`main.gs`**, in place of `keypressed`:

```ghost
function keypressed(key, isRepeat) {
    if (isRepeat) { return; }
    if (key == "F11") { window.toggleFullscreen(); }
    if (key == "R") {
        if (isOver()) { begin(); } else { pointer.turn(); }
    }
    if (key == "Escape") {
        pointer.placing = null;
        pointer.selected = [];
    }
    if ("123456789".contains(key)) { pointer.group(key); }
}
```

`begin()` makes everything anew, which is why playing again is a single line.

![Mission accomplished](rts/11.png)

The first attack comes after three minutes. Have a turret or two and a piece of wall by then.

That is a complete game. Play it a few times before you go on.

**Try it:** `untilWave`, `wave` and `PLAN` decide how hard the game is. Turn them into a choice between easy and hard.

## 12. Hand it to somebody

One command puts the game and Lumen into a single program, for the system that you run it on:

```bash
lumen build . -o dust-and-ore
```

Whoever gets it needs nothing else. Delete `viewer.gs` and `parade.gs` first, or leave them, as they do no harm.

### Where to go from here

Roughly from easy to hard:

- **Sell and repair.** Select a building, and give back half of its cost, or trade money for health.
- **A place to gather.** Let a click with the right button say where new units go when they leave the factory.
- **Ore that grows.** Every few seconds, let a cell with ore spread to a free one beside it.
- **Tanks that crush sandbags.** Let them through in `lets`, and hurt what they drive over.
- **Fog.** Let what nobody sees *now* be half dark, with its units hidden. You need a second list like `seen` that is
  emptied and filled again a few times a second.
- **A computer that builds walls.** `gapsTo` does most of the work: it only has to pick the corners.
- **Bridges.** A path over `=`. One more character in the map, and one more look at `BLOCKED`.
- **Missions.** More `level.txt` files, and a condition of its own for each: hold out for ten minutes, destroy the
  refinery, bring a harvester home.
- **Two players.** The rules are in `Side` and the computer only calls its methods, so a second player can take its
  place.

### What to remember of it

- **One number for each cell** makes maps, paths and units simple.
- **One unit on each cell, taken before it moves there,** means that nobody ever has to be pushed apart.
- **Angles that turn a bit in each frame,** and never jump, are what gives a vehicle its weight.
- **Tiles where four cells meet** find their own corners, for hills, paths and clouds.
- **Rules in one place, for everybody.** The player's clicks and the computer's plans call the same methods.
- **Ask what is true now** instead of keeping a list of steps. The harvester, the computer's plan and the sidebar all
  work that way, and all of them get over surprises.

### Credits

The terrain is from [Sunnyside World](https://danieldiggle.itch.io/sunnyside) by Daniel Diggle. It is used here for a
tutorial, so go to that page for the pack itself and for what the artist allows. The vehicles, buildings, panel and
sounds in `examples/70_rts/resources` were made for this tutorial and are part of Lumen.

The soldiers are drawn over [Small 8-direction Characters](https://axulart.itch.io/small-8-direction-characters) by
AxulArt, which is under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). They were changed: they have
uniforms, helmets and weapons, and more poses.
