// Shots, explosions, and all else that is only there for a moment.

import "ghost:math";
import "ghost:random";
import "lumen:canvas";
import "lumen:color";
import { Sprite } from "lumen:image";
import { ahead, drawAt } from "./art";
import { camera } from "./camera";
import { heat, play as playSound } from "./news";

function spriteOf(name) { return new Sprite(`resources/effects/${name}.sprite`); }

class Shot {
    x;
    y;
    private angle;
    private weapon;
    private flown = 0;
    private pictures;

    constructor(shooter, private target) {
        this.weapon = shooter.data.weapon;
        this.pictures = spriteOf(this.weapon.shot).getSheet();
        this.angle = shooter.aim;
        // It begins where the barrel ends.
        let [x, y] = shooter.mount;
        let [across, down] = ahead(this.angle, this.weapon.barrel);
        this.x = x + across;
        this.y = y + down - this.weapon.up;
    }

    // Answers whether it still flies.
    update(dt) {
        let x = this.target.x;
        let y = this.target.y - (this.target.isSoldier ? 7 : 12);
        let distance = math.distance(this.x, this.y, x, y);
        let step = this.weapon.speed * dt;
        if (distance <= step + 4) {
            let armor = this.target.isBuilding ? "building" : this.target.data.armor;
            this.target.hurt(this.weapon.damage * this.weapon.versus[armor]);
            if (this.weapon.damage > 10) { effects.blast(x, y, true); } else { effects.puff("dust", x, y); }
            return false;
        }
        this.angle = math.angle(this.x, this.y, x, y);
        this.x += math.cos(this.angle) * step;
        this.y += math.sin(this.angle) * step;
        let puffs = (this.flown / 9).floor();
        this.flown += step;
        if (this.weapon.shot == "missile" and (this.flown / 9).floor() > puffs) {
            effects.puff("smoke", this.x, this.y);
        }
        return true;
    }

    // The pictures of a missile go once around, beginning at the right. A shell only has one.
    draw() {
        let count = this.pictures.getCount();
        let turn = ((this.angle / math.tau * count).round() + count) % count;
        let [width, height] = this.pictures.getFrameDimensions();
        this.pictures.draw(turn, this.x.round() - (width / 2).floor(), this.y.round() - (height / 2).floor());
    }
}

class Effects {
    private shots = [];

    // What lies on the ground.
    private low = [];

    // What is above everything.
    private high = [];

    clear() {
        this.shots = [];
        this.low = [];
        this.high = [];
    }

    fire(shooter, target) {
        let shot = new Shot(shooter, target);
        this.shots.push(shot);
        this.play("flash", shot.x, shot.y);
        this.hear("shot", shooter);
        if (camera.shows(shot.x, shot.y)) { heat(); }
    }

    // Only what happens on the screen is heard.
    hear(sound, thing) {
        if (camera.shows(thing.x, thing.y)) { playSound(sound); }
    }

    blast(x, y, isSmall = false, delay = 0) { this.play(isSmall ? "pop" : "blast", x, y, 0, 0, delay); }

    // Something that is badly damaged smokes.
    smoke(thing, up) {
        if (random.integer(1, 7) == 1) { this.play("smoke", thing.x + random.integer(-4, 4), thing.y - up, 18, 5); }
    }

    // A soldier who falls, and lies there for a while.
    fall(sprite, x, y) {
        let draw = (share) => {
            canvas.setColor(255, 255, 255, math.min(1, (1 - share) * 4));
            drawAt(sprite, x, y);
            canvas.setColor(color.white);
        };
        this.low.push({ seconds: 5, draw, age: 0 });
    }

    // Plays the animation of an effect once. While it does, it moves up and to the right.
    private play(name, x, y, up = 0, right = 0, delay = 0) {
        let sprite = spriteOf(name);
        let length = sprite.getLength();
        this.show(length, (share) => {
            sprite.seek(share * length);
            drawAt(sprite, x + share * right, y - share * up);
        }, delay);
    }

    // Shows something for some seconds: `draw` gets how much of the time is over, from 0 to 1.
    // An age below zero is one that is still to come.
    show(seconds, draw, delay = 0) { this.high.push({ seconds, draw, age: -delay / seconds }); }

    // A small cloud that rises and is gone.
    puff(name, x, y) {
        if (camera.shows(x, y, 10)) { this.play(name, x, y, 5); }
    }

    // A flag where somebody was sent. A red one says that they fight on the way.
    mark(x, y, isHunting) {
        let flag = new Sprite("resources/flag.sprite");
        this.show(1.2, (share) => {
            flag.seek(share * 1.2);
            canvas.setColor(isHunting ? color.red : color.white);
            drawAt(flag, x, y);
            canvas.setColor(color.white);
        });
    }

    update(dt) {
        this.shots = this.shots.filter((it) => it.update(dt));
        let goOn = (shows) => {
            for (let show in shows) { show.age += dt / show.seconds; }
            return shows.filter((it) => it.age < 1);
        };
        this.low = goOn(this.low);
        this.high = goOn(this.high);
    }

    drawLow() {
        for (let show in this.low) { show.draw(show.age); }
    }

    drawHigh() {
        for (let shot in this.shots) { shot.draw(); }
        for (let show in this.high) {
            if (show.age >= 0) { show.draw(show.age); }
        }
    }
}

export const effects = new Effects();
