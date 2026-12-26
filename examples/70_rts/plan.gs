// What the picture of a building says about it: how many cells it covers, where its door is, and
// where it burns. All of that is drawn as slices in the pixel editor.

import { spriteOf, TILE } from "./art";
import { BUILDINGS } from "./data";
import { world } from "./world";

class Plan {
    // One picture that isn't of any building yet. It shows the finished one.
    sprite = null;

    columns = 1;
    rows = 1;

    // How far the picture goes up from the middle of its cells.
    height = 22;

    // `column` is the one in front of the door, and `y` how far its sill is below the middle.
    door = null;
    fires = [];

    constructor(kind) {
        // Walls are tiles, and one cell large.
        if (BUILDINGS[kind].tiles != null) { return; }
        this.sprite = spriteOf(0, kind);
        this.sprite.play((BUILDINGS[kind].isGate ?? false) ? "open" : "stand");
        let base = this.sprite.getSlice("base");
        let x = base.x + base.width / 2;
        let y = base.y + base.height / 2;
        this.columns = base.width / TILE;
        this.rows = base.height / TILE;
        this.height = y;
        for (let it in this.sprite.getSlices()) {
            let middle = it.x + it.width / 2;
            if (it.name == "door") {
                let column = ((middle - base.x) / TILE).floor();
                this.door = { column, y: it.y + it.height - y, width: it.width, height: it.height };
            } else if (it.name.startsWith("fire")) {
                this.fires.push([middle - x, it.y + it.height - y]);
            }
        }
    }
}

const plans = {};

export function planOf(kind) {
    if (!plans.has(kind)) { plans[kind] = new Plan(kind); }
    return plans[kind];
}

// The cells that a building would cover, or `null` if a part of it would be outside.
export function footprint(kind, cell) {
    let { columns, rows } = planOf(kind);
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
    let { door, rows } = planOf(kind);
    return door == null ? null : cell + world.cell(door.column, rows);
}
