// The pictures. All of them are files from the pixel editor, which also say where the feet of
// a unit are, how large a building is, and where its door is.

import "ghost:math";
import { Sprite } from "lumen:image";

// How wide and high a cell of the map is.
export const TILE = 16;

// Each side has a folder with its own pictures.
const SIDES = ["blue", "red"];

// The names of the eight directions in the pictures: right, and on clockwise.
const HEADINGS = ["right", "down-right", "down", "down-left", "left", "up-left", "up", "up-right"];

// Everything is seen from halfway up, so what lies on the ground looks half as deep as it is wide.
const DEPTH = 0.5;

const icons = new Sprite("resources/icons.sprite");

// The picture of a unit or a building. Everybody gets their own, as each is at another step of it.
export function spriteOf(side, kind) { return new Sprite(`resources/${SIDES[side]}/${kind}.sprite`); }

// Which of the eight directions on the ground is the nearest to one on the screen, from 0 to 7.
// Angles are in radians: 0 is right, and a quarter of a turn further is down.
function turnOf(angle) {
    let onGround = math.atan2(math.sin(angle) / DEPTH, math.cos(angle));
    return ((onGround / math.tau * 8).round() + 8) % 8;
}

export function headingOf(angle) { return HEADINGS[turnOf(angle)]; }

// How far right and down something is that is so far ahead of whoever points there. A barrel
// ends where it does in the picture, so this has the same eight directions.
export function ahead(angle, distance) {
    let onGround = turnOf(angle) / 8 * math.tau;
    return [math.cos(onGround) * distance, math.sin(onGround) * distance * DEPTH];
}

// Draws a picture so that the middle of its slice `base` is at `x` and `y`. One without that
// slice is drawn around them.
export function drawAt(sprite, x, y) {
    let [width, height] = sprite.getDimensions();
    let base = sprite.getSlice("base") ?? { x: 0, y: 0, width, height };
    let left = (base.x + base.width / 2).floor();
    let top = (base.y + base.height / 2).floor();
    sprite.draw(x.round() - left, y.round() - top);
}

export function drawIcon(kind, x, y) {
    icons.play(kind);
    icons.draw(x, y);
}
