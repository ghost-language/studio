// What the player is told, one line at a time, and what they hear.

import "ghost:math";
import { Source } from "lumen:audio";
import "lumen:canvas";
import "lumen:color";

// The song goes on all the time. Its lead only comes in while there is a fight.
const music = new Source("resources/march.song");
let fight = 0;

let news = { text: "", left: 0 };

// The sounds that were heard already, by their names.
const sounds = {};

export function play(name) {
    if (!sounds.has(name)) { sounds[name] = new Source(`resources/${name}.sound`); }
    sounds[name].play();
}

export function tell(text, sound = null) {
    news = { text, left: 3 };
    if (sound != null) { play(sound); }
}

export function beginMusic() {
    music.setLooping(true);
    music.setVolume(0.5);
    music.play();
}

// Somebody shoots, so the lead stays in for a while, and fades out after that.
export function heat() { fight = 8; }

export function updateNews(dt) {
    news.left -= dt;
    fight = math.max(0, fight - dt);
    music.setTrackVolume("Lead", math.min(1, fight / 3));
}

export function drawNews() {
    if (news.left <= 0) { return; }
    let width = canvas.getFont().getWidth(news.text) + 14;
    canvas.setColor(24, 20, 37, 0.75);
    canvas.filledRectangle(6, 6, width, 20);
    canvas.setColor(color.white);
    canvas.print(news.text, 13, 6);
}
