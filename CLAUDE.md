# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

This is Lumen: an engine that runs games written in Ghost, and an editor, an app for making them.

- `crates/lumen` is the engine and the `lumen` command. **Its own `CLAUDE.md` is about it**; what follows here is
  about all of it, and about the editor.
- `crates/studio` and `crates/studio-core` are the editor. It was called Studio, which is still in the names of
  the crates, but nobody who uses it is to read that: it says Lumen. `docs/plan.md` is its plan, with what was
  decided, the order to build in, and how far it is. Read it first, and keep it true.
- `docs/` has what people read, `examples/` games to look at and to test with.
- `go/` is the engine as it was in Go, only to compare with. It has a `CLAUDE.md` too. Change it only when asked.

All crates have one version, and get Ghost and Rune at the commits that the `Cargo.toml` at the top names.

## Commands

```bash
cargo run -- examples/60_rpg             # open a game in the editor
cargo run -p lumen -- examples/60_rpg    # only play it
cargo test -p lumen                      # not with `--workspace`: these start the `lumen` that was built
cargo test -p studio -p studio-core
cargo fmt --all && cargo clippy --workspace --all-targets -- -D warnings
make check                               # those, and every example without a window
```

To build with a Ghost that is being worked on, beside this repository, without changing `Cargo.toml`:

```bash
cargo --config 'patch."https://github.com/ghost-language/ghost".ghost-lang.path="../ghost/crates/ghost-lang"' build
```

Cargo writes that into `Cargo.lock`, so don't commit it then.

Take a picture of the window without having one, and look at it, after changing anything
that is seen. Do it in both themes:

```bash
cargo run -- --snap window.png --settle --theme dark --size 1200x760 --scale 2 --scene picture examples/60_rpg
```

`--list-scenes` says which scenes there are (`SCENES` in `studio.rs`), and `--tree tree.json`
writes where everything is. `docs/error-window.png` and `docs/error-window-light.png` are
what it has to look like.

## Where things are in the editor

- `crates/studio-core` knows of games and their files and has no interface. Documents,
  tools, undo and file formats go here, with tests.
- `crates/studio` is the app. `studio.rs` is its state and what can be done to it,
  `view/` the toolbar, page, panels and dialogs, `parts.rs` the small things they are made of, and
  `files.rs` reads what is shown.
- `tabs.rs` has the files that are open: which one is seen, and how each was left. `Studio` asks it,
  and `view/tabs.rs` draws it.
- `studio_core::panels` has which panels there are and where each one is, which is a part of the settings.
  `docks.rs` says which have something to show now, and opens the sides; ask it (`is_in_sight`, `reveal`) and never
  a side. `view/panels/mod.rs` draws the groups, their tabs, and where one that is dragged would go; what is in a
  panel is in a file of its own there. A new one needs an entry in each of the three, and in `docs/panels.md`.
- `previewing.rs` is what the preview has beside what is open: its camera, its ground, and the file
  that a program names. `view/panels/preview.rs` draws it.
- `commands.rs` has everything that can be done from anywhere, once. The keys, menus, tooltips,
  the palette and the settings' page of keys are made from it.
- Lumen is a crate that the app is built with. `studio_core::run` runs a game as a process of its own: the
  app itself, started again with `--play`, which `main.rs` hands to `lumen::cli`, and `studio_core::print` reads what
  it prints: lines, and Ghost's reports. It asks for the colours of a terminal and takes the
  drawing apart. If Ghost draws them another way (`render/drawn.rs` there), look here.
  `view/report.rs` draws one, and `report.txt` and `problems.txt` are real ones, for pictures and
  tests, with `^` for the letter that begins a colour.
- `view/settings.rs` has a page for each thing. A new setting is a field of `Settings` in
  `studio_core`, a row there, and a word in `Page::words` so that it is found.
