//! Which files of a game were changed since its last commit, as Git says.
//!
//! Git is asked and never told anything, and a game that isn't in a repository has no changes.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::run::hide_terminal;

/// What was done to a file since the last commit.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Changed {
    /// It isn't in the last commit.
    New,
    /// It is another than in the last commit.
    Modified,
    /// Two versions of it are to be joined by hand.
    Conflict,
}

/// The changed files, by their paths in the game.
pub type Changes = BTreeMap<String, Changed>;

/// Asks Git what was changed in a folder. Nothing is changed where there is no repository, or no
/// Git.
pub fn changes(folder: &Path) -> Changes {
    let Some(git) = git() else { return Changes::new() };
    let ask = |words: &[&str]| {
        let mut command = Command::new(&git);
        // A repository can name a program of its own to look for changes. It isn't started, as a
        // game that somebody only looks at would run it.
        command.args(["-c", "core.fsmonitor=false", "--no-optional-locks", "-C"]).arg(folder);
        command.args(words).stdin(Stdio::null()).stderr(Stdio::null());
        hide_terminal(&mut command);
        let answer = command.output().ok().filter(|it| it.status.success())?;
        Some(String::from_utf8_lossy(&answer.stdout).into_owned())
    };
    // Paths are said from the folder of the repository, which the game can be deep in.
    let Some(inside) = ask(&["rev-parse", "--show-prefix"]) else { return Changes::new() };
    let status = ask(&["status", "--porcelain=v1", "-z", "--untracked-files=all", "--", "."]);
    read(&status.unwrap_or_default(), inside.trim_end_matches(['\n', '\r']))
}

/// Where Git is.
fn git() -> Option<PathBuf> {
    if !cfg!(target_os = "macos") {
        return Some(PathBuf::from("git"));
    }
    // An app that was opened from the Finder doesn't know of what Homebrew has.
    let brewed = ["/opt/homebrew/bin/git", "/usr/local/bin/git"].map(PathBuf::from);
    if let Some(git) = brewed.into_iter().find(|it| it.is_file()) {
        return Some(git);
    }
    // Without Apple's tools, `git` is a program that asks whether to install them.
    let mut tools = Command::new("/usr/bin/xcode-select");
    tools.arg("-p").stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    tools.status().is_ok_and(|it| it.success()).then(|| PathBuf::from("/usr/bin/git"))
}

/// Reads what `git status` says of the files in a folder of its repository.
fn read(status: &str, inside: &str) -> Changes {
    let mut all = Changes::new();
    let mut entries = status.split('\0');
    while let Some(entry) = entries.next() {
        let (Some(state), Some(path)) = (entry.get(..2), entry.get(3..)) else { continue };
        if state.contains(['R', 'C']) {
            // What it was called before comes after it.
            entries.next();
        }
        let changed = match state {
            "??" => Changed::New,
            "DD" | "AA" => Changed::Conflict,
            it if it.contains('U') => Changed::Conflict,
            it if it.ends_with('D') || it == "D " => continue,
            it if it.starts_with('A') => Changed::New,
            _ => Changed::Modified,
        };
        if let Some(path) = path.strip_prefix(inside) {
            all.insert(path.to_owned(), changed);
        }
    }
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_git_says_is_read() {
        let status = " M games/rpg/main.gs\0?? games/rpg/a b.gs\0A  games/rpg/new.gs\0\
                      R  games/rpg/now.gs\0games/rpg/before.gs\0 D games/rpg/gone.gs\0\
                      UU games/rpg/both.gs\0";
        let all: Vec<_> = read(status, "games/rpg/").into_iter().collect();
        let expected = [
            ("a b.gs", Changed::New),
            ("both.gs", Changed::Conflict),
            ("main.gs", Changed::Modified),
            ("new.gs", Changed::New),
            ("now.gs", Changed::Modified),
        ];
        assert_eq!(all, expected.map(|(path, it)| (path.to_owned(), it)));
        assert!(read("", "").is_empty());
    }

    #[test]
    fn a_folder_without_a_repository_has_no_changes() {
        assert!(changes(Path::new("/there/is/no/such/folder")).is_empty());
    }
}
