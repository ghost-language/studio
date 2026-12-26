// Buildings: they fill cells, some have a door that units come out of, and some shoot.

import "ghost:math";
import "ghost:random";
import "lumen:canvas";
import "lumen:color";
import { Sprite } from "lumen:image";
import { drawAt, TILE } from "./art";
import { camera } from "./camera";
import { BUILDINGS } from "./data";
import { exitOf, footprint, planOf } from "./plan";
import { Thing } from "./thing";
import { world } from "./world";
import { effects } from "./effects";
import { ground } from "./ground";

const flame = new Sprite("resources/effects/flame.sprite");

export class Building extends Thing {
    isBuilding = true;
    isSoldier = false;
    cells;
    readonly plan;

    // Whether it is still going up. That takes as long as its animation does.
    private isRising = true;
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
        let { columns, rows } = planOf(kind);
        this.plan = planOf(kind);
        this.cells = footprint(kind, cell);
        world.fill(this.cells, this);
        for (let it in this.cells) { side.sees(it, this.data.sight); }
        this.x = (world.column(cell) + columns / 2) * TILE;
        this.y = (world.row(cell) + rows / 2) * TILE;
        this.exit = exitOf(kind, cell);
        if (this.isFence) { this.isRising = false; } else { this.setSlabs("Slab"); }
        this.sprite?.play(this.isGate ? "open" : "build", "once");
        if (this.data.tiles != null) { this.setWall(this.data.tiles[side.index]); }
    }

    private setWall(name) {
        world.map.setAutoTile("Walls", world.column(this.cell), world.row(this.cell), name);
    }

    // The slabs that it stands on, and walls, are tiles. The map picks those that fit together.
    private setSlabs(name) {
        for (let it in this.cells) { world.map.setAutoTile("Slabs", world.column(it), world.row(it), name); }
    }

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
        let { columns, rows } = this.plan;
        let left = world.column(this.cell);
        let top = world.row(this.cell);
        let column = world.column(cell).clamp(left, left + columns - 1);
        let row = world.row(cell).clamp(top, top + rows - 1);
        return world.cell(column, row);
    }

    // Where it touches the ground at the front.
    get front() { return this.y + this.plan.rows * TILE / 2; }

    // For what is there from the start, and doesn't have to be built first.
    finish() { this.isRising = false; }

    get isFence() { return this.data.isFence ?? false; }

    update(dt) {
        this.age += dt;
        if (this.isRising) {
            this.sprite.update(dt);
            this.isRising = !this.sprite.isFinished();
        }
        if (!this.isRising and (this.side.hasPower or this.data.power == 0)) { this.fight(dt); }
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
        this.clear();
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

    // Takes it away without a bang, to make room for something else.
    remove() {
        this.isDead = true;
        this.clear();
    }

    private clear() {
        world.fill(this.cells, null);
        if (this.data.tiles != null) { this.setWall(null); } else if (!this.isFence) { this.setSlabs(null); }
    }

    // Opens its door or gate for a moment, and answers whether it is all the way open by now.
    opens() {
        this.untilShut = 0.4;
        return this.open >= 1;
    }

    // Where the door is on the ground, and a place behind it where a vehicle is out of sight.
    private get doorway() { return [world.middle(this.exit)[0], this.y + this.plan.door.y]; }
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
        if (this.guest.isDead or (this.isLeaving and this.guest.y > this.y + this.plan.door.y + 12)) {
            this.guest.home = null;
            this.guest = null;
        }
    }

    private get isBurning() { return this.share < 0.5 and !this.isRising; }

    // Whether all of it lies on the ground, so that whoever is there is in front of it. An open gate
    // does.
    private get isFlat() { return this.isGate and !this.isShut; }

    // Shows the picture that it needs now. A gate is as far into its animation as it is open.
    private drawSelf() {
        if (this.isGate) {
            this.sprite.seek(this.open * this.sprite.getLength());
        } else if (!this.isRising) {
            this.sprite.play(this.isBurning ? "damaged" : "stand");
        }
        drawAt(this.sprite, this.x, this.y);
    }

    drawGround() {
        if (this.isFlat) { this.drawSelf(); }
    }

    draw() {
        // The map draws the walls.
        if (this.isFlat or this.sprite == null) { return; }
        let hasDoor = this.plan.door != null and !this.isRising;
        if (hasDoor) { this.drawInside(); }
        this.drawSelf();
        // What is out of the door already is in front of the building.
        if (hasDoor and this.guest != null) {
            camera.onlyBelow(this.y + this.plan.door.y);
            this.guest.drawSelf();
            camera.onlyBelow(0);
        }
        if (this.turret != null and !this.isRising) { this.drawTurret(); }
        if (this.isBurning) { this.drawFires(); }
    }

    private drawFires() {
        for (let index, [x, y] in this.plan.fires) {
            flame.seek(this.age + index * 0.2);
            drawAt(flame, this.x + x, this.y + y);
        }
        effects.smoke(this, 24);
    }

    // The picture of the building has a hole where its door is. Behind that is the dark, then
    // whoever comes out, and then the shutter, which slides up.
    private drawInside() {
        let { width, height } = this.plan.door;
        let [x, y] = this.doorway;
        canvas.setColor(38, 28, 44);
        canvas.filledRectangle(x - width / 2, y - height, width, height);
        canvas.setColor(color.white);
        if (this.guest != null) { this.guest.drawSelf(); }
        this.sprite.play("door");
        drawAt(this.sprite, this.x, this.y - (this.open * height).round());
    }

    drawSelection() { this.drawHealth(this.plan.columns * TILE - 4, this.y - this.plan.height - 5); }

    // Lets a unit in that stands in front of it.
    admit(unit) {
        this.guest = unit;
        this.isLeaving = false;
        unit.home = this;
        unit.lane = [this.inside];
    }
}
