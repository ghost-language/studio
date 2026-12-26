// Buildings: they fill cells, some have a door that units come out of, and some shoot.

import "ghost:math";
import "lumen:canvas";
import "lumen:color";
import { DAMAGED, drawPad, drawPicture, FINISHED, heightOf, TILE } from "./art";
import { camera } from "./camera";
import { BUILDINGS } from "./data";
import { Thing } from "./thing";
import { world } from "./world";
import "ghost:random";
import { effects } from "./effects";
import { ground } from "./ground";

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

    get isShut() { return this.isGate and this.open < 1; }

    // Whether a unit gets through: everybody of its own side through a gate, and soldiers over
    // sandbags.
    lets(unit) {
        if (this.isGate) { return unit.side == this.side; }
        return this.kind == "sandbags" and unit.isSoldier;
    }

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

    private get isBurning() { return this.share < 0.5 and this.age >= RISING; }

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

    // Whether all of it lies on the ground, so that whoever is there is in front of it. An open gate
    // does.
    private get isFlat() { return this.isGate and !this.isShut; }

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
        if (this.isBurning and !this.isFence) { this.drawFires(); }
    }

    private drawFires() {
        for (let index, [x, y] in this.data.fires ?? []) {
            drawPicture("flame", this.x + x, this.y + y, 0, 0, (this.age * 8 + index * 2).floor() % 4);
        }
        effects.smoke(this, 24);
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

    // Lets a unit in that stands in front of it.
    admit(unit) {
        this.guest = unit;
        this.isLeaving = false;
        unit.home = this;
        unit.lane = [this.inside];
    }

    // Takes it away without a bang, to make room for something else.
    remove() {
        this.isDead = true;
        world.fill(this.cells, null);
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
