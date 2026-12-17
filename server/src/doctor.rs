//! `ets2-panel doctor`: checks each link between the game and the panel.

use crate::game::{self, Game};
use crate::plugin::{self, Status};
use crate::server::TELEMETRY_ADDR;
use std::fs;
use std::io::ErrorKind;
use std::net::UdpSocket;
use std::path::{Path, PathBuf};
use std::time::Duration;

type Check = Result<String, String>;

/// Prints every check; returns true if all of them passed.
pub fn run(game_dir: Option<&Path>, config: &Path, source: &Path) -> bool {
    let mut checks = Vec::new();
    match game::find(game_dir, config) {
        Ok(games) if games.is_empty() => checks.push(("Game folder", Err("not found; pass it with --game-dir".into()))),
        Ok(games) => {
            for game in &games {
                checks.push(("Game folder", Ok(game.dir().display().to_string())));
                checks.push(("Plugin", check_plugin(game, source)));
            }
            // With both games installed, one of them is enough.
            let logs: Vec<Check> = games.iter().map(|game| check_log(log_path(game))).collect();
            let found = logs.iter().position(Result::is_ok).unwrap_or(0);
            checks.extend(logs.into_iter().nth(found).map(|log| ("Game log", log)));
        }
        Err(error) => checks.push(("Game folder", Err(error))),
    }
    checks.push(("Telemetry", check_telemetry(TELEMETRY_ADDR)));
    for (name, check) in &checks {
        match check {
            Ok(text) => println!("[ ok ] {name}: {text}"),
            Err(text) => println!("[FAIL] {name}: {text}"),
        }
    }
    checks.iter().all(|(_, check)| check.is_ok())
}

fn check_plugin(game: &Game, source: &Path) -> Check {
    match plugin::status(game, source)? {
        Status::Current => Ok("installed, same version as this server".into()),
        Status::Different => Err("installed, but a different version; run `ets2-panel plugin install`".into()),
        Status::Missing => Err("not installed; run `ets2-panel plugin install`".into()),
    }
}

/// The game rewrites this log on every start.
fn check_log(path: Option<PathBuf>) -> Check {
    let path = path.ok_or("the Documents folder was not found")?;
    let log = fs::read(&path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    let log = String::from_utf8_lossy(&log);
    match log.lines().rfind(|line| line.contains("[ets2-panel]")) {
        Some(line) => Ok(line.trim().into()),
        None => Err("the game has not loaded the plugin; start the game once after installing it".into()),
    }
}

fn check_telemetry(address: &str) -> Check {
    let socket = UdpSocket::bind(address).map_err(|e| match e.kind() {
        ErrorKind::AddrInUse => "not checked, ets2-panel is already running; close it and run doctor again".into(),
        _ => format!("cannot listen on {address}: {e}"),
    })?;
    socket.set_read_timeout(Some(Duration::from_secs(3))).map_err(|e| e.to_string())?;
    let mut buffer = [0u8; 4096];
    match socket.recv(&mut buffer) {
        Ok(_) => Ok("received from the game".into()),
        Err(_) => Err("nothing received in 3 seconds; is the game running?".into()),
    }
}

#[cfg(windows)]
fn log_path(game: &Game) -> Option<PathBuf> {
    // Documents can be moved (OneDrive does), so ask Windows where it is.
    let key = winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER)
        .open_subkey(r"Software\Microsoft\Windows\CurrentVersion\Explorer\Shell Folders")
        .ok()?;
    let documents: String = key.get_value("Personal").ok()?;
    Some(Path::new(&documents).join(game.title.name).join("game.log.txt"))
}

#[cfg(not(windows))]
fn log_path(_game: &Game) -> Option<PathBuf> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_the_plugin_line_in_the_log() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("game.log.txt");
        assert!(check_log(Some(path.clone())).is_err());
        fs::write(&path, "00:00:01.000 : starting\r\n").unwrap();
        assert!(check_log(Some(path.clone())).is_err());
        fs::write(&path, b"caf\xe9\r\n00:00:02.000 : [ets2-panel] input device ready\r\nend\r\n").unwrap();
        assert_eq!(check_log(Some(path)).unwrap(), "00:00:02.000 : [ets2-panel] input device ready");
    }

    #[test]
    fn telemetry_port_in_use_is_explained() {
        let taken = UdpSocket::bind("127.0.0.1:0").unwrap();
        let address = taken.local_addr().unwrap().to_string();
        assert!(check_telemetry(&address).unwrap_err().contains("already running"));
    }
}
