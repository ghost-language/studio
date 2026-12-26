//! What is done to files in the list of them, the new tab, and the menus.

use std::collections::HashSet;

use rune::{MenuItem, TextEdit};

use studio_core::Changed;

use super::*;
use crate::explorer::{FileAct, Naming, Spot};
use crate::menus::{self, Line};
use crate::new_tab;

fn read(game: &Game, path: &str) -> String {
    fs::read_to_string(game.0.join(path)).unwrap_or_else(|_| format!("there is no {path}"))
}

fn words(window: &mut Runtime<App>, words: &str) {
    type_key(window, Key::Text(words.to_owned()));
    settle(window);
}

/// Presses a row with the other button, and chooses from the menu.
fn ask(window: &mut Runtime<App>, row: &str, name: &str) {
    let (x, y) = window.find(row).unwrap_or_else(|| panic!("there is no `{row}`"));
    window.secondary_down(x, y);
    window.secondary_up(x, y);
    settle(window);
    choose(window, name);
}

#[test]
fn a_file_is_made_where_its_name_is_typed() {
    let game = Game::new("made");
    let mut window = window(Some(&game));
    type_key(&mut window, Key::Command('n'));
    assert!(window.find("naming").is_some());
    words(&mut window, "player");
    type_key(&mut window, Key::Enter);
    assert_eq!(opened(&window), "player.gs");
    assert_eq!(read(&game, "player.gs"), "");
    assert!(window.find("naming").is_none());

    // Folders in the name are made, and are open then.
    type_key(&mut window, Key::Command('n'));
    words(&mut window, "enemies/slime.json");
    type_key(&mut window, Key::Enter);
    assert_eq!(opened(&window), "enemies/slime.json");
    assert_eq!(read(&game, "enemies/slime.json"), "{}\n");

    // The next goes beside it. What is there already can't be made again, and it is said why.
    type_key(&mut window, Key::Command('n'));
    words(&mut window, "slime.json");
    assert!(window.find("why not").is_some());
    type_key(&mut window, Key::Enter);
    assert!(window.find("naming").is_some());
    type_key(&mut window, Key::Escape);
    assert!(window.find("naming").is_none());
    assert!(window.find("why not").is_none());

    // What can't begin empty has questions of its own.
    window.update(|app, tx| app.begin_new(Some("resources".to_owned()), false, tx));
    settle(&mut window);
    words(&mut window, "coin.sprite");
    type_key(&mut window, Key::Enter);
    assert!(window.state.over == Some(Over::NewSprite));
    assert_eq!(window.state.typed.text, "coin");
    assert_eq!(window.state.sprites_folder(), "resources");
}

#[test]
fn the_menu_of_a_folder_makes_things_in_it() {
    let game = Game::new("inside");
    let mut window = window(Some(&game));
    let (x, y) = window.find("resources/").unwrap();
    window.secondary_down(x, y);
    window.secondary_up(x, y);
    settle(&mut window);
    assert!(window.find_by_role("menuitem", FileAct::Trash.title()).is_ok());
    choose(&mut window, "New");
    choose(&mut window, "Folder…");
    words(&mut window, "tiles");
    type_key(&mut window, Key::Enter);
    assert!(game.0.join("resources/tiles").is_dir());
    assert!(window.find("resources/tiles/").is_some());
}

