//! What the editor and a game that it plays tell each other.
//!
//! The editor listens at an address that only programs on the same machine can reach. The
//! game finds it in its environment, with a word that shows it is the game that was meant.
//! Each message is a line, whose parts have tabs between them.

use super::screen::{BRINGS, Picture, Shown};
use crate::game::Event;
use crate::input::BUTTONS;
use crate::keys;
use crate::panel::{Control, ControlKind};
use ghost_lang::host::Value;
use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hasher};
use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{Ipv4Addr, Shutdown, SocketAddr, TcpListener, TcpStream};
use std::sync::mpsc::{Receiver, SyncSender, channel, sync_channel};
use std::thread;
use std::time::Duration;

/// The name in the environment of where the editor listens.
pub const ADDRESS: &str = "LUMEN_EDITOR";

/// The most messages that wait to be sent. A side that doesn't read misses some, rather
/// than holding up the other.
const WAITING: usize = 512;

/// The longest that a message can be.
const LONGEST: u64 = 16 << 20;

/// A variable of a game, or a part of one.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct Place {
    /// The file that declares it.
    pub file: String,
    /// What leads to it: the name of a variable, a field in there, and so on. With nothing
    /// it is the file itself.
    pub path: Vec<String>,
}

/// What the editor tells a game.
#[derive(Clone, Debug, PartialEq)]
pub enum ToGame {
    /// These are looked at now, and nothing else. The game tells what they have whenever that
    /// changes.
    Look(Vec<Place>),
    /// Whether anybody looks at the panels.
    LookAtPanels(bool),
    /// Gives something another value.
    Set(Place, Value),
    /// Asks where the program says what something is at first.
    Find(Place),
    /// Runs a line of Ghost.
    Run(String),
    /// Something in a panel was changed: the name of the panel, the place in there, its
    /// label, and what it is now.
    Change(String, usize, String, Value),
    /// Something happened where the game is seen in the editor.
    Happened(Event),
}

/// What the pointer is while it is over a game that is seen in the editor.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Pointer {
    /// An arrow, as everywhere.
    #[default]
    Arrow,
    /// A hand, over what can be pressed.
    Hand,
    /// Nothing, as the game draws its own.
    Hidden,
    /// Held where it is, as the game only wants to know how far the mouse moves.
    Held,
}

/// What a game tells the editor.
#[derive(Clone, Debug, PartialEq)]
pub enum ToEditor {
    /// It has begun, maybe for another time. These are its files.
    Began(Vec<String>),
    /// What something has now.
    Has(Place, Vec<Row>),
    /// Its panels, each with its name and what is in there.
    Panels(Vec<(String, Vec<Control>)>),
    /// It goes on with these files as they are now. The lines are of statements that only
    /// run when the game begins.
    Reloaded(Vec<String>, Vec<(String, usize)>),
    /// These could not be used, and the game goes on as it was. Why is among what it prints.
    Refused(Vec<String>),
    /// What a line that was run came to, or `None` if it failed.
    Answered(Option<String>),
    /// Something was not changed, and why.
    NotSet(Place, String),
    /// Where the program says what something is at first, if it does.
    Found(Place, Option<Spot>),
    /// What a change in a panel has changed, of what the program says at first: the name of
    /// the panel, the label in there, and each variable with what it has now.
    Led(String, String, Vec<(Place, (Value, Spot))>),
    /// What the pointer is over it, if it is seen in the editor.
    Pointer(Pointer),
}

/// A variable, or a part of something, as the editor shows it.
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    /// What it is called.
    pub name: String,
    /// How it is shown.
    pub text: String,
    /// What it is, if that can be typed.
    pub value: Option<Value>,
    /// Whether there is more in there.
    pub has_parts: bool,
    /// Whether it can be changed.
    pub can_change: bool,
}

/// Where a value is written in a program.
#[derive(Clone, Debug, PartialEq)]
pub struct Spot {
    /// The file.
    pub file: String,
    /// Where it starts and ends, in bytes.
    pub range: [usize; 2],
    /// How it is written.
    pub text: String,
    /// What that is.
    pub value: Value,
}