- `sound.rs` reads and plays the open sound, in a thread, and `studio_core::wave` measures it.
- `song.rs` is a `.song` or a `.sound` that is open, a `SongEditor`: a sound is a song with one track and
  one pattern. What it is, what it sounds like and how it is written is Lumen's (`lumen::synth`), so a
  game plays the same as the editor. `song/document.rs` has its undo, `song/desk.rs` plays it,
  `song/presets.rs` and `song/make.rs` have the instruments and the sounds to begin with, and
  `song_act.rs` everything that can be done to one, with its keys and the piano of letters.
  `view/song.rs` draws it. Each part of an instrument is one picture (`view/song/screen.rs`) and exactly
  four knobs. That is on purpose: a new part has four as well, and a mixer or automation is too much.
- `camera.rs` is how large a preview is drawn and which part of it is seen. It knows nothing
  of Rune, and every editor that has something to zoom uses it. `view/preview.rs` gives it
  the wheel, the drags, the keys and the buttons.
- The colours of code come from `studio_core::code` for Ghost, which uses Ghost's own scanner,
  and from Rune's highlighter for the rest.
- `text.rs` is a text that is open, a `TextEditor`: Rune's `TextEdit` holds the text, the carets and what
  can be undone, and `Known` what was found out about the text as it is, once for each change. What is
  done to a text without a window is in `studio_core::code`, each in a file of its own.
  `text_act.rs` has everything that can be done to one, with its keys. `finding.rs` finds and replaces.
  `view/code.rs` draws it: whatever lies over the text is placed with the layout of the same frame.
- `checking.rs` looks for what is wrong, in a thread, with Ghost's `Checker` and
  `lumen::modules::describe`, which knows what the `lumen:` modules have. Problems move with the text
  until it has looked again.
- `suggesting.rs` has what is suggested, what a name means and what a call takes. A thread keeps one
  `Checker::for_editing` and answers, and `studio_core::code::answer` puts the question. An answer is
  used only if it is still about what is at the caret: `Studio::names`, `card` and `call` say so, and
  `view/suggesting.rs` draws nothing else.
- `docs.rs` has the documentation: Ghost's pages (`ghost_lang::reference::PAGES`), Lumen's
  (`lumen::modules::PAGES`) and five about the editor, both from `docs/`. They are Markdown, and tests hold
  them to what they are about. Ghost's are in its own repository, so correct one there. `studio_core::docs`
  puts them in order, searches them and follows their links, and `view/docs.rs` draws the first page and the
  others. A page is open in a tab like a file, as `docs:` and its place.
- `view/document.rs` sets a page of Markdown, in the manner of Tailwind's typography.
  `pictures.rs` has the pictures in it.
- `theme.rs` has every colour, letter size and radius, taken from Lumen's error window. It
  makes the `Kit` that Rune's widgets read. Nothing else names a colour,
  but for the picture of a new game.
- `fonts.rs` has the three fonts that can be chosen. The one of the interface and the one of code are
  the two that Rune's window knows (`Family::Sans` and `Family::Mono`); the output's is named. Code is
  drawn with `look.code` and what is printed with `look.output`, never with `CODE`.
- `icons.rs` has the icons, which are Lucide's with lines 1.75 thick. `sun` is the logo and
  is used for nothing else.

## Rules

- The folder is the project. The editor adds no file to a game that the game couldn't have had
  without it.
- Rune and Ghost are pinned once, in the `Cargo.toml` at the top. Every crate of Rune has the same commit,
  or two of it are compiled into one program.
- `unsafe` is forbidden. Add no dependency without asking.
- Affect UI is an inspiration and a paid kit: use none of its source, icons or logo. Don't
  improvise Wisp, Ghost's mascot.
- Messages say "can't", and quote code in backticks.
- Nothing is drawn over what somebody makes. Its buttons are in the toolbar.
- What is in the toolbar stays where it is when a side opens or closes, on the way too. Each
  button is drawn once: `toolbar.rs` has the one that hides the files, and lies over the window.
- A view is made afresh for each change, so nothing in it may read a file.

In Rune's layout a child doesn't shrink unless it is told to (`shrink`, `grow` or
`truncate`), text stays on one line until `wrap`, and what scrolls needs `min_h(0.0)` on the
columns around it.