#[test]
fn a_file_gets_another_name_and_what_names_it_follows() {
    let game = Game::new("renamed");
    let program = "import { Hero } from \"hero\";\nlet it = \"resources/hero.png\";\n";
    fs::write(game.0.join("main.gs"), program).unwrap();
    fs::write(game.0.join("hero.gs"), "class Hero {}\n").unwrap();
    let mut window = window(Some(&game));
    press_twice(&mut window, "main.gs");
    press_twice(&mut window, "hero.gs");
    ask(&mut window, "hero.gs", "Rename…");
    // The ending stays unless it is typed over.
    let typed = &window.state.explorer.typed;
    assert_eq!(&typed.text[typed.range().0..typed.range().1], "hero");
    words(&mut window, "knight");
    type_key(&mut window, Key::Enter);
    assert_eq!(window.state.problem, None);
    assert_eq!(tabs(&window), "main.gs [knight.gs]");
    assert!(read(&game, "main.gs").contains("from \"knight\""));
    assert!(!game.0.join("hero.gs").exists());

    // What is typed and not saved is changed as well, and still isn't saved.
    press(&mut window, "tab main.gs");
    window.update(|app, _| {
        let editor = app.text_mut().unwrap();
        editor.edit.set_selection(0, 0);
        editor.edit.insert("// mine\n");
    });
    window.update(|app, _| {
        app.put_into(&Spot::file("knight.gs"), "resources");
        assert_eq!(app.problem, None);
    });
    settle(&mut window);
    assert_eq!(tabs(&window), "[main.gs] knight.gs");
    let typed = window.state.text().unwrap().whole();
    assert!(typed.starts_with("// mine\n"), "{typed}");
    assert!(typed.contains("from \"resources/knight\""), "{typed}");
    assert!(window.state.tabs.all()[0].is_changed());

    // A folder takes everything in it along.
    window.update(|app, _| {
        app.save("main.gs");
        let to = studio_core::Move { from: "resources".into(), to: "art".into() };
        assert_eq!(app.put_elsewhere(to), Ok(()));
    });
    settle(&mut window);
    assert!(read(&game, "main.gs").contains("\"art/hero.png\""));
    assert_eq!(window.state.tabs.all()[1].path(), "art/knight.gs");
}

#[test]
fn a_file_is_copied_and_the_copy_is_named() {
    let game = Game::new("copied");
    let mut window = window(Some(&game));
    press(&mut window, "resources/");
    ask(&mut window, "resources/hero.png", "Duplicate");
    let copy = Spot::file("resources/hero-2.png");
    assert_eq!(window.state.explorer.naming, Some(Naming::Of(copy)));
    words(&mut window, "villain");
    type_key(&mut window, Key::Enter);
    let same = |path: &str| fs::read(game.0.join(path)).unwrap();
    assert_eq!(same("resources/hero.png"), same("resources/villain.png"));
    assert!(!game.0.join("resources/hero-2.png").exists());
}

#[test]
fn a_file_is_let_go_over_a_folder() {
    let game = Game::new("dropped");
    fs::write(game.0.join("hero.gs"), "class Hero {}\n").unwrap();
    let mut window = window(Some(&game));
    let ((x, y), (to_x, to_y)) =
        (window.find("hero.gs").unwrap(), window.find("resources/").unwrap());
    window.pointer_down(x, y);
    for part in 1..=10 {
        let part = part as f32 / 10.0;
        window.pointer_move(x + (to_x - x) * part, y + (to_y - y) * part);
        window.frame(1.0 / 60.0);
    }
    assert_eq!(window.state.explorer.over.as_deref(), Some("resources"));
    window.pointer_up(to_x, to_y);
    settle(&mut window);
    assert!(game.0.join("resources/hero.gs").is_file());
    assert_eq!(window.state.explorer.over, None);
    // The game starts with that one, wherever anybody puts it.
    assert!(!FileAct::Rename.can(&Spot::file("main.gs")));
    assert!(!window.state.can_go_into(&Spot::file("main.gs"), "resources"));
    assert!(!window.state.can_go_into(&Spot::folder("resources"), "resources"));
}

#[test]
fn files_from_elsewhere_are_taken_in_and_a_game_is_opened() {
    let (game, other) = (Game::new("takes"), Game::new("taken"));
    let mut window = window(Some(&game));
    window.update(|app, _| app.take_in(&[other.0.join("resources/hit.wav")], ""));
    settle(&mut window);
    assert_eq!(opened(&window), "hit.wav");
    window.update(|app, _| app.open_dropped(std::slice::from_ref(&other.0)));
    settle(&mut window);
    let folder = window.state.project.as_ref().unwrap().folder.clone();
    assert_eq!(folder, fs::canonicalize(&other.0).unwrap());
}