// Lines

/// Something that is written as a few parts of a line, and read from them again.
trait Part: Sized {
    fn write(&self, out: &mut Vec<String>);
    fn read(parts: &mut dyn Iterator<Item = String>) -> Option<Self>;
}

impl Part for String {
    fn write(&self, out: &mut Vec<String>) {
        out.push(self.clone());
    }

    fn read(parts: &mut dyn Iterator<Item = String>) -> Option<String> {
        parts.next()
    }
}

macro_rules! plain {
    ($($type:ty)*) => {
        $(impl Part for $type {
            fn write(&self, out: &mut Vec<String>) {
                out.push(self.to_string());
            }

            fn read(parts: &mut dyn Iterator<Item = String>) -> Option<$type> {
                parts.next()?.parse().ok()
            }
        })*
    };
}

plain!(bool u8 usize i64 f64);

impl<T: Part> Part for Vec<T> {
    fn write(&self, out: &mut Vec<String>) {
        self.len().write(out);
        self.iter().for_each(|item| item.write(out));
    }

    fn read(parts: &mut dyn Iterator<Item = String>) -> Option<Vec<T>> {
        let count = usize::read(parts)?;
        (0..count).map(|_| T::read(parts)).collect()
    }
}

impl<T: Part> Part for Option<T> {
    fn write(&self, out: &mut Vec<String>) {
        self.is_some().write(out);
        self.iter().for_each(|item| item.write(out));
    }

    fn read(parts: &mut dyn Iterator<Item = String>) -> Option<Option<T>> {
        if bool::read(parts)? { T::read(parts).map(Some) } else { Some(None) }
    }
}

impl<A: Part, B: Part> Part for (A, B) {
    fn write(&self, out: &mut Vec<String>) {
        self.0.write(out);
        self.1.write(out);
    }

    fn read(parts: &mut dyn Iterator<Item = String>) -> Option<(A, B)> {
        Some((A::read(parts)?, B::read(parts)?))
    }
}

/// Of what a program can have only what has no parts, which is all that is ever sent.
impl Part for Value {
    fn write(&self, out: &mut Vec<String>) {
        let (kind, text) = match self {
            Value::Bool(value) => ("bool", value.to_string()),
            Value::Integer(value) => ("integer", value.to_string()),
            Value::Decimal(value) => ("decimal", value.to_string()),
            Value::String(text) => ("string", text.clone()),
            _ => ("null", String::new()),
        };
        out.extend([kind.to_owned(), text]);
    }

    fn read(parts: &mut dyn Iterator<Item = String>) -> Option<Value> {
        let (kind, text) = (parts.next()?, parts.next()?);
        Some(match &*kind {
            "bool" => Value::Bool(text.parse().ok()?),
            "integer" => Value::Integer(text.parse().ok()?),
            "decimal" => Value::Decimal(text.parse().ok()?),
            "string" => Value::String(text),
            _ => Value::Null,
        })
    }
}

macro_rules! parts {
    ($($type:ident { $($field:ident),* })*) => {
        $(impl Part for $type {
            fn write(&self, out: &mut Vec<String>) {
                $(self.$field.write(out);)*
            }

            fn read(parts: &mut dyn Iterator<Item = String>) -> Option<$type> {
                Some($type { $($field: Part::read(parts)?),* })
            }
        })*
    };
}

parts! {
    Place { file, path }
    Row { name, text, value, has_parts, can_change }
    Control { label, kind }
}

impl Part for Spot {
    fn write(&self, out: &mut Vec<String>) {
        self.file.write(out);
        self.range.iter().for_each(|end| end.write(out));
        self.text.write(out);
        self.value.write(out);
    }

    fn read(parts: &mut dyn Iterator<Item = String>) -> Option<Spot> {
        let (file, start, end) = (Part::read(parts)?, Part::read(parts)?, Part::read(parts)?);
        let (text, value) = (Part::read(parts)?, Part::read(parts)?);
        Some(Spot { file, range: [start, end], text, value })
    }
}

