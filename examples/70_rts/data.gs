// What everything costs, needs and can do. To change the balance, change this file.

// `versus` is how much of the damage gets through to each sort of armor. `barrel` is how far
// the end of the barrel is from the middle, `up` how high it is, `kick` how far a shot pushes it
// back, and `turn` how fast it can be aimed, in radians a second.
const RIFLE = {
    range: 6, damage: 6, reload: 0.6, shot: "bullet", speed: 340, barrel: 11, up: 4, kick: 0, turn: 14,
    versus: { soldier: 1, vehicle: 0.3, building: 0.25 },
};
const ROCKET = {
    range: 8, damage: 24, reload: 1.8, shot: "missile", speed: 180, barrel: 9, up: 6, kick: 0, turn: 14,
    versus: { soldier: 0.3, vehicle: 1, building: 0.8 },
};
const MACHINE_GUN = {
    range: 6.5, damage: 7, reload: 0.35, shot: "bullet", speed: 380, barrel: 17, up: 23, kick: 1, turn: 9,
    versus: { soldier: 1, vehicle: 0.4, building: 0.2 },
};
const CANNON = {
    range: 8, damage: 28, reload: 1.5, shot: "shell", speed: 300, barrel: 32, up: 20, kick: 2, turn: 4,
    versus: { soldier: 0.4, vehicle: 1, building: 1 },
};
const TWIN_CANNON = {
    range: 8, damage: 28, reload: 1.5, shot: "shell", speed: 300, barrel: 24, up: 12, kick: 2, turn: 4,
    versus: { soldier: 0.4, vehicle: 1, building: 1 },
};
const LOOKOUT_GUN = {
    range: 9, damage: 7, reload: 0.3, shot: "bullet", speed: 380, barrel: 11, up: 35, kick: 0, turn: 9,
    versus: { soldier: 1, vehicle: 0.35, building: 0.2 },
};

// `power` is what a building makes, or takes if it is below zero. `size`, `sight` and `range`
// are in cells. `turret` is the picture of what turns on top. Units come out of the `door`
// into the cell below the column that it names. `y` is where its sill is, below the middle of the
// building. `fires` are the places where it burns once it is badly damaged.
export const BUILDINGS = {
    yard: {
        name: "Construction Yard", size: [6, 3], cost: 0, health: 1200, power: 20, sight: 15,
        fires: [[4, -7], [36, 20]],
    },
    power: {
        name: "Power Plant", size: [4, 3], cost: 300, health: 400, power: 100, sight: 9,
        needs: ["yard"], fires: [[-21, -7], [11, -9]],
    },
    refinery: {
        name: "Refinery", size: [6, 3], cost: 1200, health: 700, power: -40, sight: 10,
        needs: ["yard", "power"], door: { column: 1, y: 19, width: 36, height: 33 },
        fires: [[-21, -25], [36, 9]],
    },
    barracks: {
        name: "Barracks", size: [4, 3], cost: 300, health: 500, power: -20, sight: 10,
        needs: ["yard", "power"], door: { column: 1, y: 19, width: 14, height: 20 },
        fires: [[-11, -17], [2, -4]],
    },
    factory: {
        name: "War Factory", size: [6, 3], cost: 1000, health: 800, power: -40, sight: 10,
        needs: ["yard", "refinery"], door: { column: 2, y: 19, width: 42, height: 33 },
        fires: [[-7, -33], [35, -11]],
    },
    turret: {
        name: "Gun Turret", size: [2, 2], cost: 400, health: 400, power: -20, sight: 12,
        needs: ["yard", "barracks"], weapon: TWIN_CANNON, turret: "gun",
    },
    sandbags: {
        name: "Sandbags", size: [1, 1], cost: 20, health: 120, power: 0, sight: 2,
        needs: ["yard", "barracks"], isFence: true,
    },
    wall: {
        name: "Stone Wall", size: [1, 1], cost: 60, health: 400, power: 0, sight: 2,
        needs: ["yard", "barracks"], isFence: true,
    },
    gate: {
        name: "Gate", size: [3, 1], cost: 150, health: 400, power: 0, sight: 3,
        needs: ["yard", "barracks"], isFence: true, isGate: true, turned: "gateDown",
    },
    // The same one for a wall that goes up and down.
    gateDown: {
        name: "Gate", size: [1, 3], cost: 150, health: 400, power: 0, sight: 3,
        needs: ["yard", "barracks"], isFence: true, isGate: true, turned: "gate",
    },
    tower: {
        name: "Guard Tower", size: [1, 1], cost: 250, health: 250, power: 0, sight: 14,
        needs: ["yard", "barracks"], weapon: LOOKOUT_GUN, turret: "gunner",
    },
};

// `speed` is in pixels a second and `turn` in radians a second. `needs` is the building that a
// unit comes out of. `tracks` is how far those of a vehicle are from its middle, and `mount` where
// its turret is, ahead of the middle.
export const UNITS = {
    rifle: {
        name: "Rifleman", needs: ["barracks"], cost: 100, health: 50, speed: 28, turn: 14,
        sight: 9, armor: "soldier", weapon: RIFLE,
    },
    rocket: {
        name: "Rocket Soldier", needs: ["barracks"], cost: 250, health: 45, speed: 24, turn: 14,
        sight: 10, armor: "soldier", weapon: ROCKET,
    },
    buggy: {
        name: "Buggy", needs: ["factory"], cost: 400, health: 120, speed: 72, turn: 8,
        sight: 13, armor: "vehicle", tracks: 12, weapon: MACHINE_GUN, turret: "buggyTurret", mount: -5,
    },
    tank: {
        name: "Tank", needs: ["factory"], cost: 700, health: 300, speed: 42, turn: 5,
        sight: 10, armor: "vehicle", tracks: 14, weapon: CANNON, turret: "tankTurret", mount: 0,
    },
    harvester: {
        name: "Harvester", needs: ["factory"], cost: 900, health: 400, speed: 42, turn: 5,
        sight: 8, armor: "vehicle", tracks: 14,
    },
};

export function dataOf(kind) { return BUILDINGS[kind] ?? UNITS[kind]; }

// How many credits of work are done in a second.
export const BUILD_SPEED = 80;
