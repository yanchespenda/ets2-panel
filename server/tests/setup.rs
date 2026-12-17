//! `ets2-panel setup` and `uninstall` against a made-up game folder.

use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

struct Pc {
    folder: tempfile::TempDir,
}

impl Pc {
    fn new() -> Self {
        let folder = tempfile::tempdir().unwrap();
        fs::create_dir_all(folder.path().join("game/bin/win_x64")).unwrap();
        fs::write(folder.path().join("game/bin/win_x64/eurotrucks2.exe"), "").unwrap();
        fs::copy(env!("CARGO_BIN_EXE_ets2-panel"), folder.path().join("ets2-panel.exe")).unwrap();
        fs::write(folder.path().join("ets2_panel_plugin.dll"), "dll").unwrap();
        Self { folder }
    }

    fn path(&self, name: &str) -> std::path::PathBuf {
        self.folder.path().join(name)
    }

    fn plugin(&self) -> std::path::PathBuf {
        self.path("game/bin/win_x64/plugins/ets2_panel_plugin.dll")
    }

    /// Runs a command with these lines typed in; returns success and output.
    fn run(&self, command: &str, typed: &str) -> (bool, String) {
        let mut child = Command::new(self.path("ets2-panel.exe"))
            .args([command, "--game-dir"])
            .arg(self.path("game"))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let _ = child.stdin.take().unwrap().write_all(typed.as_bytes());
        let output = child.wait_with_output().unwrap();
        let text = [output.stdout, output.stderr].concat();
        (output.status.success(), String::from_utf8(text).unwrap())
    }
}

fn read(path: &Path) -> String {
    fs::read_to_string(path).unwrap()
}

#[test]
fn recommended_setup_installs_the_plugin_and_uninstall_removes_it() {
    let pc = Pc::new();
    // A wrong answer is asked again; then the default, and skip the check.
    let (ok, output) = pc.run("setup", "9\n\ns\n");
    assert!(ok, "{output}");
    assert_eq!(read(&pc.plugin()), "dll");
    assert_eq!(read(&pc.path("panel.toml")), include_str!("../../panel.toml"));

    let (ok, output) = pc.run("uninstall", "");
    assert!(ok && output.contains("Plugin removed"), "{output}");
    assert!(!pc.plugin().exists());
    assert!(pc.run("uninstall", "").1.contains("was not installed"));
}

#[test]
fn keyboard_setup_changes_only_the_backend() {
    let pc = Pc::new();
    let (ok, output) = pc.run("setup", "3\nn\n");
    assert!(ok, "{output}");
    assert!(!pc.plugin().exists());
    let expected = include_str!("../../panel.toml").replace("backend = \"direct\"", "backend = \"keyboard\"");
    assert_eq!(read(&pc.path("panel.toml")), expected);
}

#[test]
fn keyboard_setup_can_add_the_plugin() {
    let pc = Pc::new();
    let (ok, output) = pc.run("setup", "3\n\ns\n");
    assert!(ok, "{output}");
    assert!(pc.plugin().exists());
}

/// No driver is ever installed without someone at the keyboard.
#[test]
fn vjoy_setup_without_a_terminal_stops_and_keeps_the_config() {
    let pc = Pc::new();
    let (ok, output) = pc.run("setup", "4\ny\ny\n");
    assert!(!ok, "{output}");
    assert!(read(&pc.path("panel.toml")).contains("backend = \"direct\""));
}

#[test]
fn stopping_halfway_is_an_error() {
    let (ok, output) = Pc::new().run("setup", "");
    assert!(!ok && output.contains("stopped"), "{output}");
}
