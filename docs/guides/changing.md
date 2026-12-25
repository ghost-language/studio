# Hot reload

Update a game while it runs.

When you save a file, a game that runs in the editor or with `lumen --watch` updates immediately and keeps its current
state. Only the code you changed runs again.

```ghost
let score = 0;
const GRAVITY = 900;

class Player {
    speed = 100;
    fall(dt) { this.speed += GRAVITY * dt; }
}
```

| Change | Result |
| --- | --- |
| A function or method | The new code is used from the next frame, for all instances |
| `const GRAVITY = 900` to `700` | `GRAVITY` is updated, along with every `const` that depends on it |
| `speed = 100` to `150` | The speed of every existing `Player` is set to 150 |
| Anything else in the file | Variables such as `score` keep their values |
| An image, sound, map or font | Everything that uses it shows the new version |
| A shader | The new version is used and keeps the values set with `send()` |
| Any other file | `reloaded(files)` is called, so the game can read it again |

`reloaded(files)` is called after every reload with the paths of the changed files. Use it to read data files again:

```ghost
import "ghost:json";
import "lumen:filesystem";

let town = json.decode(filesystem.readAsset("town.json"));

function reloaded(files) {
    if (files.contains("town.json")) {
        town = json.decode(filesystem.readAsset("town.json"));
    }
}
```

If a file has an error, the error is shown and the game continues with the old code. When the game has stopped with an
error, saving a fix resumes it. If the error happened in `load()`, the game restarts.

Some changes need a restart:

- Code outside of functions, such as calls and loops, doesn't run again. The console shows a message when this applies.
- A function that was created inside another function keeps its old code until it is created again.
