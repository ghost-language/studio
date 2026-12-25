# Panel

Adds controls to a panel in the editor. The function you pass to `editor.panel()` receives one.

```ghost
import "lumen:color";
import "lumen:editor";

let sky = color.hex("#87ceeb");
let weather = "sun";

editor.panel("World", (panel) => {
    panel.color("Sky", sky, (value) => { sky = value; });
    panel.choice("Weather", weather, ["sun", "rain", "snow"], (value) => { weather = value; });
    panel.show("Is it dry?", weather == "sun");
});
```

Controls appear in the order you add them. The last argument is called with the new value when it changes.

### `slider(label: string, value: number, least: number, most: number, step?: number, change: function)`

Adds a slider between `least` and `most`. Without a step, one is chosen to suit the range.

### `number(label: string, value: number, change: function)`

Adds a number field.

### `toggle(label: string, value: boolean, change: function)`

Adds a switch.

### `text(label: string, value: string, change: function)`

Adds a text field.

### `choice(label: string, value: string, words: list, change: function)`

Adds a menu with a list of options.

### `color(label: string, value: Color, change: function)`

Adds a color picker for a `Color`.

### `button(label: string, press: function)`

Adds a button.

### `show(label: string, value)`

Adds a read-only value.

### `group(title: string)`

Adds a heading for the controls that follow.
