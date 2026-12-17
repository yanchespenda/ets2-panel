//! `ets2-panel vjoy setup`: installs the vJoy driver if needed, and gives the
//! device enough buttons. Nothing happens without the user agreeing first.

use crate::config::BUTTON_COUNT;
use crate::functions::AXIS_COUNT;
use crate::vjoy::{self, Driver, State};
use sha2::{Digest, Sha256};
use std::fs;
use std::io::{self, IsTerminal, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

const VERSION: &str = "2.2.2.0";
const PAGE: &str = "https://github.com/BrunnerInnovation/vJoy/releases/tag/v2.2.2.0";
const INSTALLER: &str =
    "https://github.com/BrunnerInnovation/vJoy/releases/download/v2.2.2.0/vJoySetup_v2.2.2.0_Win10_Win11.exe";
/// Of the file above, computed on 2026-12-17. Its signature is by Brunner
/// Elektronik AG.
const INSTALLER_SHA256: &str = "ef569a3105cd301b89580f18f60c66b339e95296acf2c0dfcaf4b4bbf8ab68fe";

/// What setup does to the PC, replaced in tests.
trait System {
    fn confirm(&mut self, question: &str) -> bool;
    fn find_dll(&mut self) -> Option<PathBuf>;
    fn state(&mut self, dll: &Path, device: u32) -> Result<State, String>;
    fn install(&mut self) -> Result<(), String>;
    fn configure(&mut self, dll: &Path, device: u32) -> Result<(), String>;
}

pub fn run(device: u32) -> Result<(), String> {
    windows_only()?;
    if !io::stdin().is_terminal() {
        return Err("setup asks questions, so it has to run in a terminal".into());
    }
    println!("{}", setup(&mut Windows, device)?);
    Ok(())
}

pub fn status(device: u32) -> Result<(), String> {
    windows_only()?;
    let dll = vjoy::find_dll().ok_or("vJoy is not installed; run `ets2-panel vjoy setup`")?;
    println!("{}", vjoy::describe(Driver::load(&dll)?.state(device), device));
    Ok(())
}

fn windows_only() -> Result<(), String> {
    if cfg!(windows) {
        Ok(())
    } else {
        Err("vJoy only exists on Windows".into())
    }
}

fn setup(system: &mut dyn System, device: u32) -> Result<String, String> {
    let dll = match system.find_dll() {
        Some(dll) => dll,
        None => {
            let question = format!(
                "vJoy is not installed. It is a third-party driver that adds a virtual joystick to Windows.\n\
                 This downloads vJoy {VERSION} (5 MB) and starts its installer, which needs administrator rights:\n  \
                 {INSTALLER}\nDownload and install it?"
            );
            if !system.confirm(&question) {
                return Err(format!("vJoy was not installed. {}", by_hand()));
            }
            system.install().map_err(|e| format!("{e}\n{}", by_hand()))?;
            system.find_dll().ok_or_else(|| format!("vJoy is still not installed. {}", by_hand()))?
        }
    };

    let question = match system.state(&dll, device)? {
        state if is_enough(state) => return Ok(vjoy::describe(state, device)),
        State::Ready { buttons, axes } => format!(
            "vJoy device {device} has {buttons} buttons and {axes} axes; the panel needs {BUTTON_COUNT} and {AXIS_COUNT}.\n\
             Changing that replaces the whole device, including any settings another program may use.\n\
             To keep it, answer no and set vjoy_device in panel.toml to another number.\n\
             Replace vJoy device {device}? (needs administrator rights)"
        ),
        State::Missing => format!(
            "vJoy device {device} does not exist yet.\n\
             Create it with {BUTTON_COUNT} buttons and {AXIS_COUNT} axes? (needs administrator rights)"
        ),
        state => return Err(vjoy::describe(state, device)),
    };
    if !system.confirm(&question) {
        return Err(format!("vJoy device {device} was not changed"));
    }
    system.configure(&dll, device)?;
    match system.state(&dll, device)? {
        state if is_enough(state) => Ok(vjoy::describe(state, device)),
        state => Err(format!("the change did not take effect: {}", vjoy::describe(state, device))),
    }
}

fn is_enough(state: State) -> bool {
    matches!(state, State::Ready { buttons, axes } if buttons >= BUTTON_COUNT && axes >= AXIS_COUNT)
}

fn by_hand() -> String {
    format!("You can install it yourself from {PAGE}\nand run this again, or use another backend in panel.toml.")
}

struct Windows;

impl System for Windows {
    fn confirm(&mut self, question: &str) -> bool {
        print!("{question} [y/N] ");
        let _ = io::stdout().flush();
        let mut answer = String::new();
        io::stdin().read_line(&mut answer).is_ok() && matches!(answer.trim(), "y" | "Y")
    }

    fn find_dll(&mut self) -> Option<PathBuf> {
        vjoy::find_dll()
    }

    fn state(&mut self, dll: &Path, device: u32) -> Result<State, String> {
        Ok(Driver::load(dll)?.state(device))
    }

    fn install(&mut self) -> Result<(), String> {
        let folder = std::env::temp_dir().join(format!("ets2-panel-vjoy-{}", std::process::id()));
        fs::create_dir(&folder).map_err(|e| format!("cannot create {}: {e}", folder.display()))?;
        let installer = folder.join("vJoySetup.exe");
        let result = download(&installer).and_then(|()| {
            println!("Starting the vJoy installer. Keep \"vJoy Configuration\" selected.");
            run_as_admin(&installer, "")
        });
        let _ = fs::remove_dir_all(&folder);
        result
    }

    fn configure(&mut self, dll: &Path, device: u32) -> Result<(), String> {
        let tool = dll.with_file_name("vJoyConfig.exe");
        if !tool.is_file() {
            return Err(format!(
                "{} is missing; run the vJoy installer again with \"vJoy Configuration\" selected",
                tool.display()
            ));
        }
        run_as_admin(&tool, &format!("{device} -f -a x y z rx ry rz sl0 sl1 -b {BUTTON_COUNT}"))?;
        // The device disappears for a moment while the driver restarts.
        for _ in 0..10 {
            std::thread::sleep(Duration::from_millis(500));
            if self.state(dll, device).is_ok_and(is_enough) {
                break;
            }
        }
        Ok(())
    }
}

/// Uses the curl that comes with Windows 10 and later, which saves the server
/// from needing its own HTTPS code.
fn download(target: &Path) -> Result<(), String> {
    println!("Downloading...");
    let curl = Path::new(&std::env::var_os("SystemRoot").unwrap_or_default()).join(r"System32\curl.exe");
    let status = Command::new(curl)
        .args(["--fail", "--location", "--silent", "--show-error", "--proto", "=https", "--output"])
        .arg(target)
        .arg(INSTALLER)
        .status()
        .map_err(|e| format!("cannot start curl: {e}"))?;
    if !status.success() {
        return Err("the download failed".into());
    }
    let file = fs::read(target).map_err(|e| format!("cannot read the download: {e}"))?;
    check_installer(&file)
}

fn check_installer(file: &[u8]) -> Result<(), String> {
    let hash: String = Sha256::digest(file).iter().map(|byte| format!("{byte:02x}")).collect();
    if hash == INSTALLER_SHA256 {
        Ok(())
    } else {
        Err(format!("the downloaded installer is not the expected file (SHA-256 {hash}), so it was not started"))
    }
}

fn run_as_admin(program: &Path, arguments: &str) -> Result<(), String> {
    let status = Command::new("powershell")
        .args(["-NoProfile", "-Command", &admin_script(program, arguments)])
        .status()
        .map_err(|e| format!("cannot start PowerShell: {e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("{} did not finish, or administrator rights were refused", program.display()))
    }
}

/// The program's own exit code is not used: setup checks the result instead.
fn admin_script(program: &Path, arguments: &str) -> String {
    let quote = |text: &str| format!("'{}'", text.replace('\'', "''"));
    let arguments = if arguments.is_empty() { String::new() } else { format!(" -ArgumentList {}", quote(arguments)) };
    format!(
        "$ErrorActionPreference = 'Stop'; Start-Process -FilePath {}{arguments} -Verb RunAs -Wait",
        quote(&program.display().to_string())
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A PC where each step can be made to fail.
    struct Fake {
        answers: Vec<bool>,
        installed: bool,
        install_works: bool,
        state: State,
        configure_works: bool,
        log: Vec<String>,
    }

    impl Fake {
        fn new(installed: bool, state: State, answers: &[bool]) -> Self {
            let answers = answers.to_vec();
            Self { answers, installed, install_works: true, state, configure_works: true, log: Vec::new() }
        }
    }

    impl System for Fake {
        fn confirm(&mut self, question: &str) -> bool {
            self.log.push(format!("ask: {question}"));
            self.answers.remove(0)
        }
        fn find_dll(&mut self) -> Option<PathBuf> {
            self.installed.then(|| "vJoyInterface.dll".into())
        }
        fn state(&mut self, _: &Path, _: u32) -> Result<State, String> {
            Ok(self.state)
        }
        fn install(&mut self) -> Result<(), String> {
            self.log.push("install".into());
            self.installed = self.install_works;
            if self.install_works { Ok(()) } else { Err("the download failed".into()) }
        }
        fn configure(&mut self, _: &Path, device: u32) -> Result<(), String> {
            self.log.push(format!("configure {device}"));
            if self.configure_works {
                self.state = State::Ready { buttons: BUTTON_COUNT, axes: AXIS_COUNT };
            }
            Ok(())
        }
    }

    fn did(fake: &Fake) -> Vec<&str> {
        fake.log.iter().map(String::as_str).filter(|l| !l.starts_with("ask")).collect()
    }

    #[test]
    fn installs_and_configures_after_two_yeses() {
        let mut pc = Fake::new(false, State::Ready { buttons: 8, axes: 8 }, &[true, true]);
        assert!(setup(&mut pc, 1).unwrap().contains("128 buttons"));
        assert_eq!(did(&pc), ["install", "configure 1"]);
        assert!(pc.log[0].contains(INSTALLER));
    }

    #[test]
    fn saying_no_changes_nothing() {
        let mut pc = Fake::new(false, State::Missing, &[false]);
        assert!(setup(&mut pc, 1).unwrap_err().contains(PAGE));
        assert!(did(&pc).is_empty());

        let mut pc = Fake::new(true, State::Ready { buttons: 8, axes: 8 }, &[false]);
        assert!(setup(&mut pc, 2).is_err());
        assert!(did(&pc).is_empty());
        assert!(pc.log[0].contains("settings another program may use"));
    }

    #[test]
    fn a_ready_device_is_left_alone() {
        let mut pc = Fake::new(true, State::Ready { buttons: 128, axes: 8 }, &[]);
        assert!(setup(&mut pc, 1).is_ok());
        assert!(pc.log.is_empty());
    }

    #[test]
    fn failures_say_what_to_do() {
        let mut pc = Fake::new(false, State::Missing, &[true]);
        pc.install_works = false;
        let error = setup(&mut pc, 1).unwrap_err();
        assert!(error.contains("download failed") && error.contains(PAGE));

        let mut pc = Fake::new(false, State::Disabled, &[true]);
        assert!(setup(&mut pc, 1).unwrap_err().contains("restart Windows"));

        let mut pc = Fake::new(true, State::Busy, &[]);
        assert!(setup(&mut pc, 1).unwrap_err().contains("vjoy_device"));

        let mut pc = Fake::new(true, State::Missing, &[true]);
        pc.configure_works = false;
        assert!(setup(&mut pc, 1).unwrap_err().contains("did not take effect"));
    }

    #[test]
    fn a_changed_installer_is_refused() {
        assert!(check_installer(b"something else").unwrap_err().contains("not the expected file"));
    }

    #[test]
    fn admin_script_quotes_paths() {
        assert_eq!(
            admin_script(Path::new("C:\\It's here\\vJoyConfig.exe"), "1 -f -b 64"),
            "$ErrorActionPreference = 'Stop'; Start-Process -FilePath 'C:\\It''s here\\vJoyConfig.exe' -ArgumentList '1 -f -b 64' -Verb RunAs -Wait"
        );
    }
}