#[test]
fn what_is_thrown_away_has_no_tab() {
    let game = Game::new("thrown");
    fs::write(game.0.join("hero.gs"), "class Hero {}\n").unwrap();
    let mut window = window(Some(&game));
    press_twice(&mut window, "main.gs");
    press_twice(&mut window, "hero.gs");
    // The trash belongs to the system, so only what comes after it is tried.
    fs::remove_file(game.0.join("hero.gs")).unwrap();
    window.update(|app, _| app.is_thrown_away("hero.gs", Ok(())));
    settle(&mut window);
    assert_eq!(tabs(&window), "[main.gs]");
    assert!(window.find("hero.gs").is_none());
}

#[test]
fn a_new_tab_finds_what_is_to_be_opened_in_it() {
    let game = Game::new("new-tab");
    let mut window = window(Some(&game));
    press_twice(&mut window, "main.gs");
    type_key(&mut window, Key::Command('t'));
    assert_eq!(opened(&window), new_tab::PLACE);
    assert_eq!(window.state.tabs.all().len(), 2);
    // There is only one of them, and it isn't kept for the next time.
    type_key(&mut window, Key::Command('t'));
    assert_eq!(window.state.tabs.all().len(), 2);
    window.update(|app, _| app.keep_settings());
    assert_eq!(window.state.settings.tabs.len(), 1);

    words(&mut window, "hit");
    type_key(&mut window, Key::Enter);
    assert_eq!(tabs(&window), "main.gs [hit.wav]");

    // What has a tab already is gone to, and nothing empty is left behind.
    type_key(&mut window, Key::Command('t'));
    words(&mut window, "main");
    type_key(&mut window, Key::Enter);
    assert_eq!(tabs(&window), "[main.gs] hit.wav");
    press(&mut window, "new-tab");
    type_key(&mut window, Key::Command('w'));
    assert_eq!(window.state.tabs.all().len(), 2);

    type_key(&mut window, Key::Command('1'));
    assert_eq!(tabs(&window), "[main.gs] hit.wav");
    type_key(&mut window, Key::Command('9'));
    assert_eq!(tabs(&window), "main.gs [hit.wav]");
}

/// The menu bar of a Mac isn't there to try, but what it is made of is.
/// `build.rs` puts it there, and these tests are linked as the program is.
#[test]
#[cfg(target_os = "macos")]
fn a_mac_finds_the_name_of_the_app_in_the_program() {
    let place = concat!(env!("CARGO_MANIFEST_DIR"), "/../../resources/app/Info.plist");
    let names = fs::read(place).unwrap();
    let program = fs::read(std::env::current_exe().unwrap()).unwrap();
    assert!(program.windows(names.len()).any(|it| it == names));
}

#[test]
fn the_menu_bar_has_every_command_that_can_be_done() {
    let game = Game::new("menus");
    let mut window = window(Some(&game));
    press_twice(&mut window, "main.gs");
    let ids = |items: &[MenuItem<App>]| {
        fn all(items: &[MenuItem<App>], ids: &mut Vec<String>) {
            for it in items.iter().filter(|it| !it.is_separator()) {
                ids.push(it.item_id().to_owned());
                all(it.children().unwrap_or_default(), ids);
            }
        }
        let mut found = Vec::new();
        all(items, &mut found);
        found
    };
    let was = menus::all(&window.state);
    let found = ids(&menus::items(&was));
    let alone: HashSet<&String> = found.iter().collect();
    assert_eq!(alone.len(), found.len());

    // They say what can be done now, and do it.
    let save = |all: &[(&str, Vec<Line>)]| {
        let file = all.iter().find(|it| it.0 == "File").unwrap();
        file.1.iter().any(|it| matches!(it, Line::Do(Command::Save, _, true, _)))
    };
    assert!(!save(&was));
    window.update(|app, _| app.text_mut().unwrap().edit.insert("// new\n"));
    settle(&mut window);
    let now = menus::all(&window.state);
    assert!(save(&now));
    let items = menus::items(&now);
    let item = items.iter().find(|it| it.title() == "Save").unwrap();
    assert_eq!(item.location(), &rune::MenuLocation::Named("File".to_owned()));
    window.update(|app, tx| assert!(item.invoke(app, tx)));
    settle(&mut window);
    assert!(read(&game, "main.gs").contains("// new"));
    assert_eq!(menus::all(&window.state), was);

    // A sprite has a menu of its own while it is open.
    window.update(|app, _| app.open_and_keep("resources/hero.png"));
    settle(&mut window);
    assert!(menus::all(&window.state).iter().any(|it| it.0 == "Sprite"));
}

