mod config;
mod doctor;
mod editor;
#[path = "../../plugin/src/functions.rs"]
mod functions;
mod game;
mod input;
mod keyboard;
mod plugin;
mod server;
mod setup;
mod vjoy;
mod vjoy_setup;

use std::io::IsTerminal;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const USAGE: &str = "\
Usage:
  ets2-panel                      start the panel server
  ets2-panel setup                choose how buttons reach the game and install what is needed
  ets2-panel uninstall            remove what setup put in the game folder
  ets2-panel plugin install       copy the plugin into the game folder
  ets2-panel plugin uninstall     remove it
  ets2-panel plugin status        show whether it is installed
  ets2-panel vjoy setup           install vJoy if needed and prepare its device
  ets2-panel vjoy status          show whether vJoy can be used
  ets2-panel doctor               check the connection to the game

Options for setup, uninstall, plugin and doctor:
  --game-dir <folder>             use this ETS2 or ATS folder instead of looking for it";

fn main() -> ExitCode {
    match run(std::env::args().skip(1).collect()) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(error) => {
            eprintln!("Error: {error}");
            // Started by double-click, the window would close before this can be read.
            if cfg!(windows) && std::env::args().len() == 1 && std::io::stdin().is_terminal() {
                eprintln!("Press Enter to close.");
                let _ = std::io::stdin().read_line(&mut String::new());
            }
            ExitCode::FAILURE
        }
    }
}

fn run(mut args: Vec<String>) -> Result<bool, String> {
    let mut game_dir = None;
    if let Some(at) = args.iter().position(|a| a == "--game-dir") {
        if at + 1 == args.len() {
            return Err("--game-dir needs a folder".into());
        }
        game_dir = Some(PathBuf::from(args.remove(at + 1)));
        args.remove(at);
    }
    let game_dir = game_dir.as_deref();

    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let config = exe.with_file_name("panel.toml");
    let source = exe.with_file_name(plugin::DLL);

    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args[..] {
        [] if game_dir.is_none() => {
            let runtime = tokio::runtime::Runtime::new().map_err(|e| e.to_string())?;
            runtime.block_on(server::serve(config::load(&config)?, config.clone()))?;
        }
        ["plugin", command @ ("install" | "uninstall" | "status")] => {
            plugin_command(command, game_dir, &config, &source)?;
        }
        ["setup"] => setup::run(game_dir, &config, &source)?,
        ["uninstall"] => setup::uninstall(game_dir, &config)?,
        ["vjoy", "setup"] if game_dir.is_none() => {
            vjoy_setup::run(config::load(&config)?.vjoy_device)?;
            println!("Set backend = \"vjoy\" in panel.toml to use it.");
        }
        ["vjoy", "status"] if game_dir.is_none() => vjoy_setup::status(config::load(&config)?.vjoy_device)?,
        ["doctor"] => return Ok(doctor::run(game_dir, &config, &source, doctor::ONCE)),
        ["help" | "--help" | "-h"] => println!("{USAGE}"),
        _ => return Err(format!("unknown command\n\n{USAGE}")),
    }
    Ok(true)
}

fn plugin_command(command: &str, game_dir: Option<&Path>, config: &Path, source: &Path) -> Result<(), String> {
    for game in game::find_or_ask(game_dir, config)? {
        println!("Game folder: {}", game.dir().display());
        let message = match command {
            "install" => {
                plugin::install(&game, source)?;
                "Plugin installed. Start the game to load it."
            }
            "uninstall" if plugin::uninstall(&game)? => "Plugin removed.",
            "uninstall" => "Plugin was not installed.",
            _ => match plugin::status(&game, source)? {
                plugin::Status::Current => "Plugin is installed, same version as this server.",
                plugin::Status::Different => {
                    "Plugin is installed, but a different version. Run: ets2-panel plugin install"
                }
                plugin::Status::Missing => "Plugin is not installed.",
            },
        };
        println!("{message}");
    }
    Ok(())
}
