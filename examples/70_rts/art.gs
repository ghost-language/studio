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