#[test]
fn letters_of_code_grow_and_shrink() {
    let game = Game::new("letters");
    let mut window = window(Some(&game));
    let size = |window: &Runtime<App>| Use::Code.style(&window.state.settings).size;
    let was = size(&window);
    type_key(&mut window, Key::Command('='));
    type_key(&mut window, Key::Command('='));
    assert_eq!(size(&window), was + 2.0);
    type_key(&mut window, Key::Command('-'));
    assert_eq!(size(&window), was + 1.0);
    type_key(&mut window, Key::Command('0'));
    assert_eq!(size(&window), was);
}

#[test]
fn everything_that_can_be_done_is_found_by_itself() {
    let game = Game::new("commands");
    let mut window = window(Some(&game));
    window.update(|app, tx| app.find_command(tx));
    settle(&mut window);
    window.state.typed = TextEdit::new("> new tab");
    settle(&mut window);
    type_key(&mut window, Key::Enter);
    assert_eq!(opened(&window), new_tab::PLACE);
}

/// A repository of the game's own, so that nothing of whoever runs this is touched.
#[test]
fn files_changed_since_the_last_commit_are_marked() {
    let game = Game::new("changed");
    let git = |words: &[&str]| {
        let mut git = std::process::Command::new("git");
        git.args(["-c", "user.name=Test", "-c", "user.email=test@example.com"]);
        git.args(["-c", "commit.gpgsign=false", "-C"]).arg(&game.0).args(words);
        assert!(git.output().expect("Git is there").status.success(), "{words:?}");
    };
    git(&["init", "-q"]);
    git(&["add", "."]);
    git(&["commit", "-qm", "All"]);
    fs::write(game.0.join("resources/new.gs"), "").unwrap();
    let mut window = window(Some(&game));
    let of = |app: &App, path: &str| app.comparing.of(path);
    wait_until(&mut window, "Git answers", |app| {
        of(app, "resources/new.gs") == Some(Changed::New) && of(app, "main.gs").is_none()
    });
    assert_eq!(window.state.comparing.within("resources"), Some(Changed::New));

    fs::write(game.0.join("main.gs"), "let x = 2;\n").unwrap();
    window.update(|app, _| app.catch_up());
    wait_until(&mut window, "Git answers again", |app| {
        of(app, "main.gs") == Some(Changed::Modified)
    });
    git(&["add", "."]);
    git(&["commit", "-qm", "More"]);
    window.update(|app, _| app.catch_up());
    wait_until(&mut window, "nothing is changed", |app| of(app, "main.gs").is_none());
}

#[test]
fn a_menu_closes_once_something_is_chosen() {
    let game = Game::new("chosen");
    let mut window = window(Some(&game));
    press(&mut window, "game");
    assert!(window.state.is_menu_open);
    choose(&mut window, "New Game…");
    assert!(!window.state.is_menu_open && window.find("typed").is_some());
    type_key(&mut window, Key::Escape);

    press(&mut window, "order");
    let [x, y, w, h] = window.find_by_role("menuitemradio", "Group by Type").unwrap().rect;
    window.pointer_down(x + w / 2.0, y + h / 2.0);
    window.pointer_up(x + w / 2.0, y + h / 2.0);
    settle(&mut window);
    assert!(!window.state.is_order_open && window.state.settings.is_by_type);
}
