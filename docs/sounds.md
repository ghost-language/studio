# Sounds and music

A `.sound` is something short, such as a jump or a coin. A `.song` is music. Neither is a recording: they
hold notes and what plays them, so they are small, can always be changed, and are played by the game
itself. *New sound…* and *New song…* are in the palette (⌘K). It is Ctrl in place of ⌘ on Windows and
Linux.

## A sound

Press *Coin*, *Jump*, *Laser* or another of the buttons at the top until one is nearly right. Each press makes
a different one, and ⌘Z brings the last back. The dice make any sound at all, and the wand one that is nearly
the same.

Under the buttons are its steps. Pull over them to paint how high each one is, and over the band
at the bottom for how loud. ⌥ takes steps out.

Whatever you change is heard as soon as you let go of it. Space plays it again.

Then come the parts of what plays it. Choose one, and there is one picture of it and four knobs. The light
under a name says whether it is on; press the light to turn it on or off. Turning a knob turns its part on.

| Part | |
|---|---|
| Wave | What it is made of: smooth, buzzing, hollow, or noise |
| Second | Another wave beside it, higher, lower or a little out of tune |
| Loudness | How a note begins, falls, stays and fades |
| Filter | Takes the bright or the dark out |
| Motion | Slides and trembles |
| Drive | Makes it warm, and then rough |
| Crush | Makes it sound like an old machine |
| Tape | Wavers as an old tape does |
| Echo | Says it again |
| Reverb | Puts it in a room |

A knob is pulled up or down, more finely with ⇧, and a double-click puts it back. Loudness and most of the others
can also be pulled in the picture.

## A song

At the top are the tracks, up to eight. Each has its patterns in a row, a volume, and a speaker to press when it is
to be silent. Under them are the notes of the chosen pattern, or the instrument that plays it. Tab goes from
one to the other.

- **A double-click in an empty place** of a track puts a pattern there, and one on a pattern shows its notes.
- **Pull a pattern** to where it is to be heard, or its end to have it go on. It comes again for as long as it
  is given room. With ⌘ a copy is pulled.
- **Right-click a pattern** to take it out, and the name of a track to rename or delete it.
- **Two places can have the same pattern.** A change is heard in both. *Another one like it*, in the
  list of patterns, makes one that is only like it.

### Notes

A press writes a note, and pulling on makes it longer. Pull a note to move it, or its end to change how long it is.
A double-click takes it out. ⇧ and a pull selects all in a frame, and ⌥ lets a note go anywhere, not
only to the lines. The stems at the bottom are how hard each is struck.

Notes that belong to the key of the song are on the brighter rows. The dice throw some notes in, all of
which belong to it.

Drums have a row for each. In *Instrument* a drum is chosen first, and has the same parts as any other sound.

## Playing

The keyboard is a piano: the rows from Z and from Q. Drums are on Z, X, C and so on.

| Keys | |
|---|---|
| Space | Play, or stop |
| Home | Go to the start |
| ⌘L | Play it again and again |
| - and = | Play an octave lower or higher |
| Tab | The notes or the instrument |
| ← → ↑ ↓ | Move the selected notes; with ⇧ by a bar or an octave |
| ⌘D | Once more, right after it |
| ⌘A | Select all notes |
| Delete | Delete what is selected |

## In a game

```ghost
import { Source } from "lumen:audio";

let coin = new Source("resources/coin.sound", "static");
let music = new Source("resources/town.song");

function load() {
    music.setLooping(true);
    music.play();
}

function collect() {
    coin.play();
}
```

A song can be changed while it plays. `music.setTrackVolume("Drums", 0)` takes the drums out until
somebody is near, and `music.setTempo(160)` has it hurry. The page of `Source` has the rest.

For another program, *Write it as a WAV* makes one beside the file. It never replaces a recording that
wasn't made here.

## The files

Both are the same JSON, in which only what was changed is written. A note has a line of its own, with when it
begins, how long it is, how high and how hard. There are 96 ticks in a beat, and 60 is the C in the
middle.

```json
{
  "format": "lumen-song",
  "version": 1,
  "tempo": 120,
  "tracks": [
    {
      "name": "Sound",
      "color": 0,
      "synth": { "loudness": { "decay": 0.58, "sustain": 0, "release": 0.58 } },
      "patterns": [
        {
          "name": "",
          "length": 384,
          "notes": [
            [0, 18, 79, 0.8],
            [18, 96, 83, 0.8]
          ]
        }
      ],
      "clips": [[0, 0, 384]]
    }
  ]
}
```
