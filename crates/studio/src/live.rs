//! The game that runs, looked into and changed from here.
//!
//! The game tells what it has, and this keeps the last of it for the panel to show. What is
//! changed here is changed in the game only, until it is kept: then it is written into the
//! program, and the game goes on with that file as with any other that was saved.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::io;
use std::path::Path;
use std::time::{Duration, Instant};

use ghost_lang::host::Value;
use lumen::game::Event;
use lumen::live::link::{Desk, Place, Row, Spot, ToEditor, ToGame};
use lumen::live::screen::Picture;
use lumen::panel::{Control, ControlKind, literal};
use rune_kit::{Hsv, NumberFieldState};
use studio_core::{Edit, write_edits};

/// For how long something shows what it was changed to, before the game has said what it made of
/// that.
pub const HELD: Duration = Duration::from_millis(300);
/// The most parts of something that are listed.
const MOST: usize = 200;

/// The game that runs, or one that has ended and left something to keep.
pub struct Live {
    /// The way to it, until it has ended.
    desk: Option<Desk>,
    has_begun: bool,
    /// The files of its program. The first is the one it starts with.
    files: Vec<String>,
    /// What is open in the tree of its variables, and what was told of that.
    open: HashSet<Place>,
    rows: HashMap<Place, Vec<Row>>,
    panels: Vec<(String, Vec<Control>)>,
    /// What the game was asked to look at last, and whether at its panels.
    asked: Option<(Vec<Place>, bool)>,
    /// What was changed here, with what it was changed to, until it is known where that is
    /// written.
    changed: HashMap<Place, Value>,
    /// What the game has and its program doesn't.
    unkept: BTreeMap<Named, (Value, Spot)>,
    /// The variables that something in a panel changes.
    led: HashMap<(String, String), Vec<Place>>,
    /// What was just changed, and when.
    held: HashMap<String, (Value, Instant)>,
    /// What is typed into the numbers.
    pub numbers: HashMap<String, NumberFieldState>,
    /// The text that is being changed, with what it was before.
    pub typing: Option<(String, String)>,
    /// The colour that is being chosen.
    pub picking: Option<(String, Hsv)>,
}

/// A place that can be put in order.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Named(String, Vec<String>);

impl Named {
    fn of(place: &Place) -> Named {
        Named(place.file.clone(), place.path.clone())
    }

    fn place(&self) -> Place {
        Place { file: self.0.clone(), path: self.1.clone() }
    }
}

/// A row of the tree of variables.
pub struct Shown<'a> {
    pub place: Place,
    /// How many others it is in.
    pub depth: usize,
    pub is_open: bool,
    pub kind: ShownKind<'a>,
}

/// What a row of the tree is.
pub enum ShownKind<'a> {
    /// A file of the program.
    File,
    Variable(&'a Row),
    /// Some that aren't listed.
    More(usize),
}

/// A value that the program doesn't have yet.
pub struct Unkept {
    pub place: Place,
    /// What the variable is called.
    pub name: String,
    /// What the program says, and what the game has.
    pub from: String,
    pub to: String,
}

impl Live {
    /// Waits for a game, which brings pictures if it `has_screen`. `wake` is called when it has said something.
    pub fn new(has_screen: bool, wake: impl Fn() + Clone + Send + 'static) -> io::Result<Live> {
        Ok(Live {
            desk: Some(Desk::open(has_screen, wake)?),
            has_begun: false,
            files: Vec::new(),
            open: HashSet::new(),
            rows: HashMap::new(),
            panels: Vec::new(),
            asked: None,
            changed: HashMap::new(),
            unkept: BTreeMap::new(),
            led: HashMap::new(),
            held: HashMap::new(),
            numbers: HashMap::new(),
            typing: None,
            picking: None,
        })
    }

    /// The game starts again. What is open of its variables stays open.
    pub fn after(mut self, last: Option<Live>) -> Live {
        self.open = last.map(|live| live.open).unwrap_or_default();
        self
    }

    /// What the game needs in its environment.
    pub fn address(&self) -> &str {
        self.desk.as_ref().map_or("", Desk::address)
    }

    /// Whether the game has said that it is there.
    pub fn has_begun(&self) -> bool {
        self.has_begun
    }

    pub fn has_ended(&self) -> bool {
        self.desk.is_none()
    }

    /// The game has ended. What it was changed to can still be kept.
    pub fn end(&mut self) {
        self.desk = None;
        self.typing = None;
        self.picking = None;
        self.panels.clear();
        self.rows.clear();
    }

