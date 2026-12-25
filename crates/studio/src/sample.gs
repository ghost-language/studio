import "lumen:canvas";
import "lumen:keyboard";
import { Sprite } from "lumen:image";

/// The player character.
class Player {
  x = 120;
  y = 80;
  speed = 90;
  sprite = new Sprite("resources/characters.png");

  update(village, delta) {
    let step = this.sped * delta;

    if (keyboard.isDown("left")) {
      this.walk(village, -step, 0);
    } else if (keyboard.isDown("right")) {
      this.walk(village, step, 0);
    } else {
      this.sprite.play("stand");
    }
  }

  /// Moves until something blocks the way.
  walk(village, dx, dy) {
    let moved = village.move(this.x, this.y, 12, 8, dx, dy);

    this.x = moved.x;
    this.y = moved.y;
    this.sprite.play(dx < 0 ? "left" : "right");
  }

  draw() {
    canvas.setColour(1, 1, 1);
    this.sprite.draw(this.x, this.y);
    canvas.print(`speed: ${this.speed}`, 8, 8);
  }
}

let player = new Player();
