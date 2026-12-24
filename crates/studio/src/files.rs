//! Reads the files that are shown.

use std::fs;
use std::ops::Range;
use std::path::Path;
use std::rc::Rc;
use std::sync::Arc;

use rune::Pixels;
use rune_codecs::{DecodeLimits, gif, png};
use rune_kit::syntax::{Highlighter, Paint, Syntax, lang_for_path};
use studio_core::code::{self, Part};
use studio_core::map::{Map, TileSet, is_tiled};
use studio_core::sprite::{self, SpriteFile};
use studio_core::{File, Kind, Picture, Pictured, Project, palette, pictures_in_tables};

use crate::art::Editor;
use crate::maps::MapEditor;
use crate::sound::Sound;
use crate::tiles::TilesEditor;

/// Text longer than this isn't something that somebody wrote.
const MOST_TEXT: u64 = 4_000_000;
/// Text longer than this is shown without colours, which take too long to find.
const MOST_COLORED: usize = 1_000_000;
/// A line longer than this wasn't written by hand, and is slow to draw with colours.
const LONGEST_COLORED: usize = 2_000;
/// Nor is a picture's file ever this long.
const MOST_PICTURE: u64 = 64_000_000;
/// Nor a sound's.
const MOST_SOUND: u64 = 200_000_000;

/// A file that is open, with what was read from it.
pub struct Opened {
    pub file: File,
    pub content: Content,
}

/// A line of a text, without what ends it.
#[derive(Debug, PartialEq)]
pub struct Line {
    pub words: String,
    /// What its parts are, in order. The rest of it is nothing special.
    pub parts: Vec<(Range<usize>, Syntax)>,
}

/// A text that can be shown as a page.
pub struct Page {
    pub text: Arc<str>,
    pub in_tables: Rc<Vec<Pictured>>,
}

/// What is shown of a file.
pub enum Content {
    Text {
        lines: Rc<Vec<Line>>,
        /// It as a page, if it is Markdown.
        page: Option<Page>,
        /// Whether it is a map that was made with Tiled.
        is_tiled: bool,
    },
    Picture {
        pixels: Pixels,
        width: u32,
        height: u32,
        colors: Vec<[u8; 4]>,
    },
    /// A picture that can be drawn on, or a sprite with layers and frames.
    Sprite(Box<Editor>),
    /// A map, with the sheets that its tiles are from.
    Map(Box<MapEditor>),
    /// What is known of the tiles in a picture.
    Tiles(Box<TilesEditor>),
    Sound(Sound),
    /// Nothing, and why.
    Nothing(String),
}

impl Content {
    /// Reads what it shows of other files again, where they have changed.
    pub fn look_again(&mut self) {
        match self {
            Content::Map(editor) => _ = editor.read_sheets(),
            Content::Tiles(editor) => editor.read_picture(),
            Content::Sprite(editor) => editor.look_for_tiles(),
            _ => {}
        }
    }
}

/// Reads a file of a project.
pub fn open(project: &Project, file: &File) -> Opened {
    let content = read(&project.place(file), file).unwrap_or_else(Content::Nothing);
    Opened { file: file.clone(), content }
}

fn read(path: &Path, file: &File) -> Result<Content, String> {
    let bytes = |most: u64| {
        if file.size > most {
            return Err(format!("It is {}, which is too much to show.", file.size()));
        }
        fs::read(path).map_err(|why| format!("It can't be read: {why}."))
    };
    let why = |why| format!("It can't be read: {why}.");
    match file.kind {
        Kind::Picture if file.is_sprite() => {
            let file = SpriteFile::read(&bytes(MOST_PICTURE)?).map_err(why)?;
            Ok(Content::Sprite(Box::new(Editor::of_file(file).at(path))))
        }
        Kind::Picture if file.is_png() => {
            let image = sprite::from_png(&bytes(MOST_PICTURE)?).map_err(why)?;
            Ok(Content::Sprite(Box::new(Editor::of_picture(image).at(path))))
        }
        Kind::Picture => {
            let picture =
                decode(&bytes(MOST_PICTURE)?).map_err(|why| format!("It can't be read: {why}."))?;
            let colors = palette(&picture);
            let Picture { width, height, pixels } = picture;
            Ok(Content::Picture {
                pixels: Pixels::from_rgba(width, height, pixels),
                width,
                height,
                colors,
            })
        }
        Kind::Sound if file.size > MOST_SOUND => {
            Err(format!("It is {}, which is too much to play.", file.size()))
        }
        Kind::Sound => Ok(Content::Sound(Sound::read(path.to_owned()))),
        Kind::Code | Kind::Data | Kind::Other => {
            let text =
                String::from_utf8(bytes(MOST_TEXT)?).map_err(|_| "It is not text.".to_owned())?;
            let beside = || path.parent().unwrap_or(path).to_owned();
            if file.is_map() {
                let map = Map::read(&text).map_err(why)?;
                return Ok(Content::Map(Box::new(MapEditor::new(map, beside()))));
            }
            if file.is_tiles() {
                let set = TileSet::read(&text).map_err(why)?;
                return Ok(Content::Tiles(Box::new(TilesEditor::new(set, beside()))));
            }
            let lines = Rc::new(lines(&text.replace('\t', "    "), &file.path));
            let page = file.is_page().then(|| Page {
                in_tables: Rc::new(pictures_in_tables(&text)),
                text: text.as_str().into(),
            });
            let is_tiled = file.kind == Kind::Data && is_tiled(&text);
            Ok(Content::Text { lines, page, is_tiled })
        }
    }
}

