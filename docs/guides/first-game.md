# Your first game

Build a small game where you collect coins.

A Lumen game is a folder with a file called `main.gs`. Create one with *New Game…*, or make the folder yourself.

## Draw something

Lumen calls `draw()` once per frame. Start by drawing a circle:

```ghost
import "lumen:canvas";
import "lumen:color";

function draw() {
    canvas.setColor(color.yellow);
    canvas.filledCircle(100, 100, 16);
}
```

Press Play in the editor, or run `lumen --watch` in the game's folder. Keep the game running: each time you save, it picks up your changes.

## Move the player

Lumen calls `update()` before each `draw()` and passes the duration of the last frame in seconds. Update the state of the
game there, and store it in variables outside the functions:

```ghost
import "lumen:canvas";
import "lumen:color";
import "lumen:keyboard";

const SPEED = 180;

let x = 100;
let y = 100;

function update(dt) {
    if (keyboard.isDown("Left")) { x -= SPEED * dt; }
    if (keyboard.isDown("Right")) { x += SPEED * dt; }
    if (keyboard.isDown("Up")) { y -= SPEED * dt; }
    if (keyboard.isDown("Down")) { y += SPEED * dt; }
}

function draw() {
    canvas.setColor(color.yellow);
    canvas.filledCircle(x, y, 16);
}
```

**Always multiply speeds by `dt`.** The player then moves 180 pixels per second, no matter how fast the computer is.

## Add coins

Each coin is a map with a position, and all coins are stored in a list. When the player touches a coin, it moves to a new
random position and the score goes up:

```ghost
import "ghost:math";
import "ghost:random";
import "lumen:canvas";
import "lumen:color";
import "lumen:keyboard";
import "lumen:window";

const SPEED = 180;

let player = { x: 100, y: 100 };
let coins = [];
let score = 0;

function place(coin) {
    coin.x = random.integer(20, window.width - 20);
    coin.y = random.integer(20, window.height - 20);
}

function load() {
    for (let count in 1..5) {
        let coin = { x: 0, y: 0 };
        place(coin);
        coins.push(coin);
    }
}

function update(dt) {
    if (keyboard.isDown("Left")) { player.x -= SPEED * dt; }
    if (keyboard.isDown("Right")) { player.x += SPEED * dt; }
    if (keyboard.isDown("Up")) { player.y -= SPEED * dt; }
    if (keyboard.isDown("Down")) { player.y += SPEED * dt; }

    for (let coin in coins) {
        if (math.distance([player.x, player.y], [coin.x, coin.y]) < 24) {
            place(coin);
            score += 1;
        }
    }
}

function draw() {
    canvas.setColor(color.yellow);
    for (let coin in coins) { canvas.filledCircle(coin.x, coin.y, 8); }
    canvas.setColor(color.cyan);
    canvas.filledCircle(player.x, player.y, 16);
    canvas.setColor(color.white);
    canvas.print(`Coins: ${score}`, 20, 20);
}
```

Lumen calls `load()` once, before the first frame.

## Next steps

- Draw a character in the sprite editor and display it with a `Sprite`.
- Build a level in the map editor and load it with a `Tilemap`.
- Create a sound effect, load it with a `Source`, and play it when a coin is collected.
