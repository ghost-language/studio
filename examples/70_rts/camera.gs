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