/// The lines of a text and what is in them. Its name says which language it is.
fn lines(text: &str, path: &str) -> Vec<Line> {
    let mut parts = if text.len() > MOST_COLORED { Vec::new() } else { parts(text, path) };
    parts.sort_by_key(|(range, _)| range.start);
    let (mut lines, mut next, mut start) = (Vec::new(), 0, 0);
    for whole in text.split_inclusive('\n') {
        let words = whole.trim_end_matches(['\n', '\r']);
        let end = start + words.len();
        // One that began in a line before, such as a long comment, goes on in this one.
        let mut inside = Vec::new();
        while let Some((range, kind)) = parts.get(next).filter(|(range, _)| range.start < end) {
            let (from, to) = (range.start.max(start), range.end.min(end));
            if from < to && words.len() <= LONGEST_COLORED {
                inside.push((from - start..to - start, *kind));
            }
            if range.end > end {
                break;
            }
            next += 1;
        }
        lines.push(Line { words: words.to_owned(), parts: inside });
        start += whole.len();
    }
    lines
}

pub fn parts(text: &str, path: &str) -> Vec<(Range<usize>, Syntax)> {
    if Kind::of(path) == Kind::Code {
        let kind = |part| match part {
            Part::Word => Syntax::Keyword,
            Part::Text => Syntax::String,
            Part::Value => Syntax::Number,
            Part::Called => Syntax::Function,
            Part::Class => Syntax::Type,
            Part::Comment => Syntax::Comment,
            Part::Mark => Syntax::Punctuation,
        };
        return code::parts(text).into_iter().map(|(range, part)| (range, kind(part))).collect();
    }
    // A map of Tiled is JSON by another name.
    let language = if path.ends_with(".tmj") { Some("json") } else { lang_for_path(path) };
    let Some(language) = language else { return Vec::new() };
    let found = Highlighter::builtin().highlight(Some(language), text);
    let kinds = found.iter().filter_map(|(range, paint)| match paint {
        Paint::Kind(kind) => Some((range.clone(), *kind)),
        Paint::Color(_) => None,
    });
    kinds.collect()
}

/// Reads a picture that a page shows.
pub fn picture(project: &Project, file: &File) -> Option<Picture> {
    let is_small = file.kind == Kind::Picture && file.size <= MOST_PICTURE;
    decode(&fs::read(is_small.then(|| project.place(file))?).ok()?).ok()
}

/// Reads a PNG, a JPEG or the first frame of a GIF.
fn decode(bytes: &[u8]) -> Result<Picture, String> {
    if bytes.starts_with(b"\x89PNG") {
        let it =
            png::decode_rgba8(bytes, DecodeLimits::default()).map_err(|why| why.to_string())?;
        return Ok(Picture { width: it.info.width, height: it.info.height, pixels: it.pixels });
    }
    if bytes.starts_with(b"\xff\xd8") {
        let it =
            rune_jpeg::decode_rgba8(bytes, Default::default()).map_err(|why| why.to_string())?;
        return Ok(Picture { width: it.info.width, height: it.info.height, pixels: it.pixels });
    }
    if bytes.starts_with(b"GIF8") {
        let done = gif::decode_first_frame_rgba8(bytes, DecodeLimits::default());
        let (_, it) = done.map_err(|why| why.to_string())?;
        return Ok(Picture {
            width: it.info.width.into(),
            height: it.info.height.into(),
            pixels: it.pixels,
        });
    }
    Err("it is not a PNG, JPEG or GIF picture".to_owned())
}
