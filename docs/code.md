# Code

A file of text opens as one that can be written in: programs, shaders, data, and the source of a page
(⌘E turns between a page of Markdown and its source). It is Ctrl in place of ⌘ on Windows and Linux,
and Alt in place of ⌥, where the table doesn't say otherwise.

## What is wrong is said while you write

A game is looked through a moment after you stop typing, without being saved or run. It is what
`ghost check` finds, with the files that are open as they are on the page:

- What is wrong is underlined, and said **at the end of its line**.
- **F8 goes to the next one** and opens Ghost's whole report under the line, with what would put it
  right. A press on what is said does too, and Esc closes it.
- The line under the text counts them, and the marks beside the bar say where they are.

An error of a game that runs leads here as well: the line that failed stays red until something is typed.

## What could be written is suggested

What fits is listed while you type a name, a `.` after something, or the path of an import. ↑ and ↓
choose, Tab or Enter writes it, and Esc closes the list. Letters can be left out: `gob` finds
`getObject`. ⌃Space asks for the list where it didn't open by itself.

- Ghost reads the program for it, as it does to find what is wrong. It knows the fields and methods of
  your classes, what is in the other files, and everything of `lumen:` and `ghost:`.
- Something from another file, or a module, **comes with its import**.
- What is written above a function in `///` stands beside it. So comments are worth writing.
- Where Ghost can't be sure what a value is, it goes by what is first put in it.

While you write a call, what it takes is shown over it, with the argument you are at.

**Hold ⌘ over a name** and a card says what that is, what is written about it, and leads to its page
in the documentation or to where your game makes it. The name is a link then: press it to go there. The
card stays when you let go of ⌘, for as long as the pointer is on it. Going past a name without ⌘ says
nothing, unless something is wrong there. *Explain names without a key* in the settings changes that.

**F12 goes to where something is made**, and so does a press with ⌘ held. ⌃- goes back. ⇧⌘O lists
everything that the file declares, as does an `@` in the palette.

## Renaming a symbol

**F2 renames what the caret is on everywhere it is used**, in every file of the game. Only references
to that symbol change: a `speed` of another class keeps its name, and so do words in strings and
comments. Undo takes all of it back in one step.

Ghost checks types only where you write them, so it can't always tell what a value is. The card counts
the places it isn't certain of, and a switch renames those as well. A name that already exists there is
refused, and so is renaming something that comes with Lumen or Ghost.

**⇧F12 finds all references** to a symbol and lists them in the Search panel. Possible matches are
marked in gray.

## Reading about something

F1 opens the page about whatever the caret is on: a module, a function, a class or a kind of value. So
does *Documentation* on the card of a name, and beside what is suggested, and F12 on what is not made in your game. ⌃- goes back to where you wrote.

**Your own classes have pages as well**, under *This game*: what each has, and the `///` comment over it,
which can be Markdown. A file has one for the functions and constants that it exports. What is `private`
is left out. F1 on a name of yours opens them, and they change as you write.

```ghost
/// Who is played.
class Hero {
    /// How fast, in pixels a second.
    speed = 90;
}
```

⇧F1 searches all the pages, as does a `?` in the palette. On a page, ⌘F searches too, ⌘[ and ⌘] go back
and forth, and an example has a button that copies it.

## Finding

⌘F finds in the file, and replaces with the arrow before the field or with ⌥⌘F (Ctrl H elsewhere).
What is selected is what it begins with. Whether capitals matter, whether only whole words count and
whether it is a pattern are the three buttons beside the field. In a pattern, what is written instead can
name what was found: `$1` is the first part in brackets, and `${name}` one with a name.

If several lines were selected, only those are looked through. The dotted button turns that on and off.

## Finding in the whole game

⇧⌘F looks through every program, page and data file of the game, and begins with what is selected. What is
typed in an open file counts, also before it is saved. Pictures, sounds, maps and tilesets are left out.

Press a line to go there, or Enter and ⇧Enter in the field for the next one and the one before. Press a
file to fold what is in it. Esc closes the panel.

The arrow before the field opens a second one, for what is written instead. Every line then says what it
will be. The button beside the field replaces all of them, and the one that a row has under the pointer
those in one file, or only that one. Files that aren't open are written at once. An open one is saved too,
unless it had changes that weren't. **Undo** takes all of it back, except in a file that was changed since.

## Keys

Each of these is in the palette (⌘K) too, and in the settings under *Keyboard*.

| | Mac | Windows and Linux |
|---|---|---|
| Move the line, or what is selected | ⌥↑ ⌥↓ | the same |
| Copy the line up or down | ⌥⇧↑ ⌥⇧↓ | the same |
| Delete the line | ⇧⌘K | the same |
| Comment, or no comment | ⌘/ | the same |
| New line below, above | ⌘↵ ⇧⌘↵ | the same |
| Join with the next line | ⌃J | – |
| Select the next one alike, or all | ⌘D ⇧⌘L | the same |
| Another caret above or below | ⌥⌘↑ ⌥⌘↓ | the same |
| Another caret | ⌥ and press | the same |
| Select more, or less | ⌃⇧⌘→ ⌃⇧⌘← | Alt Shift → ← |
| Go to the other bracket | ⇧⌘\ | the same |
| Fold, unfold | ⌥⌘[ ⌥⌘] | Ctrl Shift [ ] |
| Go to a line | ⌃G | the same |
| Next, previous problem | F8 ⇧F8 | the same |
| Suggest what could be written | ⌃Space | the same |
| Show what a call takes | ⇧⌘Space | the same |
| Explain what is at the caret | ⇧⌘I | the same |
| Go to where it is made | F12, or ⌘ and press | the same |
| Find All References | ⇧F12 | the same |
| Rename Symbol | F2 | the same |
| Read about what is at the caret | F1 | the same |
| Go to something in the file | ⇧⌘O | the same |
| Go back, and forth again | ⌃- ⌃⇧- | Alt ← → |
| Format | ⇧⌥F | the same |
| Wrap long lines | ⌥Z | the same |
| Larger letters, smaller, as they were | ⌘+ ⌘- ⌘0 | the same |

A right-click has what is needed most: going to where something is made, reading about it, cut, copy and
paste, finding, commenting and formatting.

`12:5` goes to the fifth letter of line 12. A press on the number of a line selects it, and a drag
over the numbers all of those.

## The headings at the top

While you are in the middle of a long method, the line that begins it stays at the top, and so does that
of its class. A press goes there.

## Colors

**A color that is written in the code has a swatch at the end of its line.** Click it to pick another:
the code changes as you pick, in the form it was written in, and undo takes all of it back in one step.
That works for `color.rgb()`, `color.rgba()` and `color.hsl()` with numbers, for strings such as
`"#ff8800"`, and for names such as `color.orange`, which become `color.hex("…")`.

## The minimap

The whole file is on the right, as small as it can be, in the colours of the text. The part that you see
is shaded, lines with a problem are red, and what you are looking for is marked. A press goes there, and
the shaded part can be pulled. It leaves when the window is too narrow for both.

## Settings

*Settings → Code* turns each of these on or off: closing brackets and quotes, formatting a program when
it is saved, wrapping, the lines down a block, the headings, the minimap, color swatches, suggesting, what a call takes, the card
on a name, and saying problems beside their line. The letters and their size are under *Fonts*.

## What is kept

The end of each line stays as the file has it, also on Windows. A file that another app changes while you
have changes of your own is asked about, and what you haven't saved is put aside if the app closes.