/// A message or a part of one, which starts with the word for which it is.
macro_rules! one_of {
    ($($type:ident { $($word:literal => $case:ident($($field:ident),*)),* $(,)? })*) => {
        $(impl Part for $type {
            fn write(&self, out: &mut Vec<String>) {
                match self {
                    $($type::$case($($field),*) => {
                        out.push($word.to_owned());
                        $($field.write(out);)*
                    })*
                }
            }

            fn read(parts: &mut dyn Iterator<Item = String>) -> Option<$type> {
                Some(match &*parts.next()? {
                    $($word => {
                        $(let $field = Part::read(parts)?;)*
                        $type::$case($($field),*)
                    })*
                    _ => return None,
                })
            }
        })*
    };
}

one_of! {
    ToGame {
        "look" => Look(places),
        "panels" => LookAtPanels(is_seen),
        "set" => Set(place, value),
        "find" => Find(place),
        "run" => Run(text),
        "change" => Change(panel, at, label, value),
        "happened" => Happened(event),
    }
    ToEditor {
        "began" => Began(files),
        "has" => Has(place, rows),
        "panels" => Panels(panels),
        "reloaded" => Reloaded(files, later),
        "refused" => Refused(files),
        "answered" => Answered(text),
        "not-set" => NotSet(place, why),
        "found" => Found(place, spot),
        "led" => Led(panel, label, changed),
        "pointer" => Pointer(pointer),
    }
}

/// Words that stand for something.
const POINTERS: [(&str, Pointer); 4] = [
    ("arrow", Pointer::Arrow),
    ("hand", Pointer::Hand),
    ("hidden", Pointer::Hidden),
    ("held", Pointer::Held),
];

fn named<T: Copy + PartialEq>(all: &[(&str, T)], name: &str) -> Option<T> {
    all.iter().find(|(known, _)| *known == name).map(|(_, it)| *it)
}

