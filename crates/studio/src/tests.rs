//! Uses the window without having one.

use std::fs;
use std::path::PathBuf;

use rune::{Env, Key, KeyEvent, MagnifyEvent, Mods, Runtime, TextEdit, WheelEvent};
use rune_codecs::png;
use rune_kit::syntax::Syntax;

use crate::camera::Camera;
use crate::files::Content;
use crate::studio::{Order, Studio, Tab};
use crate::view;

/// A small game, which is there for one test.
struct Game(PathBuf);

impl Game {
    fn new(name: &str) -> Game {
        let folder = std::env::temp_dir().join(format!("studio-app-{name}-{}", std::process::id()));
        fs::create_dir_all(folder.join("resources")).unwrap();
        fs::write(folder.join("main.gs"), "let x = 1;\n\tprint(x);\n").unwrap();
        fs::write(folder.join("resources/hit.wav"), "not a sound").unwrap();
        let pixels = [[255, 0, 0, 255], [0, 0, 255, 255], [0, 0, 0, 0], [255, 0, 0, 255]].concat();
        let picture = png::encode_rgba8(2, 2, &pixels).unwrap();
        fs::write(folder.join("resources/hero.png"), picture).unwrap();
        Game(folder)
    }
}

impl Drop for Game {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn window(game: Option<&Game>) -> Runtime<Studio> {
    let mut studio = Studio::start();
    if let Some(game) = game {
        studio.open_project(&game.0);
    }
    let mut window = Runtime::new(studio, view::window, (1200.0, 760.0), Env::new(true, 1.0));
    settle(&mut window);
    window
}

fn settle(window: &mut Runtime<Studio>) {
    for _ in 0..90 {
        window.frame(1.0 / 60.0);
    }
}

fn press(window: &mut Runtime<Studio>, key: &str) {
    let (x, y) = window.find(key).unwrap_or_else(|| panic!("there is no `{key}`"));
    window.pointer_down(x, y);
    window.pointer_up(x, y);
    settle(window);
}

fn opened(window: &Runtime<Studio>) -> &str {
    window.state.opened.as_ref().map_or("", |opened| &opened.file.path)
}

#[test]
fn starts_with_main_and_opens_what_is_pressed() {
    let game = Game::new("opens");
    let mut window = window(Some(&game));
    assert_eq!(opened(&window), "main.gs");
    let content = &window.state.opened.as_ref().unwrap().content;
    let Content::Text { lines, page: None } = content else { panic!() };
    assert_eq!(lines[0].words, "let x = 1;");
    let parts = [(0..3, Syntax::Keyword), (8..9, Syntax::Number), (9..10, Syntax::Punctuation)];
    assert!(parts.iter().all(|part| lines[0].parts.contains(part)));
    assert_eq!(lines[1].words, "    print(x);");
    assert!(lines[1].parts.contains(&(4..9, Syntax::Function)));

    // Its folder is closed to begin with.
    assert!(window.find("resources/hero.png").is_none());
    press(&mut window, "resources/");
    press(&mut window, "resources/hero.png");
    assert_eq!(opened(&window), "resources/hero.png");
    let content = &window.state.opened.as_ref().unwrap().content;
    let Content::Picture { width: 2, height: 2, colors, .. } = content else { panic!() };
    assert_eq!(colors[..], [[255, 0, 0, 255], [0, 0, 255, 255]]);
    assert!(window.find("picture").is_some());

    press(&mut window, "Colours");
    assert!(window.state.tab == Tab::Colors);
    press(&mut window, "#0000ff");
    assert_eq!(window.state.copied, Some([0, 0, 255, 255]));

    // A sound has no colours, so the panel goes back to what every file has.
    press(&mut window, "resources/hit.wav");
    assert!(window.state.tab == Tab::Details);
    assert!(matches!(window.state.opened.as_ref().unwrap().content, Content::Nothing(_)));
}

#[test]
fn lists_only_what_is_looked_for() {
    let game = Game::new("finds");
    let mut window = window(Some(&game));
    window.update(|studio, _| studio.find = TextEdit::new("hero"));
    settle(&mut window);
    assert!(window.find("resources/hero.png").is_some());
    assert!(window.find("resources/hit.wav").is_none());
}

#[test]
fn the_folders_of_a_file_that_is_opened_are_open() {
    let game = Game::new("folders");
    let mut window = window(Some(&game));
    window.update(|studio, _| studio.find = TextEdit::new("hit"));
    settle(&mut window);
    press(&mut window, "resources/hit.wav");
    window.update(|studio, _| studio.find = TextEdit::new(""));
    settle(&mut window);
    assert!(window.find("resources/hero.png").is_some());
    press(&mut window, "resources/");
    assert!(window.find("resources/hero.png").is_none());

    window.update(|studio, _| studio.order = Order::Kinds);
    settle(&mut window);
    assert!(window.find("resources/").is_none());
    assert!(window.find("resources/hero.png").is_some());
}

/// What is in the toolbar has to be where it was, also on the way.
#[test]
fn the_toolbar_stays_where_it_is_when_a_side_closes_or_opens() {
    let game = Game::new("still");
    let mut window = preview(&game);
    let keys = ["toggle-sidebar", "closer", "fit", "open-outside", "toggle-panel"];
    let places = |window: &Runtime<Studio>| keys.map(|key| window.find(key).unwrap());
    let before = places(&window);
    let sides = |window: &Runtime<Studio>| {
        (window.state.sidebar.is_open(), window.state.shown_panel().is_open())
    };
    for (key, after) in [
        ("toggle-panel", (true, false)),
        ("toggle-sidebar", (false, false)),
        ("toggle-panel", (false, true)),
        ("toggle-sidebar", (true, true)),
    ] {
        let (x, y) = window.find(key).unwrap();
        window.pointer_down(x, y);
        window.pointer_up(x, y);
        for _ in 0..60 {
            window.frame(1.0 / 60.0);
            for (key, (is, was)) in keys.iter().zip(places(&window).iter().zip(&before)) {
                let far = (is.0 - was.0).abs().max((is.1 - was.1).abs());
                assert!(far < 0.6, "`{key}` went from {was:?} to {is:?}");
            }
        }
        assert_eq!(sides(&window), after);
    }
}

#[test]
fn markdown_is_a_page_until_its_source_is_asked_for() {
    let game = Game::new("page");
    let links =
        "# Hi\n\n![Hero](resources/hero.png)\n\n| a |\n| --- |\n| ![Small](resources/hero.png) |\n";
    fs::write(game.0.join("README.md"), links).unwrap();
    let mut window = window(Some(&game));
    window.on_key = Some(Studio::on_key);
    press(&mut window, "README.md");
    assert!(window.find("README.md as a page").is_some());
    assert!(window.state.pictures.get("resources/hero.png").is_some_and(|it| it.image.is_ready()));
    assert!(window.state.pictures.get("../hero.png").is_none());

    type_key(&mut window, Key::Command('e'));
    assert!(window.find("README.md as a page").is_none());
    assert!(window.find("lines").is_some());
    type_key(&mut window, Key::Command('e'));
    assert!(window.find("README.md as a page").is_some());

    window.update(|studio, tx| studio.follow("no.png", tx));
    settle(&mut window);
    assert!(window.find("problem").is_some());
    window.update(|studio, tx| studio.follow("resources/hero.png", tx));
    settle(&mut window);
    assert_eq!(opened(&window), "resources/hero.png");
    assert!(window.find("problem").is_none());
}

#[test]
fn a_file_that_is_gone_is_closed_when_the_folder_is_read_again() {
    let game = Game::new("reads");
    let mut window = window(Some(&game));
    press(&mut window, "resources/");
    press(&mut window, "resources/hero.png");
    fs::remove_file(game.0.join("resources/hero.png")).unwrap();
    fs::write(game.0.join("world.gs"), "").unwrap();
    window.update(|studio, _| studio.read_again());
    settle(&mut window);
    assert_eq!(opened(&window), "");
    assert!(window.find("world.gs").is_some());
}

#[test]
fn says_why_a_folder_is_not_a_game_and_keeps_the_one_that_is_open() {
    let game = Game::new("keeps");
    let mut window = window(Some(&game));
    window.update(|studio, _| studio.open_project(&game.0.join("resources")));
    settle(&mut window);
    assert!(window.find("problem").is_some());
    assert_eq!(opened(&window), "main.gs");
}

#[test]
fn asks_for_a_game_when_there_is_none() {
    let mut window = window(None);
    assert!(window.find("welcome").is_some());
    press(&mut window, "theme");
    assert_eq!(window.state.is_dark, Some(false));
}

#[test]
fn a_narrow_window_shows_one_side_at_a_time() {
    let game = Game::new("narrow");
    let mut studio = Studio::start();
    studio.open_project(&game.0);
    let mut window = Runtime::new(studio, view::window, (660.0, 500.0), Env::new(true, 1.0));
    settle(&mut window);
    // A side that is closed stays in the tree, so this asks the state.
    let sides = |window: &Runtime<Studio>| {
        (window.state.sidebar.is_open(), window.state.shown_panel().is_open())
    };
    assert_eq!(sides(&window), (true, false));
    press(&mut window, "toggle-panel");
    assert_eq!(sides(&window), (false, true));
    press(&mut window, "toggle-sidebar");
    assert_eq!(sides(&window), (true, false));
}

/// A window that shows the picture of a game.
fn preview(game: &Game) -> Runtime<Studio> {
    let mut window = window(Some(game));
    window.on_key = Some(Studio::on_key);
    press(&mut window, "resources/");
    press(&mut window, "resources/hero.png");
    assert_eq!(opened(&window), "resources/hero.png");
    window
}

fn camera(window: &Runtime<Studio>) -> &Camera {
    window.state.camera.as_ref().unwrap()
}

fn type_key(window: &mut Runtime<Studio>, key: Key) {
    window.key(KeyEvent { key, mods: Mods::default() });
    settle(window);
}

#[test]
fn a_preview_is_drawn_larger_and_smaller() {
    let game = Game::new("zoom");
    let mut window = preview(&game);
    assert_eq!((camera(&window).zoom(), camera(&window).is_fitting()), (32.0, true));
    press(&mut window, "closer");
    assert_eq!(camera(&window).zoom(), 40.0);
    press(&mut window, "further");
    press(&mut window, "further");
    assert_eq!(camera(&window).zoom(), 24.0);
    press(&mut window, "actual-size");
    assert_eq!(camera(&window).zoom(), 1.0);
    press(&mut window, "fit");
    assert!(camera(&window).is_fitting());

    type_key(&mut window, Key::Command('-'));
    assert_eq!(camera(&window).zoom(), 24.0);
    type_key(&mut window, Key::Text("+".to_owned()));
    assert_eq!(camera(&window).zoom(), 32.0);
    type_key(&mut window, Key::Command('1'));
    assert_eq!(camera(&window).zoom(), 1.0);
    type_key(&mut window, Key::Text("0".to_owned()));
    assert!(camera(&window).is_fitting());
}

#[test]
fn a_preview_is_moved_and_follows_the_wheel() {
    let game = Game::new("pan");
    let mut window = preview(&game);
    let (x, y) = window.find("stage").unwrap();
    let before = camera(&window).place();
    window.pointer_down(x, y);
    settle(&mut window);
    window.pointer_move(x + 30.0, y + 12.0);
    settle(&mut window);
    assert!(camera(&window).is_held());
    window.pointer_up(x + 30.0, y + 12.0);
    settle(&mut window);
    let after = camera(&window).place();
    assert!(!camera(&window).is_held());
    assert_eq!([after[0] - before[0], after[1] - before[1]], [30.0, 12.0]);

    // With Shift, two fingers move it. Without, they zoom, and what is under them stays there.
    let shift = Mods { shift: true, ..Mods::default() };
    window.wheel_event(WheelEvent::new(-10.0, -20.0).at(x, y).precise(true).mods(shift));
    settle(&mut window);
    let moved = camera(&window).place();
    assert_eq!([moved[0] - after[0], moved[1] - after[1]], [-10.0, -20.0]);
    assert_eq!(camera(&window).zoom(), 32.0);
    for (down, is_larger) in [(60.0, true), (-60.0, false)] {
        let before = camera(&window).zoom();
        window.wheel_event(WheelEvent::new(3.0, down).at(x, y).precise(true));
        settle(&mut window);
        assert_eq!(camera(&window).zoom() > before, is_larger);
    }
    let back = camera(&window).place();
    assert!((camera(&window).zoom() - 32.0).abs() < 0.01);
    assert!((back[0] - moved[0]).abs() < 0.1 && (back[1] - moved[1]).abs() < 0.1);
    window.update(|studio, _| studio.camera.as_mut().unwrap().zoom_to(32.0, None));
    settle(&mut window);

    window.wheel_event(WheelEvent::new(0.0, 40.0).at(x, y));
    settle(&mut window);
    assert_eq!(camera(&window).zoom(), 40.0);
    window.magnify_event(MagnifyEvent::new(-0.5).at(x, y));
    settle(&mut window);
    assert_eq!(camera(&window).zoom(), 20.0);

    let before = camera(&window).place();
    type_key(&mut window, Key::Left);
    assert_eq!(camera(&window).place()[0] - before[0], 48.0);
}

#[test]
fn what_is_typed_to_find_a_file_does_not_move_a_preview() {
    let game = Game::new("typed");
    let mut window = preview(&game);
    press(&mut window, "find");
    for typed in ["1", "-", "0"] {
        type_key(&mut window, Key::Text(typed.to_owned()));
    }
    type_key(&mut window, Key::Left);
    assert_eq!(window.state.find.text, "1-0");
    assert!(camera(&window).is_fitting());
}

#[test]
fn a_picture_that_is_read_again_is_seen_from_the_same_place() {
    let game = Game::new("again");
    let mut window = preview(&game);
    press(&mut window, "closer");
    window.update(|studio, _| studio.read_again());
    settle(&mut window);
    assert_eq!(camera(&window).zoom(), 40.0);
    press(&mut window, "main.gs");
    assert!(window.state.camera.is_none());
    press(&mut window, "resources/hero.png");
    assert!(camera(&window).is_fitting());
}