    pub fn panels(&self) -> &[(String, Vec<Control>)] {
        &self.panels
    }

    fn say(&self, message: &ToGame) -> bool {
        self.desk.as_ref().is_some_and(|desk| desk.say(message))
    }

    /// Reads what the game has said. What is left is for the rest of the app.
    pub fn listen(&mut self) -> Option<Vec<ToEditor>> {
        let heard = self.desk.as_ref().map(Desk::heard).unwrap_or_default();
        let was_holding = self.is_holding();
        self.held.retain(|_, (_, since)| since.elapsed() < HELD);
        if heard.is_empty() && was_holding == self.is_holding() {
            return None;
        }
        Some(heard.into_iter().filter_map(|message| self.hear(message)).collect())
    }

    /// Takes in what the game has said, or answers it if it is for the rest of the app.
    pub fn hear(&mut self, message: ToEditor) -> Option<ToEditor> {
        match message {
            ToEditor::Began(files) => {
                self.has_begun = true;
                let main = files.first().cloned().unwrap_or_default();
                self.files.clone_from(&files);
                self.open.insert(Place { file: main, path: Vec::new() });
                self.rows.clear();
                self.panels.clear();
                self.unkept.clear();
                self.changed.clear();
                self.led.clear();
                self.held.clear();
                return Some(ToEditor::Began(files));
            }
            ToEditor::Has(place, rows) => {
                self.rows.insert(place, rows);
            }
            ToEditor::Panels(panels) => self.panels = panels,
            ToEditor::Found(place, spot) => self.found(place, spot),
            ToEditor::Led(panel, label, changes) => {
                let places = changes.iter().map(|(place, _)| place.clone()).collect();
                self.led.insert((panel, label), places);
                for (place, (value, spot)) in changes {
                    self.differs(&place, value, spot);
                }
            }
            ToEditor::Reloaded(files, later) => {
                // What was found in the files may be somewhere else now.
                for place in self.unkept.keys() {
                    self.say(&ToGame::Find(place.place()));
                }
                return Some(ToEditor::Reloaded(files, later));
            }
            other => return Some(other),
        }
        None
    }

    /// Whether something is shown that the game hasn't answered yet.
    pub fn is_holding(&self) -> bool {
        !self.held.is_empty()
    }

    fn found(&mut self, place: Place, spot: Option<Spot>) {
        let named = Named::of(&place);
        let known = self.unkept.remove(&named).map(|(value, _)| value);
        let value = self.changed.remove(&place).or(known);
        if let (Some(value), Some(spot)) = (value, spot) {
            self.differs(&place, value, spot);
        }
    }

    /// The game has a value. If the program has another, that can be kept.
    fn differs(&mut self, place: &Place, value: Value, spot: Spot) {
        let named = Named::of(place);
        if is_same(&value, &spot.value) || literal(&value).is_none() {
            self.unkept.remove(&named);
        } else {
            self.unkept.insert(named, (value, spot));
        }
    }

    /// Asks for what is seen, if that isn't what was asked for last.
    pub fn look(&mut self, is_seen: bool) {
        if !self.has_begun || self.has_ended() {
            return;
        }
        let places = if is_seen {
            let shown = self.tree();
            shown.into_iter().filter(|it| it.is_open).map(|it| it.place).collect()
        } else {
            Vec::new()
        };
        let wanted = (places, is_seen);
        if self.asked.as_ref() == Some(&wanted) {
            return;
        }
        let was_seen = self.asked.as_ref().is_some_and(|(_, was_seen)| *was_seen);
        let is_said = self.say(&ToGame::Look(wanted.0.clone()))
            && (was_seen == is_seen || self.say(&ToGame::LookAtPanels(is_seen)));
        // What couldn't be sent is sent the next time.
        self.asked = is_said.then_some(wanted);
    }