fn name<T: Copy + PartialEq>(all: &[(&'static str, T)], of: T) -> String {
    all.iter().find(|(_, it)| *it == of).map_or("", |(name, _)| *name).to_owned()
}

impl Part for Pointer {
    fn write(&self, out: &mut Vec<String>) {
        out.push(name(&POINTERS, *self));
    }

    fn read(parts: &mut dyn Iterator<Item = String>) -> Option<Pointer> {
        named(&POINTERS, &parts.next()?)
    }
}

impl Part for Event {
    fn write(&self, out: &mut Vec<String>) {
        let mut word = |word: &str| out.push(word.to_owned());
        match self {
            Event::Close => word("close"),
            Event::Key { name, is_down, is_repeat } => {
                word("key");
                word(name);
                [is_down, is_repeat].iter().for_each(|it| it.write(out));
            }
            Event::Typed(text) => {
                word("typed");
                text.write(out);
            }
            Event::Button { button, is_down, clicks } => {
                word("button");
                word(button.name());
                is_down.write(out);
                i64::from(*clicks).write(out);
            }
            Event::Moved { to, by } => {
                word("moved");
                to.map(|[x, y]| (x, y)).write(out);
                by.iter().for_each(|it| it.write(out));
            }
            Event::Wheel(by) => {
                word("wheel");
                by.iter().for_each(|it| it.write(out));
            }
            Event::Resized(size) => {
                word("resized");
                size.iter().for_each(|it| i64::from(*it).write(out));
            }
            Event::Focused(is_focused) => {
                word("focused");
                is_focused.write(out);
            }
        }
    }

    fn read(parts: &mut dyn Iterator<Item = String>) -> Option<Event> {
        Some(match &*parts.next()? {
            "close" => Event::Close,
            "key" => Event::Key {
                name: keys::find(&parts.next()?)?,
                is_down: Part::read(parts)?,
                is_repeat: Part::read(parts)?,
            },
            "typed" => Event::Typed(Part::read(parts)?),
            "button" => Event::Button {
                button: named(&BUTTONS, &parts.next()?)?,
                is_down: Part::read(parts)?,
                clicks: i64::read(parts)?.try_into().ok()?,
            },
            "moved" => Event::Moved {
                to: Option::<(f64, f64)>::read(parts)?.map(|(x, y)| [x, y]),
                by: [f64::read(parts)?, f64::read(parts)?],
            },
            "wheel" => Event::Wheel([f64::read(parts)?, f64::read(parts)?]),
            "resized" => {
                let mut side = || i64::read(parts)?.try_into().ok();
                Event::Resized([side()?, side()?])
            }
            "focused" => Event::Focused(Part::read(parts)?),
            _ => return None,
        })
    }
}

impl Part for ControlKind {
    fn write(&self, out: &mut Vec<String>) {
        let word = match self {
            ControlKind::Group => "group",
            ControlKind::Button => "button",
            ControlKind::Shown(_) => "shown",
            ControlKind::Text(_) => "text",
            ControlKind::Number(_) => "number",
            ControlKind::Toggle(_) => "toggle",
            ControlKind::Choice(..) => "choice",
            ControlKind::Color(_) => "color",
            ControlKind::Slider { .. } => "slider",
        };
        out.push(word.to_owned());
        match self {
            ControlKind::Group | ControlKind::Button => {}
            ControlKind::Shown(text) | ControlKind::Text(text) => text.write(out),
            ControlKind::Number(value) => value.write(out),
            ControlKind::Toggle(is_on) => is_on.write(out),
            ControlKind::Choice(chosen, all) => {
                chosen.write(out);
                all.write(out);
            }
            ControlKind::Color(channels) => channels.iter().for_each(|channel| channel.write(out)),
            ControlKind::Slider { value, least, most, step } => {
                [value, least, most, step].iter().for_each(|number| number.write(out));
            }
        }
    }

    fn read(parts: &mut dyn Iterator<Item = String>) -> Option<ControlKind> {
        Some(match &*parts.next()? {
            "group" => ControlKind::Group,
            "button" => ControlKind::Button,
            "shown" => ControlKind::Shown(Part::read(parts)?),
            "text" => ControlKind::Text(Part::read(parts)?),
            "number" => ControlKind::Number(Part::read(parts)?),
            "toggle" => ControlKind::Toggle(Part::read(parts)?),
            "choice" => ControlKind::Choice(Part::read(parts)?, Part::read(parts)?),
            "color" => {
                let mut channel = || u8::read(parts);
                ControlKind::Color([channel()?, channel()?, channel()?, channel()?])
            }
            "slider" => ControlKind::Slider {
                value: Part::read(parts)?,
                least: Part::read(parts)?,
                most: Part::read(parts)?,
                step: Part::read(parts)?,
            },
            _ => return None,
        })
    }
}

fn line(message: &impl Part) -> String {
    let mut parts = Vec::new();
    message.write(&mut parts);
    let escaped = parts.iter().map(|part| {
        part.replace('\\', "\\\\").replace('\t', "\\t").replace('\n', "\\n").replace('\r', "\\r")
    });
    escaped.collect::<Vec<_>>().join("\t") + "\n"
}

fn message<T: Part>(line: &str) -> Option<T> {
    let mut parts = line.trim_end_matches(['\n', '\r']).split('\t').map(|part| {
        let mut text = String::with_capacity(part.len());
        let mut characters = part.chars();
        while let Some(character) = characters.next() {
            text.push(match character {
                '\\' => match characters.next() {
                    Some('t') => '\t',
                    Some('n') => '\n',
                    Some('r') => '\r',
                    _ => '\\',
                },
                _ => character,
            });
        }
        text
    });
    T::read(&mut parts)
}

/// Reads lines for as long as they come.
fn read(mut lines: impl BufRead, tell: impl Fn(String) -> bool) {
    loop {
        let mut line = String::new();
        match lines.by_ref().take(LONGEST).read_line(&mut line) {
            Ok(1..) if line.ends_with('\n') => {}
            _ => return,
        }
        if !tell(line) {
            return;
        }
    }
}

/// Sends lines until nobody has any more.
fn write(mut to: TcpStream, lines: &Receiver<String>) {
    for line in lines {
        if to.write_all(line.as_bytes()).is_err() {
            break;
        }
    }
    _ = to.shutdown(Shutdown::Both);
}

// The game's end

/// A game's way to the editor.
pub struct Link {
    heard: Receiver<String>,
    say: SyncSender<String>,
}

impl Link {
    /// Finds the editor that plays this game, if one does.
    pub fn find() -> Option<Link> {
        let given = std::env::var(ADDRESS).ok()?;
        let (address, word) = given.split_once(' ')?;
        Link::to(address.parse().ok()?, word).ok()
    }

    fn to(address: SocketAddr, word: &str) -> io::Result<Link> {
        let mut stream = TcpStream::connect_timeout(&address, Duration::from_secs(2))?;
        _ = stream.set_nodelay(true);
        stream.write_all(format!("{word}\n").as_bytes())?;
        let (tell, heard) = channel();
        let (say, lines) = sync_channel(WAITING);
        let from = BufReader::new(stream.try_clone()?);
        thread::Builder::new().name("editor".to_owned()).spawn(move || {
            read(from, |line| tell.send(line).is_ok());
        })?;
        thread::Builder::new()
            .name("to the editor".to_owned())
            .spawn(move || write(stream, &lines))?;
        Ok(Link { heard, say })
    }

    /// What the editor said since this was last asked.
    pub fn heard(&self) -> Vec<ToGame> {
        // One that makes no sense is left out.
        self.heard.try_iter().filter_map(|line| message(&line)).collect()
    }

    /// Tells the editor something, and answers whether that is on its way.
    pub fn say(&self, message: &ToEditor) -> bool {
        self.say.try_send(line(message)).is_ok()
    }
}

// The editor's end

/// The editor's way to a game that it plays.
pub struct Desk {
    address: String,
    port: SocketAddr,
    heard: Receiver<String>,
    /// Lines to a game that may not be there yet.
    say: SyncSender<String>,
    shown: Shown,
}

impl Desk {
    /// Waits for a game, which has to be started with [`ADDRESS`] set to
    /// [`Desk::address`]. `wake` is called from another thread when there is something to
    /// hear.
    ///
    /// If the game `has_screen`, it is asked to bring pictures instead of opening a window, which
    /// needs [`SCREEN`](super::screen::SCREEN) in its environment too.
    pub fn open(has_screen: bool, wake: impl Fn() + Clone + Send + 'static) -> io::Result<Desk> {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
        let port = listener.local_addr()?;
        // The system gives every program other keys, which nobody else can know.
        let secret = [0, 1].map(|part: u8| {
            let mut hasher = RandomState::new().build_hasher();
            hasher.write_u8(part);
            hasher.finish()
        });
        let word = format!("{:016x}{:016x}", secret[0], secret[1]);
        let address = format!("{port} {word}");
        let (tell, heard) = channel();
        let (say, lines) = sync_channel(WAITING);
        let shown = Shown::default();
        let pictures = shown.clone();
        thread::Builder::new().name("game".to_owned()).spawn(move || {
            let Some((from, to)) = accept(&listener, &word) else { return };
            let writer = thread::Builder::new().name("to the game".to_owned());
            if writer.spawn(move || write(to, &lines)).is_err() {
                return;
            }
            if has_screen {
                let (wake, word) = (wake.clone(), format!("{word} {BRINGS}"));
                let screen = thread::Builder::new().name("screen".to_owned());
                _ = screen.spawn(move || {
                    if let Some((from, _)) = accept(&listener, &word) {
                        drop(listener);
                        pictures.read(from, wake);
                    }
                });
            } else {
                drop(listener);
            }
            read(from, |line| {
                let is_heard = tell.send(line).is_ok();
                wake();
                is_heard
            });
        })?;
        Ok(Desk { address, port, heard, say, shown })
    }

    /// What the game needs to find it.
    pub fn address(&self) -> &str {
        &self.address
    }

    /// What the game said since this was last asked.
    pub fn heard(&self) -> Vec<ToEditor> {
        // One that makes no sense is left out.
        self.heard.try_iter().filter_map(|line| message(&line)).collect()
    }

    /// What the game has drawn, if that is new.
    pub fn picture(&self) -> Option<Picture> {
        self.shown.take()
    }

    /// Tells the game something, and answers whether that is on its way. What is said
    /// before the game is there waits for it.
    pub fn say(&self, message: &ToGame) -> bool {
        self.say.try_send(line(message)).is_ok()
    }
}

impl Drop for Desk {
    fn drop(&mut self) {
        // If no game ever came, this ends the wait for one.
        _ = TcpStream::connect_timeout(&self.port, Duration::from_millis(100))
            .and_then(|stream| stream.shutdown(Shutdown::Both));
    }
}

/// The first that knows the word. Nobody else is listened to.
fn accept(listener: &TcpListener, word: &str) -> Option<(BufReader<TcpStream>, TcpStream)> {
    // A few tries are enough for a game, and few enough to guess nothing.
    for stream in listener.incoming().take(8) {
        let Ok(stream) = stream else { continue };
        _ = stream.set_nodelay(true);
        _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
        let mut from = BufReader::new(stream.try_clone().ok()?);
        let mut first = String::new();
        match from.by_ref().take(100).read_line(&mut first) {
            Ok(0) => return None,
            Ok(_) if first.trim_end() == word => {}
            _ => continue,
        }
        _ = stream.set_read_timeout(None);
        return Some((from, stream));
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::Button;
    use crate::live::screen::Screen;
    use std::fmt::Debug;
    use std::time::Instant;

    fn comes_back<T: Part + PartialEq + Debug>(sent: T) {
        assert_eq!(message::<T>(&line(&sent)).as_ref(), Some(&sent), "{:?}", line(&sent));
    }

    fn place() -> Place {
        Place { file: "main.gs".into(), path: vec!["player".into(), "a\tb\\n\n".into(), "".into()] }
    }

    #[test]
    fn every_message_comes_back_as_it_was() {
        let values = [
            Value::Null,
            Value::Bool(true),
            Value::Integer(-4),
            Value::Decimal(0.1),
            Value::Decimal(f64::INFINITY),
            Value::String("a \"b\"\r\n\\t".into()),
            Value::String(String::new()),
        ];
        values.iter().for_each(|value| comes_back(ToGame::Set(place(), value.clone())));
        comes_back(ToGame::Look(vec![place(), Place::default()]));
        comes_back(ToGame::Look(Vec::new()));
        comes_back(ToGame::LookAtPanels(true));
        comes_back(ToGame::Find(place()));
        comes_back(ToGame::Run("x = 1;\ny = 2;".into()));
        comes_back(ToGame::Change("Player".into(), 3, "Speed".into(), 4.into()));
        let events = [
            Event::Close,
            Event::Key { name: "Left Shift", is_down: true, is_repeat: false },
            Event::Typed("\u{e9}\t".into()),
            Event::Button { button: Button::Back, is_down: false, clicks: 2 },
            Event::Moved { to: Some([1.5, -2.0]), by: [0.5, 0.0] },
            Event::Moved { to: None, by: [0.5, 0.0] },
            Event::Wheel([0.0, -1.0]),
            Event::Resized([640, 480]),
            Event::Focused(true),
        ];
        events.into_iter().for_each(|event| comes_back(ToGame::Happened(event)));
        POINTERS.iter().for_each(|(_, it)| comes_back(ToEditor::Pointer(*it)));

        let rows = values.into_iter().map(|value| Row {
            name: "x".into(),
            text: "y".into(),
            value: Some(value),
            has_parts: true,
            can_change: false,
        });
        comes_back(ToEditor::Has(place(), rows.collect()));
        let kinds = vec![
            ControlKind::Group,
            ControlKind::Button,
            ControlKind::Shown("12".into()),
            ControlKind::Text(String::new()),
            ControlKind::Number(1.5),
            ControlKind::Toggle(false),
            ControlKind::Choice("a".into(), vec!["a".into(), "b".into()]),
            ControlKind::Color([1, 2, 3, 255]),
            ControlKind::Slider { value: 1.0, least: 0.0, most: 2.0, step: 0.01 },
        ];
        let kinds = kinds.into_iter().map(|kind| Control { label: "It".into(), kind });
        comes_back(ToEditor::Panels(vec![("Player".into(), kinds.collect())]));
        comes_back(ToEditor::Began(vec!["main.gs".into()]));
        comes_back(ToEditor::Reloaded(vec!["a.gs".into()], vec![("a.gs".into(), 4)]));
        comes_back(ToEditor::Refused(vec!["a.gs".into()]));
        comes_back(ToEditor::Answered(None));
        comes_back(ToEditor::Answered(Some("[1, 2]".into())));
        comes_back(ToEditor::NotSet(place(), "it is a constant".into()));
        comes_back(ToEditor::Found(place(), None));
        let spot = Spot {
            file: "a.gs".into(),
            range: [4, 9],
            text: "\"abc\"".into(),
            value: "abc".into(),
        };
        comes_back(ToEditor::Found(place(), Some(spot.clone())));
        comes_back(ToEditor::Led("A".into(), "B".into(), vec![(place(), (4.into(), spot))]));
        assert_eq!(message::<ToGame>("what\t1\n"), None);
        assert_eq!(message::<ToGame>("look\t4\tmain.gs\n"), None);
    }

    fn until<T>(what: impl Fn() -> Vec<T>) -> Vec<T> {
        let start = Instant::now();
        loop {
            let found = what();
            if !found.is_empty() || start.elapsed() > Duration::from_secs(10) {
                return found;
            }
            thread::sleep(Duration::from_millis(5));
        }
    }

    #[test]
    fn pictures_go_a_way_of_their_own() {
        let desk = Desk::open(true, || {}).unwrap();
        let (address, word) = desk.address().split_once(' ').unwrap();
        let game = Link::to(address.parse().unwrap(), word).unwrap();
        let screen = Screen::to(address, word).unwrap();
        let picture = Picture { size: [2, 1], pixels: vec![1, 2, 3, 4, 5, 6, 7, 8] };
        assert!(screen.show(picture.clone()));
        assert_eq!(until(|| Vec::from_iter(desk.picture())), std::slice::from_ref(&picture));
        assert!(game.say(&ToEditor::Pointer(Pointer::Hand)));
        assert_eq!(until(|| desk.heard()), [ToEditor::Pointer(Pointer::Hand)]);
        // Once the editor is gone the game hears of it.
        drop(desk);
        let is_there = || screen.show(picture.clone());
        let is_gone = || Vec::from_iter((!is_there()).then_some(()));
        assert_eq!(until(is_gone), [()]);
    }

    #[test]
    fn only_the_game_that_knows_the_word_is_heard() {
        let desk = Desk::open(false, || {}).unwrap();
        // This waits until there is a game.
        assert!(desk.say(&ToGame::LookAtPanels(true)));
        let (address, word) = desk.address().split_once(' ').unwrap();
        let address = address.parse().unwrap();
        let other = Link::to(address, "guess").unwrap();
        other.say(&ToEditor::Refused(Vec::new()));
        let game = Link::to(address, word).unwrap();
        assert_eq!(until(|| game.heard()), [ToGame::LookAtPanels(true)]);
        assert!(game.say(&ToEditor::Began(Vec::new())));
        assert_eq!(until(|| desk.heard()), [ToEditor::Began(Vec::new())]);
        assert!(other.heard().is_empty());
    }
}
