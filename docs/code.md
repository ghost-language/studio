# Code

Edit programs, shaders, data and the source of Markdown files. Press ⌘E to switch between a Markdown
file's preview and its source. On Windows and Linux, use Ctrl instead of ⌘ and Alt instead of ⌥, unless the
table below says otherwise.

## Problems

Ghost checks your code as you type, without saving or running it.

- Problems are underlined, with the message at the end of the line.
- Press F8 to go to the next problem and see the full report, with a suggested fix. Click a message to do
  the same. Press Esc to close it.
- The status bar shows the number of problems, and the scroll bar marks where they are.

When a running game stops with an error, the line that failed is highlighted until you edit it.

## Suggestions

Suggestions appear as you type a name, a `.` or an import path. Press ↑ and ↓ to choose one, Tab or
Enter to accept it and Esc to dismiss the list. You can skip letters: `gob` finds `getObject`. Press
⌃Space to open the list at any time.

- Suggestions include the fields and methods of your classes, symbols from other files, and everything in
  `lumen:` and `ghost:`.
- A symbol from another file or module is imported when you accept it.
- `///` comments above a function or class appear next to its suggestion.
- Where a type isn't known for certain, suggestions are based on the first value assigned.

When you type a call, its parameters are shown above it with the current one highlighted.

## Documentation on hover

Hold ⌘ and hover over a name to see what it is and its documentation. The card stays open while the pointer
is on it. To show it without holding ⌘, turn on *Show documentation on hover* in *Settings → Code*.

Press F1 to open the full page for the symbol at the cursor.

## Navigation

- **Go to Definition**: press F12, or hold ⌘ and click. Press ⌃- to go back.
- **Go to Symbol in File**: press ⇧⌘O, or type `@` in the command palette.
- **Go to Line**: press ⌃G. `12:5` goes to column 5 of line 12.
- **Find All References**: press ⇧F12. The results open in the *Search* panel, with possible matches in
  gray.

## Rename a symbol

Press F2 to rename a symbol everywhere it is used in the game. Only references to that symbol change, not
other symbols with the same name, strings or comments. One undo reverts all of it.

Ghost knows a type for certain only where the code declares it. The rename card shows how many possible
matches there are, and a switch includes them. You can't rename to a name that is already in use, or rename
something that belongs to Lumen or Ghost.

## Document your own code

Classes, functions and constants that a file exports get their own documentation pages under *This Game*.
Write a `///` comment above them, in Markdown if you like. Anything `private` is left out. The pages update as
you type.

```ghost
/// The player character.
class Hero {
    /// Speed in pixels per second.
    speed = 90;
}
```

## Find and replace

Press ⌘F to find in the file, and ⌥⌘F (Ctrl H on Windows and Linux) to replace. The buttons in the field match
case, match whole words and use a regular expression. In a regular expression, `$1` in the replacement
inserts the first group and `${name}` a named group.

If several lines are selected, the search is limited to them. The dotted button turns that on and off.

## Find in files

Press ⇧⌘F to search the code, Markdown and data files of the game. Unsaved changes are included.
Sprites, images, sounds, maps and tilesets aren't searched.

Click a result to open it, or press Enter and ⇧Enter to step through them. Click a file to collapse its
results.

Click the arrow next to the field to replace. Each result then shows a preview. Replace all results, those in one
file, or a single one. Files are saved right away, except files that already had unsaved changes. One undo
reverts the whole replacement, except in files that have changed since.

## Keyboard shortcuts

All of these are also in the command palette and in *Settings → Keyboard*.

| | Mac | Windows and Linux |
|---|---|---|
| Move Line Up or Down | ⌥↑ ⌥↓ | Alt ↑ ↓ |
| Copy Line Up or Down | ⌥⇧↑ ⌥⇧↓ | Alt Shift ↑ ↓ |
| Delete Line | ⇧⌘K | Ctrl Shift K |
| Toggle Line Comment | ⌘/ | Ctrl / |
| Insert Line Below or Above | ⌘↵ ⇧⌘↵ | Ctrl Enter, Ctrl Shift Enter |
| Join Lines | ⌃J | – |
| Add Next Occurrence | ⌘D | Ctrl D |
| Select All Occurrences | ⇧⌘L | Ctrl Shift L |
| Add Cursor Above or Below | ⌥⌘↑ ⌥⌘↓ | Ctrl Alt ↑ ↓ |
| Add a cursor | ⌥ click | Alt click |
| Expand or Shrink Selection | ⌃⇧⌘→ ⌃⇧⌘← | Alt Shift → ← |
| Go to Bracket | ⇧⌘\ | Ctrl Shift \ |
| Fold or Unfold | ⌥⌘[ ⌥⌘] | Ctrl Shift [ ] |
| Go to Line | ⌃G | Ctrl G |
| Next or Previous Problem | F8 ⇧F8 | F8, Shift F8 |
| Trigger Suggest | ⌃Space | Ctrl Space |
| Trigger Parameter Hints | ⇧⌘Space | Ctrl Shift Space |
| Show Hover | ⇧⌘I | Ctrl Shift I |
| Go to Definition | F12 | F12 |
| Find All References | ⇧F12 | Shift F12 |
| Rename Symbol | F2 | F2 |
| Open Documentation | F1 | F1 |
| Go to Symbol in File | ⇧⌘O | Ctrl Shift O |
| Go Back or Forward | ⌃- ⌃⇧- | Alt ← → |
| Format Document | ⇧⌥F | Shift Alt F |
| Toggle Word Wrap | ⌥Z | Alt Z |
| Change or Reset Font Size | ⌘+ ⌘- ⌘0 | Ctrl + - 0 |

Click a line number to select the line, or drag over several.

## Color swatches

Lines with a color in them show a swatch at the end. Click it to pick another color. The code updates in
the form it was written in. This works for `color.rgb()`, `color.rgba()` and `color.hsl()` with numbers, for strings
such as `"#ff8800"`, and for names such as `color.orange`, which become `color.hex("…")`.

## Minimap and sticky scroll

The minimap on the right shows an overview of the file, with problems and search results marked. Click or
drag to scroll. It hides when the window is too narrow.

Sticky scroll keeps the current class and method at the top of the editor. Click one to go to it.

## Settings

*Settings → Code* has switches for auto closing brackets, format on save, word wrap, indent guides, sticky scroll,
the minimap, color swatches, suggestions, parameter hints, hover and inline problems. Fonts and sizes are in
*Settings → Fonts*.

## Saving

Files keep their line endings. If a file changes in another app while you have unsaved changes, you
choose which version to keep. Unsaved changes are restored if the app closes unexpectedly.