    /// The rows of the tree of variables.
    pub fn tree(&self) -> Vec<Shown<'_>> {
        let mut rows = Vec::new();
        for file in &self.files {
            let place = Place { file: file.clone(), path: Vec::new() };
            // A program of one file needs no row for it.
            if self.files.len() == 1 {
                self.add_parts(&place, 0, &mut rows);
                // It is looked at all the same.
                rows.insert(0, Shown { place, depth: 0, is_open: true, kind: ShownKind::File });
                break;
            }
            let is_open = self.open.contains(&place);
            rows.push(Shown { place: place.clone(), depth: 0, is_open, kind: ShownKind::File });
            if is_open {
                self.add_parts(&place, 1, &mut rows);
            }
        }
        rows
    }

    fn add_parts<'a>(&'a self, of: &Place, depth: usize, rows: &mut Vec<Shown<'a>>) {
        let Some(parts) = self.rows.get(of) else { return };
        for part in parts.iter().take(MOST) {
            let mut place = of.clone();
            place.path.push(part.name.clone());
            let is_open = part.has_parts && self.open.contains(&place);
            rows.push(Shown {
                place: place.clone(),
                depth,
                is_open,
                kind: ShownKind::Variable(part),
            });
            if is_open {
                self.add_parts(&place, depth + 1, rows);
            }
        }
        if let Some(more) = parts.len().checked_sub(MOST).filter(|more| *more > 0) {
            let kind = ShownKind::More(more);
            rows.push(Shown { place: of.clone(), depth, is_open: false, kind });
        }
    }

    /// Whether the program has only one file, whose row isn't shown.
    pub fn is_one_file(&self) -> bool {
        self.files.len() == 1
    }

    /// Opens something in the tree, or closes it.
    pub fn toggle(&mut self, place: &Place) {
        if !self.open.remove(place) {
            self.open.insert(place.clone());
        }
    }

    // Changing

    /// What something is shown as: what the game has, or what it was just changed to.
    pub fn shown<'a>(&'a self, key: &str, value: &'a Value) -> &'a Value {
        self.held.get(key).map_or(value, |(value, _)| value)
    }

    /// Changes a variable.
    pub fn set(&mut self, place: &Place, value: Value) {
        self.held.insert(key(place), (value.clone(), Instant::now()));
        self.changed.insert(place.clone(), value.clone());
        self.say(&ToGame::Set(place.clone(), value));
    }

    /// Changes something in a panel.
    pub fn change(&mut self, panel: &str, at: usize, label: &str, value: Value) {
        self.held.insert(control_key(panel, at), (value.clone(), Instant::now()));
        self.say(&ToGame::Change(panel.to_owned(), at, label.to_owned(), value));
    }

    /// What the game has drawn, if that is new.
    pub fn picture(&self) -> Option<Picture> {
        self.desk.as_ref().and_then(Desk::picture)
    }

    /// Tells the game of a key or the mouse.
    pub fn happened(&self, event: Event) {
        self.say(&ToGame::Happened(event));
    }

    /// Runs a line of Ghost.
    pub fn run(&self, line: &str) -> bool {
        self.say(&ToGame::Run(line.to_owned()))
    }

    // Keeping

    /// What the game has and the program doesn't.
    pub fn unkept(&self) -> impl Iterator<Item = Unkept> {
        self.unkept.iter().map(|(named, (value, spot))| Unkept {
            place: named.place(),
            name: named.1.join("."),
            from: spot.text.clone(),
            to: literal(value).unwrap_or_default(),
        })
    }

    pub fn has_unkept(&self) -> bool {
        !self.unkept.is_empty()
    }

    /// The same, of what something in a panel changes.
    pub fn unkept_by(&self, panel: &str, label: &str) -> Vec<Place> {
        let led = self.led.get(&(panel.to_owned(), label.to_owned()));
        let is_unkept = |place: &&Place| self.unkept.contains_key(&Named::of(place));
        led.into_iter().flatten().filter(is_unkept).cloned().collect()
    }

    /// Writes what the game has into its program: some of it, or all.
    pub fn keep(&mut self, folder: &Path, places: Option<&[Place]>) -> Result<(), String> {
        let is_meant = |named: &Named| places.is_none_or(|all| all.contains(&named.place()));
        let mut edits: Vec<Edit> = Vec::new();
        for (_, (value, spot)) in self.unkept.iter().filter(|(named, _)| is_meant(named)) {
            let Some(new) = literal(value) else { continue };
            let range = spot.range[0]..spot.range[1];
            // Two instances have what their class says once.
            if !edits.iter().any(|edit| edit.file == spot.file && edit.range == range) {
                edits.push(Edit { file: spot.file.clone(), range, old: spot.text.clone(), new });
            }
        }
        write_edits(folder, &edits)?;
        // The last goes first, or one that was moved could seem to be after another.
        edits.sort_by_key(|edit| std::cmp::Reverse(edit.range.start));
        self.unkept.retain(|named, (_, spot)| {
            let mut range = spot.range[0]..spot.range[1];
            let is_written = edits.iter().any(|edit| edit.file == spot.file && edit.range == range);
            for edit in &edits {
                range = edit.moved(&spot.file, &range);
            }
            spot.range = [range.start, range.end];
            !is_meant(named) && !is_written
        });
        Ok(())
    }

    /// Gives the game what its program says again.
    pub fn put_back(&mut self) {
        for (named, (_, spot)) in std::mem::take(&mut self.unkept) {
            if !self.has_ended() {
                self.set(&named.place(), spot.value);
            }
        }
    }
}

