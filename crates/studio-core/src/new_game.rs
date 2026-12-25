//! Makes the folder of a new game.

use std::fs;
use std::path::{Path, PathBuf};

/// What a new game starts with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Start {
    /// The functions that Lumen calls, with nothing in them.
    Empty,
    /// Somebody to walk around with the arrow keys.
    Player,
}

impl Start {
    /// Every one, in the order they are offered.
    pub const ALL: [Start; 2] = [Start::Player, Start::Empty];

    /// What it is called.
    pub fn name(self) -> &'static str {
        match self {
            Start::Empty => "Empty",
            Start::Player => "Player",
        }
    }

    /// What is in it.
    pub fn about(self) -> &'static str {
        match self {
            Start::Empty => "An empty game loop",
            Start::Player => "A square you move with the arrow keys",
        }
    }

    fn program(self) -> &'static str {
        match self {
            Start::Empty => include_str!("../games/empty.gs"),
            Start::Player => include_str!("../games/player.gs"),
        }
    }
}

/// Why a game can't have this name, if it can't. It is the name of a folder on any system.
pub fn why_not(folder: &Path, name: &str) -> Option<String> {
    let name = name.trim();
    let wrong = |letter: &char| r#"/\:*?"<>|"#.contains(*letter) || letter.is_control();
    if name.is_empty() {
        return Some("enter a name".to_owned());
    }
    if let Some(letter) = name.chars().find(wrong) {
        return Some(format!("a name can't contain `{letter}`"));
    }
    if name.starts_with('.') || name.ends_with('.') {
        return Some("a name can't start or end with a dot".to_owned());
    }
    if folder.join(name).exists() {
        return Some(format!("`{name}` already exists in that folder"));
    }
    None
}

/// Makes a game in a folder, and answers where it is.
pub fn new_game(folder: &Path, name: &str, start: Start) -> Result<PathBuf, String> {
    if let Some(why) = why_not(folder, name) {
        return Err(why);
    }
    let game = folder.join(name.trim());
    let make = || {
        fs::create_dir_all(folder)?;
        // This fails if somebody else has made it since, so nothing is written over.
        fs::create_dir(&game)?;
        fs::write(game.join("main.gs"), start.program())
    };
    make().map_err(|why: std::io::Error| format!("can't create `{}`: {why}", game.display()))?;
    Ok(game)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Project;

    #[test]
    fn makes_a_game_and_writes_over_nothing() {
        let folder = std::env::temp_dir().join(format!("lumen-new-{}", std::process::id()));
        for start in Start::ALL {
            let game = new_game(&folder, &format!(" {} game ", start.name()), start).unwrap();
            assert_eq!(Project::open(&game).unwrap().files[0].path, "main.gs");
        }
        let why = new_game(&folder, "Empty game", Start::Player).unwrap_err();
        assert_eq!(why, "`Empty game` already exists in that folder");
        let is_empty = fs::read_to_string(folder.join("Empty game/main.gs")).unwrap();
        assert_eq!(is_empty, Start::Empty.program());
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn says_which_names_no_folder_can_have() {
        let why = |name| why_not(Path::new("/nowhere"), name);
        assert_eq!(why("Lamp & Moth 2"), None);
        assert_eq!(why("  ").unwrap(), "enter a name");
        assert_eq!(why("a/b").unwrap(), "a name can't contain `/`");
        assert_eq!(why("..").unwrap(), "a name can't start or end with a dot");
    }
}
