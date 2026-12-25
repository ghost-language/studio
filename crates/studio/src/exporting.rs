//! Making one file of a game, which others play without Lumen.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::thread;

use rune::{FileDialogOptions, Tx};
use studio_core::export_game;

use crate::app::App;

/// How such a file ends, which says to each system that it is a program.
const ENDING: &str = if cfg!(target_os = "macos") { ".app" } else { std::env::consts::EXE_SUFFIX };

/// An export, from when it begins until somebody has read how it went.
pub enum Exported {
    Running { to: PathBuf, answer: Receiver<Result<(), String>> },
    Done(PathBuf),
    Failed(String),
}

impl App {
    /// Asks where the game is to go, and makes it.
    pub fn ask_for_export(&mut self, tx: &mut Tx) {
        let Some(project) = &self.project else { return };
        let options = FileDialogOptions {
            title: "Export Game".to_owned(),
            // Inside its own folder it would be part of the game the next time.
            directory: project.folder.parent().map(Path::to_owned),
            file_name: Some(format!("{}{ENDING}", project.name)),
            ..FileDialogOptions::default()
        };
        tx.save_file(options, |app: &mut App, answer, _| match answer {
            Ok(Some(path)) => app.export_to(path),
            Ok(None) => {}
            Err(why) => {
                app.export = Some(Exported::Failed(format!("can't open the file dialog: {why}")))
            }
        });
    }

    pub fn export_to(&mut self, to: PathBuf) {
        let Some(folder) = self.project.as_ref().map(|it| it.folder.clone()) else { return };
        // What is seen is what is exported.
        self.save_all();
        let lumen = match self.small_lumen() {
            Ok(lumen) => lumen,
            Err(why) => return self.export = Some(Exported::Failed(why)),
        };
        let (tell, answer) = channel();
        let (target, waker) = (to.clone(), self.waker());
        thread::spawn(move || {
            // Nobody listens any more once the window is closed.
            _ = tell.send(export_game(&lumen, &folder, &target));
            if let Some(waker) = waker {
                waker();
            }
        });
        self.export = Some(Exported::Running { to, answer });
    }

    /// The `lumen` that a game is made with: the one that games run with, if another was chosen, and
    /// otherwise the one that comes with the app. The app itself would put the editor in the game.
    fn small_lumen(&self) -> Result<PathBuf, String> {
        if let Some(lumen) = &self.settings.lumen {
            return Ok(lumen.clone());
        }
        let own = std::env::current_exe().map_err(|why| format!("can't find Lumen: {why}"))?;
        let name = format!("lumen{}", std::env::consts::EXE_SUFFIX);
        let beside = own.with_file_name(name);
        if beside.is_file() {
            return Ok(beside);
        }
        Err(format!(
            "can't find `{}`, which is needed to export games. Reinstall Lumen Studio, or run \
             `cargo build -p lumen` if you built it yourself",
            beside.display()
        ))
    }

    /// Whether the export has ended since this was asked last.
    pub fn follow_export(&mut self) -> bool {
        let Some(Exported::Running { to, answer }) = &self.export else { return false };
        let ended = match answer.try_recv() {
            Err(TryRecvError::Empty) => return false,
            Err(TryRecvError::Disconnected) => Err("the export stopped unexpectedly".to_owned()),
            Ok(ended) => ended,
        };
        self.export = Some(match ended {
            Ok(()) => Exported::Done(to.clone()),
            Err(why) => Exported::Failed(why),
        });
        true
    }

    /// Puts away what is said of an export. One that runs goes on, and is told of once it is done.
    pub fn end_export(&mut self) {
        if !matches!(self.export, Some(Exported::Running { .. })) {
            self.export = None;
        }
    }

    /// Shows the exported game in the system's own list of files.
    pub fn reveal_export(&mut self, tx: &mut Tx) {
        if let Some(Exported::Done(to)) = &self.export {
            let shown = tx.reveal_path(to);
            self.export = shown
                .err()
                .map(|why| Exported::Failed(format!("can't show the exported file: {why}")));
        }
    }
}
