// The panel in Lumen Studio that changes the units while the game runs. What turns out to be good
// goes into data.gs by hand.

import { UNITS } from "./data";

let kind = "tank";

export function tuneUnits(panel) {
    panel.choice("Unit", kind, UNITS.keys(), (name) => { kind = name; });
    let data = UNITS[kind];
    panel.slider("Speed", data.speed, 10, 120, (value) => { data.speed = value; });
    panel.slider("Sight", data.sight, 4, 20, 1, (value) => { data.sight = value; });
    if (data.weapon == null) { return; }
    panel.slider("Damage", data.weapon.damage, 1, 80, (value) => { data.weapon.damage = value; });
    panel.slider("Range", data.weapon.range, 2, 14, (value) => { data.weapon.range = value; });
}
