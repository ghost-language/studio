# Source

A sound effect or a piece of music, loaded from a `.sound`, `.song`, WAV, OGG or MP3 file.

```ghost
import { Source } from "lumen:audio";

let step = new Source("step.wav");
let music = new Source("music.ogg", "stream");

function load() {
    music.setLooping(true);
    music.fadeIn(2);
}
```

Import it from `lumen:audio`.

## Playback

### `new Source(path: string, kind = "static")`

Loads a sound. Use `"static"` for sound effects, which can overlap, and `"stream"` for music, which is read from disk while it plays. A `.song` is always streamed, so `kind` can be left out.

### `play()`

Plays the sound from the beginning.

### `stop()`

Stops the sound.

### `pause()`

Pauses the sound.

### `resume()`

Resumes after a pause.

### `isPlaying(): boolean`

Returns whether the sound is playing.

### `isPaused(): boolean`

Returns whether the sound is paused.

### `setLooping(enabled: boolean)`

Turns looping on or off.

### `isLooping(): boolean`

Returns whether looping is on.

### `clone(): Source`

Returns a copy with its own volume. Only for `"static"` sources.

## Volume and effects

### `setVolume(volume: number)`

Sets the volume, from 0 to 1.

### `getVolume(): number`

Returns the volume, from 0 to 1.

### `fadeIn(seconds: number)`

Plays the sound and fades it in.

### `fadeOut(seconds: number)`

Fades the sound out, then stops it.

### `setPanning(left: number, right: number)`

Sets the volume of the left and right channels, from 0 to 1. Only for `"static"` sources.

### `setPosition(angle: number, distance: number)`

Places the sound around the listener. `angle` is in degrees, with 0 ahead and 90 to the right, and `distance` is from 0 to 1. Only for `"static"` sources.

### `clearEffects()`

Removes panning and position.

## Songs

A `.song` contains notes and instruments rather than a recording, so a game can change it while it plays: bring in the drums when an enemy is near, or speed up when time is running out. These methods only work with a `.song`, and their settings are kept when it is played again.

```ghost
import { Source } from "lumen:audio";

let music = new Source("overworld.song");

function load() {
    music.setLooping(true);
    music.setTrackVolume("Drums", 0);
    music.play();
}

function fight() {
    music.setTrackVolume("Drums", 1);
    music.goTo(64);
}
```

### `setTrackVolume(track: string, volume: number)`

Sets the volume of a track, from 0 to 1. Use the name of the track in the editor.

### `getTrackVolume(track: string): number`

Returns the volume of a track, from 0 to 1.

### `setTempo(tempo: number)`

Sets the tempo in beats per minute, from 20 to 400. The pitch doesn't change.

### `getTempo(): number`

Returns the tempo, in beats per minute.

### `goTo(beat: number)`

Jumps to a beat, counted from 0 as in the editor. If the song isn't playing, it starts from there.

### `getBeat(): number`

Returns the current beat, including the fraction: `2.5` is halfway through the third beat. Use it to sync a game with its music.
