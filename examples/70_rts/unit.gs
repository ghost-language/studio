// Soldiers and vehicles: how they get around, and what they do on their own.

import "ghost:math";
import "ghost:random";
import "lumen:canvas";
import "lumen:color";
import { ahead, drawAt, headingOf, TILE } from "./art";
import { UNITS } from "./data";
import { ground } from "./ground";
import { Thing, turned } from "./thing";
import { world } from "./world";
import { effects } from "./effects";
import { findPath } from "./path";

// How many paths may still be looked for in this frame. Of thirty tanks that are sent off
// together, the last leaves ten frames after the first, and nobody notices.
export const paths = { left: 0 };

export class Unit extends Thing {
    // Whether it stops to fight whoever it meets on its way.
    isHunting = false;

    isBuilding = false;
    isFence = false;

    // Whether it drives backwards.
    isBacking = false;

    // Places to go through before it goes to the middle of its cell, such as a door.
    lane = [];
    // The building that it is still inside of.
    home = null;

    // Where it is going, or `null`, and the cells on the way there with the next one last.
    goal = null;
    private path = null;
    private wait = 0;
    private tries = 0;

    // The cell that it is on, or on its way into. Nobody else can have that one.
    cell;

    // How far it has gone, which leaves tracks behind.
    private driven = 0;

    constructor(side, kind, cell) {
        super(side, kind, UNITS[kind]);
        this.cell = cell;
        let [x, y] = world.middle(cell);
        this.x = x;
        this.y = y;
        world.units[cell] = this;
        // Nobody is exactly as fast as the others, so that they don't march in step.
        this.sprite.setSpeed(random.random(0.9, 1.1));
        side.sees(cell, this.data.sight);
    }

    get isSoldier() { return this.data.armor == "soldier"; }

    // Where it touches the ground at the front.
    get front() { return this.y + (this.isSoldier ? 3 : 11); }

    nearestCell(cell) { return this.cell; }

    update(dt) {
        this.wait -= dt;
        // Nobody goes through a door that isn't open.
        if (this.home != null and !this.home.opens()) { return; }
        let isMoving = this.move(dt);
        let isShooting = this.act(dt, isMoving);
        this.show(isMoving ? "walk" : isShooting ? "shoot" : "idle", dt);
    }

    // Fights, or goes on to where it was sent. Answers whether it stands and shoots.
    private act(dt, isMoving) {
        // A turret can shoot on the way. Everybody else has to stand still for it.
        if (isMoving and (this.turret == null or this.home != null)) { return false; }
        if (this.target != null) { this.chase(); }
        let foe = this.fight(dt);
        if (isMoving) { return false; }
        let isStaying = this.goal == null or foe == this.target or (this.isHunting and !this.isCrowded());
        if (foe != null and isStaying) { return true; }
        if (this.wait > 0) { return false; }
        if (this.goal != null) { this.advance(); } else { this.idle(dt); }
        return false;
    }

    // Plays the animation for what it does. Vehicles only have one, which stops when they do.
    private show(pose, dt) {
        this.sprite.play(`${this.isSoldier ? pose : "drive"} ${headingOf(this.angle)}`);
        if (this.isSoldier or pose == "walk") { this.sprite.update(dt); }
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
        // Roads are faster than grass.
        let speed = this.data.speed * (world.isRoad(this.x, this.y) ? 1.3 : 1);
        let step = math.min(distance, speed * ahead * ahead * dt);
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

    // Those who are still inside are drawn by the building, behind its door.
    draw() {
        if (this.home == null) { this.drawSelf(); }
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

    die() {
        world.units[this.cell] = null;
        if (this.isSoldier) {
            this.sprite.play(`fall ${headingOf(this.angle)}`);
            effects.fall(this.sprite, this.x, this.y);
        } else {
            effects.blast(this.x, this.y);
            ground.scorch(this.x, this.y);
            effects.hear("blast", this);
        }
    }

    drawSelf() {
        drawAt(this.sprite, this.x, this.y);
        if (this.turret != null) { this.drawTurret(); }
        if (!this.isSoldier and this.share < 0.4) { effects.smoke(this, 18); }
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

    // What it does with nothing else to do. Harvesters have something.
    idle(dt) {}

    // Takes the next cell on the way, if nobody is on it.
    private advance() {
        if (this.path == null) {
            // Whoever tries again leaves one for somebody who hasn't got any yet.
            if (paths.left <= (this.tries > 0 ? 1 : 0)) { return; }
            paths.left--;
            this.path = findPath(this, this.goal, this.tries > 0);
        }
        if (this.path.isEmpty()) {
            this.arrive();
            return;
        }

        let next = this.path.last();
        let other = world.blocker(this, next);
        if (!world.isOpen(next, this) or (world.fits(this.cell, this) and !world.fits(next, this))) {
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
            if (!world.canPark(it, this)) { return false; }
            return !world.touches(this, it, unit, cell) and !world.touches(this, it, unit, unit.cell);
        });
        if (place != null) { this.moveTo(place); }
    }

    // Sandbags stop half of what is shot at a soldier behind them.
    hurt(damage) {
        let isCovered = this.isSoldier and world.buildings[this.cell]?.kind == "sandbags";
        super.hurt(isCovered ? damage / 2 : damage);
    }
}
