# lumen:system

Information about the computer, the clipboard and the browser.

### `os: string`

The operating system: `"darwin"` for macOS, `"windows"` or `"linux"`.

### `processorCount: number`

The number of processor cores.

### `openUrl(address: string)`

Opens a URL in the browser. It has to begin with `http://` or `https://`.

### `getClipboardText(): string`

Returns the text on the clipboard.

### `setClipboardText(text: string)`

Copies text to the clipboard.

### `getPowerInfo(): list`

Returns the state of the battery as `[state, percent, seconds]`. `state` is `"battery"`, `"charging"`, `"charged"`, `"nobattery"` or `"unknown"`. `percent` and `seconds`, the time remaining, are -1 if they aren't known.
