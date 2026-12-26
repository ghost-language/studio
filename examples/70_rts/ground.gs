// What the battle leaves on the ground. The map has the ground itself, and this goes over it.

import "lumen:canvas";
import "lumen:color";
import { Target } from "lumen:canvas";
import { Sprite } from "lumen:image";
import { world } from "./world";
import { drawAt } from "./art";

const scorch = new Sprite("resources/effects/scorch.sprite");

class Ground {
    // One picture as large as the map. However much is in it, a frame only has to draw that.
    private picture = null;
    private marks = [];

    clear() {
        this.picture = new Target(world.width, world.height);
        this.marks = [];
    }

    // What drives over the grass wears it down, and what explodes burns it.
    mark(x, y, width, height) { this.marks.push([x, y, width, height]); }

    scorch(x, y) { this.marks.push([x, y]); }

    // All of it goes into the picture at once, as changing the target takes time.
    update() {
        if (this.marks.isEmpty()) { return; }
        canvas.setTarget(this.picture);
        for (let [x, y, width, height] in this.marks) {
            if (width == null) {
                scorch.seek((x + y).round() % 2 + 0.5);
                drawAt(scorch, x, y);
            } else {
                canvas.setColor(74, 47, 53, 0.06);
                canvas.filledRectangle(x - width / 2, y - height / 2, width, height);
                canvas.setColor(color.white);
            }
        }
        canvas.setTarget();
        this.marks = [];
    }

    draw() { this.picture.draw(0, 0); }
}

export const ground = new Ground();
