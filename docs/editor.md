# Lumen Studio

An app for making games with Lumen, in Rust on [Rune](https://github.com/anomalyco/rune). The
engine is a part of it, so there is nothing else to install to play a game.

It opens a game's folder and shows its code, pages, pictures, sounds and data. It makes a new
game, runs one, and shows what it prints: a mistake is drawn as Ghost draws it, and leads to its
line. While a game runs, it can be changed, and what was changed kept in its code. It has an editor
for sprites with layers, frames and animations, one for maps and their tiles, one for code, and one for
sounds and music. [plan.md](plan.md) says what it is to become and in
which order.

```bash
cargo run -- examples/60_rpg
```

A game is any folder with a `main.gs` in it. Without one, it opens the last. The first build
takes some minutes, and later ones only as long as what has changed.

A game runs in a window and a process of its own, so one that crashes or never ends takes nothing
of the editor with it. Whoever works on Lumen can have games run with another one: that is chosen
in the settings.

| Keys | |
|---|---|
| ⌘R | Play the game, or play it again |
| ⌘. | Stop it |
| ⌘K, or ⌘P | Find a file, a command or a game |
| ⇧⌘P | Find a command |
| ⇧⌘F | Search in all files, and replace |
| ⌘T | A new tab, which finds or makes what is to be in it |
| ⌘N | Make a file |
| ⌘S | Save the file, or keep what was changed in the running game in its code |
| ⌥⌘S | Save everything that is open |
| ⇧⌘N | Make a new sprite |
| ⇧⌘M | Make a new map |
| ⌘O | Open a game |
| ⇧⌘E | Export the game |
| ⇧⌘R | Read the game's folder again |
| ⌘, | Settings |
| ⌘W | Close the file |
| ⇧⌘T | Open what was closed |
| ⌃Tab and ⌃⇧Tab, or ⇧⌘] and ⇧⌘[ | Go to the next file that is open, or the one before |
| ⌘1 to ⌘8, and ⌘9 | Go to the tab with that number, or to the last |
| ⌘\, ⌥⌘\ | Split the page to the right, or below |
| ⌥⌘→, ⌥⌘← | Go to the next split, or the one before |
| ⌘B | Show or hide the left side, with the files |
| ⌘I | Show or hide the right side, with the outline, the details, the preview and the game that runs |
| ⌘J | Show or hide the bottom, with what the game prints and what is wrong |
| ⌘E | Show Markdown as a page or as it was written |
| Space | Play a sound, or pause it |
| ← and → | Go back or forward in it |
| ⌘+ and ⌘−, or + and − | Draw a picture larger or smaller, or the letters of code |
| ⌘0, or 0 | Let it fit, or have the letters as they were |
| 1 | Draw a picture as large as it is |
| Arrows | Move it |

## A game in a tab

A game runs in its own window. To see it in the editor instead, turn on *Play in a tab* in *Settings →
Playing*. The keys go to the game while its tab has the focus, and shortcuts such as ⌘R still go to the
editor. Drag the tab to a side to have the game beside its code. To stop the game, press *Stop* or close
the tab.

## A game that is changed while it runs

Save a file in any app, and the running game goes on with it: the player stays where they were. If the
file has a mistake, the report is in the output and the game goes on as it was.

The *Game* tab on the right has the variables of the running game. Drag a number or type another,
press a switch, change a text. *Keep* writes what you found into the code, where the old value is
written. A game can have a panel of its own there, with sliders and buttons:

```ghost
import "lumen:editor";

editor.panel("Player", (panel) => {
    panel.slider("Speed", player.speed, 0, 400, (value) => { player.speed = value; });
    panel.button("Back to the start", () => { player.restart(); });
});
```

Under the output is a line to type Ghost into, which runs in the game. ↑ and ↓ have the lines
before. A Lumen that is chosen in the settings has to know how to do all this.

## Exporting

*Export the game* makes one file that others play without Lumen: an app on a Mac, an `.exe` on Windows and a
program on Linux. It runs on the system it was made on. Everything in the game's folder is in it, except
what is hidden. Nobody has to install anything.

Other systems warn of a program that they don't know the maker of. On a Mac, whoever downloads the game
has to allow it once, in System Settings under *Privacy & Security*.

## Sprites

A PNG or a `.sprite` opens in an editor with the tools of a pixel artist: brushes, inks, shapes,
gradients, selections, layers with blend modes, frames, onion skin and animations with names.
[sprites.md](sprites.md) has all of it, with the keys.

A `.sprite` is a ZIP. Unpack it, or name it `.zip`, and there is a JSON, a PNG for each drawing and a
finished sheet. Whenever it is saved it can write a PNG beside it, which is what the game loads.

## Maps

A map has layers of tiles and objects. Tiles are drawn in the editor for sprites, and a page of their
own says which part of each is in the way, what it is, and how it moves. `new Tilemap("town.map")` has
all of that in a game. [maps.md](maps.md) has the tools, the keys and the format.

## Sounds and music

A sound begins with a button: a coin, a jump, a laser. Each press makes another one, and four knobs at a time
change it. A song has up to eight tracks of patterns, written with the mouse or played on the keyboard.
`new Source("coin.sound")` and `new Source("town.song")` play them in a game.
[sounds.md](sounds.md) has all of it.

## Code

Programs are written in the editor too. What is wrong is said at the end of its line while you write,
in Ghost's words, and its whole report opens under it. What could be
written is suggested with what is known of it, F12 goes to where something is made, and a minimap shows the
whole file. There are several carets, folding, finding with patterns in one file or in all of them, and the keys that you know from VS
Code. [code.md](code.md) lists them.

## Files

⌘N makes a file where you type its name, and a right-click on one renames, copies, moves or throws it
away. What names a file in the game's code, its maps and its tiles is changed with it.
[files.md](files.md) has all of it.

## Panels

The files, the outline, the details, the preview, the output and the others are panels. Drag one by its tab
to another side, between other tabs, or above or under them, and right-click it for more. The preview plays the
sprite that is drawn, shows a map whole, and has the picture that a line of code names.
[panels.md](panels.md) has all of it.

## Documentation

All of it is in the editor and needs no connection: guides, everything in Lumen and in Ghost, and
the editor itself. The book under the files opens it. ⇧F1, or a `?` in the palette,
searches it, and F1 in a program opens the page about what the caret is on.

## Using it

Every file that is open has a tab. One that is only looked at makes way for the next: double-click
the file or its tab to keep it. Drag a tab to put it elsewhere, or to a side of the page to see two
files at once: a program and its documentation, or a map and the program that loads it. Click a tab
with the middle button to close it, and right-click it for more. The files of the last game are open
again next time.

The interface, the code and the output each have a font of their own in the settings, and the last two
a weight, a size and a line height.

What is changed in another app is read when you come back to this one.

It is Ctrl in place of ⌘ on Windows and Linux. On a trackpad, click and drag to move a picture,
and go up or down with two fingers, or pinch, to draw it larger or smaller. A mouse wheel does that
too. With Shift, both of them move it.

The fonts are [Inter](https://rsms.me/inter/) and
[JetBrains Mono](https://www.jetbrains.com/lp/mono/), and the icons
[Lucide](https://lucide.dev)'s. Their licences are beside them in `resources/`, at the top of the repository.

The version that was written in Ghost is in this repository's history, up to
`c8762f9`.
