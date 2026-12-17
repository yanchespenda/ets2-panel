//! Installing the plugin DLL into the game.

use crate::game::Game;
use std::fs::{self, OpenOptions};
use std::io;
use std::path::Path;

pub const DLL: &str = "ets2_panel_plugin.dll";

#[derive(Debug, PartialEq)]
pub enum Status {
    Missing,
    /// Installed, but not the same file as the one shipped with this server.
    Different,
    Current,
}

pub fn install(game: &Game, source: &Path) -> Result<(), String> {
    refuse_if_running(game)?;
    let dll = fs::read(source).map_err(|e| format!("cannot read {}: {e}", source.display()))?;
    let plugins = game.plugins();
    fs::create_dir_all(&plugins).map_err(|e| format!("cannot create {}: {e}", plugins.display()))?;
    let target = plugins.join(DLL);
    fs::write(&target, dll).map_err(|e| format!("cannot write {}: {e}", target.display()))
}

/// Returns false if the plugin was not installed.
pub fn uninstall(game: &Game) -> Result<bool, String> {
    refuse_if_running(game)?;
    let target = game.plugins().join(DLL);
    match fs::remove_file(&target) {
        Ok(()) => Ok(true),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(format!("cannot delete {}: {error}", target.display())),
    }
}

pub fn status(game: &Game, source: &Path) -> Result<Status, String> {
    let target = game.plugins().join(DLL);
    let installed = match fs::read(&target) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Status::Missing),
        Err(error) => return Err(format!("cannot read {}: {error}", target.display())),
    };
    let shipped = fs::read(source).map_err(|e| format!("cannot read {}: {e}", source.display()))?;
    Ok(if installed == shipped { Status::Current } else { Status::Different })
}

fn refuse_if_running(game: &Game) -> Result<(), String> {
    if is_running(&game.exe()) {
        return Err(format!("{} is running. Close the game, then try again.", game.title.name));
    }
    Ok(())
}

/// The OS refuses to open a running executable for writing. The file itself is
/// not changed.
fn is_running(exe: &Path) -> bool {
    const BUSY: i32 = if cfg!(windows) { 32 } else { 26 }; // ERROR_SHARING_VIOLATION, ETXTBSY
    matches!(OpenOptions::new().write(true).open(exe), Err(e) if e.raw_os_error() == Some(BUSY))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::tests::fake_game;

    #[test]
    fn installs_updates_and_removes_only_our_dll() {
        let temp = tempfile::tempdir().unwrap();
        let game = fake_game(&temp.path().join("game"));
        let source = temp.path().join(DLL);
        fs::write(&source, "v1").unwrap();

        assert_eq!(status(&game, &source), Ok(Status::Missing));
        assert_eq!(uninstall(&game), Ok(false));
        install(&game, &source).unwrap();
        assert_eq!(status(&game, &source), Ok(Status::Current));

        fs::write(&source, "v2").unwrap();
        assert_eq!(status(&game, &source), Ok(Status::Different));
        install(&game, &source).unwrap();
        assert_eq!(status(&game, &source), Ok(Status::Current));

        let other = game.plugins().join("other.dll");
        fs::write(&other, "other").unwrap();
        assert_eq!(uninstall(&game), Ok(true));
        assert_eq!(status(&game, &source), Ok(Status::Missing));
        assert!(other.exists());
    }

    #[test]
    fn detects_a_running_executable() {
        assert!(is_running(&std::env::current_exe().unwrap()));
        let temp = tempfile::tempdir().unwrap();
        assert!(!is_running(&fake_game(temp.path()).exe()));
    }
}
