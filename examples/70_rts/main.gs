// A real-time strategy game in the manner of the classics: mine ore, build a base, and
// destroy the other one. docs/tutorials/rts.md says how it is made, step by step.

import "lumen:canvas";
import "lumen:mouse";
import "lumen:window";
import "lumen:color";
import "lumen:editor";
import { camera, VIEW } from "./camera";
import { world } from "./world";
import { ground } from "./ground";
import { Pointer } from "./pointer";
import { Side } from "./side";
import { effects } from "./effects";
import { paths } from "./unit";
import { beginMusic, drawNews, tell, updateNews } from "./news";
import { Sidebar } from "./sidebar";
import { Commander } from "./commander";
import { tuneUnits } from "./tuning";

// How fast everything goes.
let speed = 1;

let commander;

let sidebar;

let sides = [];
let pointer;

function load() {
    window.setTitle("Dust and Ore");
    window.setLogicalSize(640, 360);
    window.setPixelPerfect(true);
    window.setMode(1280, 720);
    window.setResizable(true);
    begin();
    beginMusic();
    editor.panel("Battle", tune);
    editor.panel("Units", tuneUnits);
}

// What Lumen Studio shows beside the game, to try things without playing up to them.
function tune(panel) {
    let us = sides[0];
    panel.number("Credits", us.credits.round(), (value) => { us.credits = value; });
    panel.slider("Speed", speed, 0, 4, (value) => { speed = value; });
    panel.show("Units", `${us.units.length()} against ${us.enemy.units.length()}`);
    panel.button("Attack Now", () => commander.hurry());
    panel.button("Reveal Map", () => world.reveal(world.cell(world.columns / 2, world.rows / 2), 90));
}

function begin() {
    world.load("resources/battlefield.map");
    ground.clear();
    effects.clear();
    sides = [new Side(0, true), new Side(1, false)];
    sides[0].enemy = sides[1];
    sides[1].enemy = sides[0];
    for (let index, side in sides) {
        let [start, rally] = world.startOf(["blue", "red"][index]);
        side.addBuilding("yard", start).finish();
        for (let cell in world.freeCells(rally, 3)) { side.addUnit("rifle", cell); }
    }
    commander = new Commander(sides[1]);
    pointer = new Pointer(sides[0]);
    sidebar = new Sidebar(sides[0], pointer);
    camera.lookAt(sides[0].buildings[0].x, sides[0].buildings[0].y);
    tell("Build a power plant");
}

function isOver() { return sides.some((it) => it.isBeaten); }

function update(dt) {
    updateNews(dt);
    camera.update(dt);
    dt *= speed;
    if (!isOver()) {
        paths.left = 2;
        for (let side in sides) { side.update(dt); }
        commander.update(dt);
    }
    effects.update(dt);
    ground.update();
    for (let side in sides) { side.bury(); }
    pointer.update();
    sidebar.update();
}

function draw() {
    camera.begin();
    world.map.drawSorted(things());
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

// What the map draws among its trees and walls. Whatever touches the ground further down is nearer, so
// it is drawn later and hides what is behind it. The ground comes first and what flies last.
function things() {
    let all = [{ y: -1, draw: drawGround }, { y: world.height * 2, draw: () => effects.drawHigh() }];
    for (let side in sides) {
        for (let it in side.buildings.concat(side.units)) {
            if (camera.shows(it.x, it.y, 90)) { all.push({ y: it.front, draw: () => it.draw() }); }
        }
    }
    return all;
}

function drawGround() {
    ground.draw();
    effects.drawLow();
    for (let side in sides) {
        for (let building in side.buildings) { building.drawGround(); }
    }
}

function mousemoved(x, y, byX, byY) { camera.hasMouse = true; }

function mousepressed(x, y, button, clicks) {
    if (isOver()) { return; }
    if (x < VIEW.width) {
        pointer.pressed(...camera.toWorld(x, y), button, clicks);
    } else {
        sidebar.pressed(x, y, button);
    }
}

function mousereleased(x, y, button) { pointer.released(button); }

function wheelmoved(x, y) {
    if (mouse.x < VIEW.width) { camera.turnWheel(y); }
}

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
