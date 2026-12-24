//! Reads the files that are shown.

use std::fs;
use std::path::Path;
use std::rc::Rc;

use rune::Pixels;
use rune_codecs::{DecodeLimits, gif, png};
use studio_core::{File, Kind, Picture, Project, palette};

/// Text longer than this isn't something that somebody wrote.
const MOST_TEXT: u64 = 4_000_000;
/// Nor is a picture's file ever this long.
const MOST_PICTURE: u64 = 64_000_000;

/// A file that is open, with what was read from it.
pub struct Opened {
    pub file: File,
    pub content: Content,
}

/// What is shown of a file.
pub enum Content {
    /// Its lines, without what ends them.
    Text(Rc<Vec<String>>),
    Picture {
        pixels: Pixels,
        width: u32,
        height: u32,
        colors: Vec<[u8; 4]>,
    },
    /// Nothing, and why.
    Nothing(String),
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
    match file.kind {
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
        Kind::Sound => Err("Sounds can't be shown or played here yet.".to_owned()),
        Kind::Code | Kind::Data | Kind::Other => {
            let text =
                String::from_utf8(bytes(MOST_TEXT)?).map_err(|_| "It is not text.".to_owned())?;
            Ok(Content::Text(Rc::new(
                text.lines().map(|line| line.replace('\t', "    ")).collect(),
            )))
        }
    }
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
