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
