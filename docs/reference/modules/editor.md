# lumen:editor

Adds panels to Lumen Studio for tuning a game while it runs.

```ghost
import "lumen:editor";

let speed = 120;
let isSafe = false;

editor.panel("Player", (panel) => {
    panel.slider("Speed", speed, 0, 400, (value) => { speed = value; });
    panel.toggle("Can't be hurt", isSafe, (value) => { isSafe = value; });
});
```

The panel appears in the editor while the game runs. Outside the editor these functions do nothing, so you can leave
them in your game.

### `panel(name: string, fill: function)`

Creates a panel, or replaces the one with that name. `fill` receives a `Panel` and adds controls to it. While the panel is visible, `fill` is called about ten times a second, so the panel always shows current values.

### `isOpen: boolean`

Whether the game was started from the editor. Use it for debug features.
