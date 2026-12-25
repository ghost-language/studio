//! The picture of a game that is seen in the editor and has no window of its own.
//!
//! Pictures go another way than the lines of `link.rs`, as they are large. One that the editor
//! has no time for is left out, so neither side waits for the other.

use std::io::{self, BufReader, Read, Write};
use std::net::{Shutdown, TcpStream};
use std::sync::mpsc::{SyncSender, TrySendError, sync_channel};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;

/// The name in the environment of whether the game is seen in the editor.
pub const SCREEN: &str = "LUMEN_SCREEN";
/// What follows the word of whoever brings pictures.
pub(super) const BRINGS: &str = "screen";
/// The most pixels a side.
const MOST: u32 = 16_384;

/// What a game has drawn.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Picture {
    /// How wide it is, and how tall.
    pub size: [u32; 2],
    /// Its pixels, four bytes each, from the top.
    pub pixels: Vec<u8>,
}

/// The game's way to show itself in the editor.
pub struct Screen {
    send: SyncSender<Picture>,
}

impl Screen {
    /// Whether the editor asks for pictures instead of a window.
    pub fn is_wanted() -> bool {
        std::env::var_os(SCREEN).is_some()
    }

    /// Finds the editor that plays this game, which has to have heard of it through `Link`.
    pub fn find() -> io::Result<Screen> {
        let missing = || io::Error::new(io::ErrorKind::NotFound, "there is no editor");
        let given = std::env::var(super::link::ADDRESS).map_err(|_| missing())?;
        let (address, word) = given.split_once(' ').ok_or_else(missing)?;
        Screen::to(address, word)
    }

    pub(super) fn to(address: &str, word: &str) -> io::Result<Screen> {
        let mut stream = TcpStream::connect(address)?;
        _ = stream.set_nodelay(true);
        stream.write_all(format!("{word} {BRINGS}\n").as_bytes())?;
        let (send, pictures) = sync_channel::<Picture>(1);
        thread::Builder::new().name("screen".to_owned()).spawn(move || {
            for Picture { size: [width, height], pixels } in pictures {
                let head = [width.to_le_bytes(), height.to_le_bytes()].concat();
                if stream.write_all(&head).and_then(|()| stream.write_all(&pixels)).is_err() {
                    break;
                }
            }
            _ = stream.shutdown(Shutdown::Both);
        })?;
        Ok(Screen { send })
    }

    /// Shows a picture, unless the last one is still on its way. It says whether the editor is
    /// still there.
    pub fn show(&self, picture: Picture) -> bool {
        !matches!(self.send.try_send(picture), Err(TrySendError::Disconnected(_)))
    }
}

/// The last picture that a game has shown, and nobody has seen.
#[derive(Clone, Default)]
pub(super) struct Shown(Arc<Mutex<Option<Picture>>>);

impl Shown {
    pub fn take(&self) -> Option<Picture> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner).take()
    }

    /// Reads pictures for as long as they come.
    pub fn read(&self, mut from: BufReader<TcpStream>, wake: impl Fn()) {
        loop {
            let mut head = [0; 8];
            if from.read_exact(&mut head).is_err() {
                return;
            }
            let side = |at: usize| u32::from_le_bytes([0, 1, 2, 3].map(|it| head[at + it]));
            let size = [side(0), side(4)];
            if size.iter().any(|side| !(1..=MOST).contains(side)) {
                return;
            }
            let mut pixels = vec![0; size[0] as usize * size[1] as usize * 4];
            if from.read_exact(&mut pixels).is_err() {
                return;
            }
            let picture = Some(Picture { size, pixels });
            *self.0.lock().unwrap_or_else(PoisonError::into_inner) = picture;
            wake();
            // Nobody is left to see the next one.
            if Arc::strong_count(&self.0) == 1 {
                return;
            }
        }
    }
}
