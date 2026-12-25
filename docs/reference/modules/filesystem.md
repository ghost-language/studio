# lumen:filesystem

Reads and writes save files, and reads files from the game's folder.

```ghost
import "ghost:json";
import "lumen:filesystem";

let progress = { level: 1, coins: 0 };

function load() {
    filesystem.setIdentity("meadow");
    let saved = filesystem.read("save.json");
    if (saved != null) { progress = json.decode(saved); }
}

function quit() {
    filesystem.write("save.json", json.encode(progress));
}
```

Save files are stored in the standard location for each system: `~/Library/Application Support/lumen/` on macOS,
`%AppData%\lumen\` on Windows, and `~/.local/share/lumen/` on Linux. Paths are relative to the save folder and can't
leave it.

## Save files

### `setIdentity(name: string)`

Sets the name of the game's save folder. Call it once in `load()`, before reading any files.

### `write(path: string, text: string)`

Writes a file, and creates missing folders. The old file isn't replaced until the new one is complete.

### `append(path: string, text: string)`

Adds text to the end of a file, and creates the file if it doesn't exist.

### `read(path: string): string?`

Returns the contents of a file, or `null` if it doesn't exist, such as the first time the game is played.

### `exists(path: string): boolean`

Returns whether a file or folder exists.

### `remove(path: string)`

Deletes a file or an empty folder. Does nothing if it doesn't exist.

### `createDirectory(path: string)`

Creates a folder.

### `getDirectoryItems(path: string = ""): list`

Returns the names of the files and folders in a folder, sorted.

### `getSaveDirectory(): string`

Returns the full path of the save folder.

## Game files

### `readAsset(path: string): string`

Returns the contents of a file in the game's folder, such as a level or dialogue.

```ghost
import "ghost:json";
import "lumen:filesystem";

function loadLevel(name) {
    return json.decode(filesystem.readAsset(`levels/${name}.json`));
}
```
