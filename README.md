# Studio

An app for making games with [Lumen](https://github.com/ghost-language/lumen), in Rust on
[Rune](https://github.com/anomalyco/rune).

It is at its beginning. It opens a game's folder and shows its code, pages, pictures and
data, and edits nothing yet. [docs/plan.md](docs/plan.md) says what it is to become and in which order.

```bash
cargo run -- path/to/a/game
```

A game is any folder with a `main.gs` in it. Without one, Studio asks for it. The first build
takes some minutes, and later ones only as long as what has changed.

| Keys | |
|---|---|
| ⌘K | Find a file |
| ⌘O | Open a game |
| ⌘R | Read the game's folder again |
| ⌘B | Show or hide the files |
| ⌘I | Show or hide what is known about the file |
| ⌘E | Show Markdown as a page or as it was written |
| ⌘+ and ⌘−, or + and − | Draw a picture larger or smaller |
| ⌘0, or 0 | Let it fit |
| ⌘1, or 1 | Draw it as large as it is |
| Arrows | Move it |

It is Ctrl in place of ⌘ on Windows and Linux. On a trackpad, click and drag to move a picture,
and go up or down with two fingers, or pinch, to draw it larger or smaller. A mouse wheel does that
too. With Shift, both of them move it.

The fonts are [Inter](https://rsms.me/inter/) and
[JetBrains Mono](https://www.jetbrains.com/lp/mono/), and the icons
[Lucide](https://lucide.dev)'s. Their licences are beside them in `resources/`.

The version of Studio that was written in Ghost is in this repository's history, up to
`c8762f9`.
