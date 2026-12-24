# Lumen's editor

An app for making games with [Lumen](https://github.com/ghost-language/lumen), in Rust on
[Rune](https://github.com/anomalyco/rune). It was called Studio. Lumen is a part of it, so there is
nothing else to install to play a game.

It opens a game's folder and shows its code, pages, pictures, sounds and data. It makes a new
game, runs one, and shows what it prints: a mistake is drawn as Ghost draws it, and leads to its
line. It edits nothing yet. [docs/plan.md](docs/plan.md) says what it is to become and in
which order.

```bash
cargo run -- path/to/a/game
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
| ⌘K | Find a file, a command or a game |
| ⌘N | Make a new game |
| ⌘O | Open a game |
| ⇧⌘R | Read the game's folder again |
| ⌘, | Settings |
| ⌘W | Close the file |
| ⇧⌘T | Open what was closed |
| ⌃Tab and ⌃⇧Tab | Go to the next file that is open, or the one before |
| ⌘B | Show or hide the files |
| ⌘I | Show or hide what is known about the file |
| ⌘J | Show or hide what the game prints |
| ⌘E | Show Markdown as a page or as it was written |
| Space | Play a sound, or pause it |
| ← and → | Go back or forward in it |
| ⌘+ and ⌘−, or + and − | Draw a picture larger or smaller |
| ⌘0, or 0 | Let it fit |
| ⌘1, or 1 | Draw it as large as it is |
| Arrows | Move it |

Every file that is open has a tab. One that is only looked at makes way for the next: double-click
the file or its tab to keep it. Drag a tab to put it elsewhere, click it with the middle button to
close it, and right-click it for more. The files of the last game are open again next time.

The interface, the code and the output each have a font of their own in the settings, and the last two
a weight, a size and a line height.

What is changed in another app is read when you come back to this one.

It is Ctrl in place of ⌘ on Windows and Linux. On a trackpad, click and drag to move a picture,
and go up or down with two fingers, or pinch, to draw it larger or smaller. A mouse wheel does that
too. With Shift, both of them move it.

The fonts are [Inter](https://rsms.me/inter/) and
[JetBrains Mono](https://www.jetbrains.com/lp/mono/), and the icons
[Lucide](https://lucide.dev)'s. Their licences are beside them in `resources/`.

The version that was written in Ghost is in this repository's history, up to
`c8762f9`.