/// Whether two values are the same for a program, which has only one sort of number.
fn is_same(one: &Value, other: &Value) -> bool {
    match (one, other) {
        (Value::Integer(a), Value::Decimal(b)) | (Value::Decimal(b), Value::Integer(a)) => {
            *a as f64 == *b
        }
        _ => one == other,
    }
}

/// A number as a program would have it, without a point that it doesn't need.
pub fn number(value: f64) -> Value {
    if value.fract() == 0.0 && value.abs() < 1e15 {
        Value::Integer(value as i64)
    } else {
        Value::Decimal(value)
    }
}

/// The key of a variable's row.
pub fn key(place: &Place) -> String {
    format!("variable {}/{}", place.file, place.path.join("/"))
}

/// The key of something in a panel.
pub fn control_key(panel: &str, at: usize) -> String {
    format!("control {panel}/{at}")
}

/// What something in a panel has, if it is one value.
pub fn value_of(kind: &ControlKind) -> Option<Value> {
    Some(match kind {
        ControlKind::Slider { value, .. } | ControlKind::Number(value) => Value::Decimal(*value),
        ControlKind::Toggle(is_on) => Value::Bool(*is_on),
        ControlKind::Text(text) | ControlKind::Choice(text, _) => Value::String(text.clone()),
        ControlKind::Color(channels) => lumen::live::color(*channels),
        ControlKind::Group | ControlKind::Shown(_) | ControlKind::Button => return None,
    })
}

/// What a game says of itself, for a picture of the window and for tests.
pub fn sample() -> Option<Live> {
    let row = |name: &str, value: Value| Row {
        name: name.into(),
        text: literal(&value).unwrap_or_default(),
        value: Some(value),
        has_parts: false,
        can_change: true,
    };
    let whole = |name: &str, text: &str| Row {
        name: name.into(),
        text: text.into(),
        value: None,
        has_parts: true,
        can_change: false,
    };
    let place = |path: &[&str]| Place {
        file: "main.gs".into(),
        path: path.iter().map(|&name| name.into()).collect(),
    };
    let spot = |value: Value| Spot {
        file: "player.gs".into(),
        range: [0, 1],
        text: literal(&value).unwrap_or_default(),
        value,
    };
    let control = |label: &str, kind| Control { label: label.into(), kind };
    let speed = ControlKind::Slider { value: 150.0, least: 0.0, most: 300.0, step: 1.0 };
    let modes = ["walking", "swimming", "flying"].map(str::to_owned).to_vec();
    let player = vec![
        control("Speed", speed),
        control("Jump", ControlKind::Number(4.5)),
        control("Can't be hurt", ControlKind::Toggle(true)),
        control("Name", ControlKind::Text("Aldric".into())),
        control("Moves by", ControlKind::Choice("walking".into(), modes)),
        control("Glow", ControlKind::Color([249, 176, 76, 255])),
        control("Steps", ControlKind::Shown("1284".into())),
        control("Back to the start", ControlKind::Button),
    ];
    let mut live = Live::new(false, || {}).ok()?;
    let changed = place(&["player", "speed"]);
    for message in [
        ToEditor::Began(vec!["main.gs".into(), "player.gs".into()]),
        ToEditor::Panels(vec![("Player".into(), player)]),
        ToEditor::Has(
            place(&[]),
            vec![
                row("lives", 3.into()),
                row("title", "Lamp and Moth".into()),
                row("isNight", true.into()),
                whole("player", "Player"),
                whole("enemies", "[Moth, Moth, Bat]"),
            ],
        ),
        ToEditor::Has(
            place(&["player"]),
            vec![row("x", 212.5.into()), row("y", 96.into()), row("speed", 150.into())],
        ),
        ToEditor::Led(
            "Player".into(),
            "Speed".into(),
            vec![(changed, (150.into(), spot(100.into())))],
        ),
        ToEditor::Led(
            "Player".into(),
            "Jump".into(),
            vec![(place(&["player", "jump"]), (4.5.into(), spot(3.into())))],
        ),
    ] {
        live.hear(message);
    }
    live.toggle(&place(&["player"]));
    Some(live)
}
