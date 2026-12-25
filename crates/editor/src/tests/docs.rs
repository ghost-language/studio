//! Reading the documentation beside a game.

use editor_core::OpenTab;
use rune::TextEdit;

use super::texts::{editing, put_caret, text};
use super::*;
use crate::docs::{docs, part_key};

const CANVAS: &str = "docs:lumen/reference/modules/canvas.md";

/// The page that is seen, and the part of it that something led to.
fn reading(window: &Runtime<App>) -> (String, Option<String>) {
    let reading = window.state.reading().expect("a page is open");
    let part =
        reading.page().zip(reading.part).and_then(|(doc, at)| doc.page.parts[at].name.clone());
    (reading.name().to_owned(), part)
}

fn key(window: &mut Runtime<App>, key: Key, shift: bool) {
    window.key(KeyEvent { key, mods: Mods { shift, ..Mods::default() } });
    settle(window);
}

/// Somebody asks in a program what a function does, reads on from there, and comes back.
#[test]
fn a_name_in_a_program_leads_to_its_page_and_back() {
    let (_game, mut window) = editing("docs-name");
    put_caret(&mut window, "canvas.setCol");
    key(&mut window, Key::Function(1), false);
    wait_until(&mut window, "the page opens", |app| app.reading().is_some());
    assert_eq!(reading(&window), ("lumen:canvas".to_owned(), Some("setColor".to_owned())));
    let part = docs().all[window.state.reading().unwrap().doc.unwrap()].part("setColor").unwrap();
    // It is seen, though it is far down.
    let (_, y) = window.find(&part_key(part)).expect("the part is drawn");
    assert!((60.0..400.0).contains(&y), "{y}");
    // The program is still open, and wasn't in the way of the page.
    assert_eq!(tabs(&window), "main.gs [canvas.md]");

    // A link leads on, in the same tab.
    window.update(|app, tx| app.follow("../classes/color.md", tx));
    settle(&mut window);
    assert_eq!(reading(&window), ("Color".to_owned(), None));
    assert_eq!(tabs(&window), "main.gs [color.md]");
    press(&mut window, "docs-back");
    assert_eq!(reading(&window).0, "lumen:canvas");
    press(&mut window, "docs-back");
    assert_eq!(text(&window).path, "main.gs");
    assert!(text(&window).text()[..text(&window).caret()[1]].ends_with("setCol"));
}

/// What comes with Lumen is made nowhere, so that going there leads to its page.
#[test]
fn what_is_made_nowhere_is_read_about() {
    let (_game, mut window) = editing("docs-made");
    put_caret(&mut window, "canvas.setCol");
    key(&mut window, Key::Function(12), false);
    wait_until(&mut window, "the page opens", |app| app.reading().is_some());
    assert_eq!(reading(&window).1.as_deref(), Some("setColor"));
}

#[test]
fn something_is_found_in_the_documentation() {
    let game = Game::new("docs-find");
    let mut window = window(Some(&game));
    key(&mut window, Key::Function(1), true);
    assert_eq!(window.state.typed.text, "?");
    window.state.typed = TextEdit::new("?filledCir");
    settle(&mut window);
    key(&mut window, Key::Enter, false);
    assert_eq!(reading(&window), ("lumen:canvas".to_owned(), Some("filledCircle".to_owned())));

    // It is found among everything else too, after what belongs to the game.
    window.state.typed = TextEdit::new("main");
    let found = view::palette::found(&window.state, &window.state.typed.text);
    assert!(matches!(&found[0], view::palette::Found::File(it) if it.path == "main.gs"));
    window.state.typed = TextEdit::new("getMousePo");
    assert!(view::palette::found(&window.state, &window.state.typed.text).is_empty());
    window.state.typed = TextEdit::new("getposition");
    let found = view::palette::found(&window.state, &window.state.typed.text);
    assert!(found.iter().any(|it| matches!(it, view::palette::Found::Doc(_))));
}

#[test]
fn every_page_is_in_the_list_and_can_be_seen() {
    let game = Game::new("docs-all");
    let mut window = window(Some(&game));
    press(&mut window, "docs");
    assert_eq!(reading(&window), ("Documentation".to_owned(), None));
    press(&mut window, "lumen/guides/first-game.md");
    assert_eq!(reading(&window).0, "Your first game");
    press(&mut window, "docs-home");
    let count = docs().all.len();
    for doc in 0..count {
        let spot = editor_core::docs::Spot { doc, part: None };
        window.update(|app, tx| app.read_about(spot, tx));
        window.frame(1.0 / 60.0);
        assert_eq!(reading(&window).0, docs().all[doc].page.title);
    }
    // Reading replaced one page with the next all the time.
    assert_eq!(window.state.tabs.all().len(), 2);
}

/// A page stays open when the game is read again, and is there the next time.
#[test]
fn a_page_stays_as_a_file_does() {
    let game = Game::new("docs-stays");
    let tab = |path: &str, is_shown| OpenTab { path: path.to_owned(), page: 0, is_shown };
    let settings = Settings {
        games: vec![game.0.canonicalize().unwrap()],
        tabs: vec![tab("main.gs", false), tab(CANVAS, true), tab("docs:gone.md", false)],
        ..Settings::default()
    };
    let mut window = window_with(settings, None, Some(&game));
    assert_eq!(tabs(&window), "main.gs [canvas.md]");
    fs::write(game.0.join("other.gs"), "").unwrap();
    window.update(|app, _| app.catch_up());
    settle(&mut window);
    assert_eq!(tabs(&window), "main.gs [canvas.md]");
    // It isn't a file, so that nothing can be done to one.
    assert!(!Command::OpenOutside.can(&window.state));
    window.update(|app, _| app.close_shown());
    window.update(|app, _| app.open_closed());
    settle(&mut window);
    assert_eq!(tabs(&window), "main.gs [canvas.md]");
    // The panel leads to what is on the page.
    press(&mut window, "to 1");
    assert_eq!(window.state.reading().unwrap().part, Some(1));
}

/// Every example can be copied, and the button says that it was.
#[test]
fn an_example_is_copied() {
    let game = Game::new("docs-copy");
    let mut window = window(Some(&game));
    window.update(|app, tx| {
        app.go_to_doc("docs:lumen/guides/first-game.md", 0..0, tx);
    });
    settle(&mut window);
    press(&mut window, "copy-example");
    assert!(window.state.example.0.starts_with("import \"lumen:canvas\";"));
    assert!(window.state.example.1.is_copied());
    wait_until(&mut window, "it is said for a while", |app| !app.example.1.is_copied());
}
