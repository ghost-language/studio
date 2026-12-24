//! Uses the window without having one.

use std::fs;
use std::path::PathBuf;

use rune::{Env, Key, KeyEvent, MagnifyEvent, Mods, Runtime, TextEdit, WheelEvent};
use rune_codecs::png;

use crate::camera::Camera;
use crate::files::Content;
use crate::studio::{Studio, Tab};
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
    let Content::Text(lines) = &window.state.opened.as_ref().unwrap().content else { panic!() };
    assert_eq!(**lines, ["let x = 1;", "    print(x);"]);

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
fn the_sidebar_and_the_panel_close_and_open() {
    let game = Game::new("closes");
    let mut window = window(Some(&game));
    for (close, open) in [("close-sidebar", "open-sidebar"), ("close-panel", "open-panel")] {
        assert!(window.find(open).is_none());
        press(&mut window, close);
        press(&mut window, open);
        assert!(window.find(close).is_some());
        assert!(window.find(open).is_none());
    }
}

#[test]
fn a_file_that_is_gone_is_closed_when_the_folder_is_read_again() {
    let game = Game::new("reads");
    let mut window = window(Some(&game));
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
    press(&mut window, "open-panel");
    assert_eq!(sides(&window), (false, true));
    press(&mut window, "open-sidebar");
    assert_eq!(sides(&window), (true, false));
}

/// A window that shows the picture of a game.
fn preview(game: &Game) -> Runtime<Studio> {
    let mut window = window(Some(game));
    window.on_key = Some(Studio::on_key);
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

    window.wheel_event(WheelEvent::new(-10.0, -20.0).at(x, y).precise(true));
    settle(&mut window);
    let moved = camera(&window).place();
    assert_eq!([moved[0] - after[0], moved[1] - after[1]], [-10.0, -20.0]);
    assert_eq!(camera(&window).zoom(), 32.0);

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
