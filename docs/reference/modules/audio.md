# lumen:audio

Plays sounds and music, and controls the master volume.

```ghost
import audio, { Source } from "lumen:audio";

let jump = new Source("jump.wav");
let music = new Source("music.ogg", "stream");

function load() {
    music.setLooping(true);
    music.play();
    audio.setVolume(0.8);
}

function keypressed(key) {
    if (key == "Space") { jump.play(); }
}
```

Each sound is a `Source`, loaded from a `.sound`, `.song`, WAV, OGG or MP3 file. Up to 32 sounds can play at once.

### `play(source: Source)`

Plays a sound. Same as calling `play()` on the source.

### `stop(source?: Source)`

Stops one sound, or all sounds.

### `pause()`

Pauses all sounds, such as while a pause menu is open.

### `resume()`

Resumes all sounds after `audio.pause()`.

### `setVolume(volume: number)`

Sets the master volume, from 0 to 1.

### `getVolume(): number`

Returns the master volume, from 0 to 1.
