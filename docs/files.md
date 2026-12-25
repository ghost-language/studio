# Files and tabs

The *Files* panel shows the files in the game's folder. On Windows and Linux, use Ctrl instead of ⌘ and Alt
instead of ⌥.

## Create a file

Press ⌘N or click **+** above the list, then type a name:

- A name without an extension creates a Ghost file: `player` creates `player.gs`.
- A `/` creates folders: `enemies/slime` creates `slime.gs` in `enemies`.
- `hero.sprite`, `town.map` or `coin.sound` opens the dialog for that type.

Press Enter to create it or Esc to cancel. To create a file in a specific folder, right-click the folder.

## File actions

Right-click a file, a folder or the empty space below them:

| | Shortcut | |
|---|---|---|
| Open to the Side | | Opens the file in a split |
| Rename… | F2 | Keeps the extension unless you type another |
| Duplicate | | Copies it to the same folder and asks for a name |
| Copy Relative Path, Copy Path | | The path inside the game, or on your computer |
| Reveal in Finder | | Shows it in its folder |
| Open in Default App | | The same as double-clicking it there |
| Move to Trash | ⌘⌫, or Delete | |

Press → and ← to expand and collapse folders. *Collapse All Folders* is in the menu above the list.

Drag a file or folder onto another folder to move it. Drop files from elsewhere to copy them into the
game. Drop a folder with a `main.gs` on the window to open it.

## References update automatically

When you rename or move a file, everything that refers to it is updated: imports, image and sound paths in
code, the tilesets of a map and the image of a tileset. This also works for whole folders and for files with
unsaved changes.

Paths that your code builds while it runs can't be updated. `main.gs` can't be moved, because the game
starts there.

## Tabs

Clicking a file opens it as a preview, with its name in italics. The next file you open replaces it.
Double-click the file or edit it to keep it open.

| Shortcut | |
|---|---|
| ⌘T | New tab, to search for or create something |
| ⌘W | Close Tab |
| ⇧⌘T | Reopen Closed Tab |
| ⌃Tab and ⌃⇧Tab, or ⇧⌘] and ⇧⌘[ | Next or Previous Tab |
| ⌘1 to ⌘8, and ⌘9 | Go to that tab, or to the last tab |
| ⌘P, or ⌘K | Go to File |
| ⇧⌘P | Command Palette |
| ⌘S, and ⌥⌘S | Save, and Save All |

Drag a tab to move it, middle-click it to close it, and right-click it for more. Your tabs are restored the next
time you open the game.

## Splits

See files side by side, such as code and its documentation, or a map and the code that loads it. Drag
a tab or a file over the page. The blue area shows where it will go: near an edge creates a new split,
and the center adds it to the tabs there.

| Shortcut | |
| --- | --- |
| ⌘\ | Split Right |
| ⌥⌘\ | Split Down |
| ⌥⌘→ and ⌥⌘← | Next or Previous Split |

Files open in the split you used last. Drag the divider to resize. A split closes with its last tab, and
*Join All Splits* in the *View* menu merges them. A map next to a sprite updates as you draw.
