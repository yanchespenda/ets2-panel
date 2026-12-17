//! `ets2-panel setup` and `ets2-panel uninstall`.

use crate::config::{self, Backend};
use crate::{doctor, game, plugin, vjoy, vjoy_setup};
use std::io::{self, Write};
use std::path::Path;

pub fn run(game_dir: Option<&Path>, config: &Path, source: &Path) -> Result<(), String> {
    let vjoy_device = config::load(config)?.vjoy_device;

    println!("How should the panel press buttons in the game?");
    println!("  1. Directly: the plugin runs the game functions, nothing to bind (recommended)");
    println!("  2. As a device: the plugin adds buttons that you bind in the game yourself");
    println!("  3. Keyboard: nothing to install, but keys go to whichever window is active");
    println!("  4. vJoy: virtual joystick, needs a third-party driver");
    let (backend, name) = loop {
        match ask("Choose 1, 2, 3 or 4 [1]: ")?.as_str() {
            "" | "1" => break (Backend::Direct, "direct"),
            "2" => break (Backend::Scs, "scs"),
            "3" => break (Backend::Keyboard, "keyboard"),
            "4" => break (Backend::Vjoy, "vjoy"),
            _ => {}
        }
    };

    if matches!(backend, Backend::Vjoy) {
        vjoy_setup::run(vjoy_device)?;
    }
    // Speed, lights and so on always come from the plugin.
    let install = matches!(backend, Backend::Direct | Backend::Scs)
        || !ask("Install the game plugin too? Without it the panel cannot show speed, lights, etc. [Y/n]: ")?
            .eq_ignore_ascii_case("n");
    if install {
        for game in game::find_or_ask(game_dir, config)? {
            plugin::install(&game, source)?;
            println!("Plugin installed in {}", game.dir().display());
        }
    }
    config::set(config, "backend", name)?;

    println!();
    match backend {
        Backend::Direct => println!("The buttons need no binding in the game."),
        Backend::Scs => println!("In the game, bind the buttons of the device \"ETS2 Panel\" in the controls menu."),
        Backend::Keyboard => println!("Buttons without a key still need one in {}", config.display()),
        Backend::Vjoy => println!("In the game, bind the buttons of the vJoy device in the controls menu."),
    }
    println!("README.md lists which button is meant for what.");

    if install && ask("To check the connection, start the game, get in a truck and press Enter (s = skip): ")? != "s" {
        if !doctor::run(game_dir, config, source, doctor::PATIENT) {
            println!("To check again later, run `ets2-panel doctor` while the game is running; setup does not need repeating.");
        }
    }
    println!("Setup is done. Start the panel by running ets2-panel.");
    Ok(())
}

pub fn uninstall(game_dir: Option<&Path>, config: &Path) -> Result<(), String> {
    let games = game::find(game_dir, config)?;
    if games.is_empty() {
        println!("The game folder was not found; if the plugin is still there, use --game-dir");
    }
    for game in games {
        let removed = plugin::uninstall(&game)?;
        println!("{} {}", if removed { "Plugin removed from" } else { "The plugin was not installed in" }, game.dir().display());
    }
    if vjoy::find_dll().is_some() {
        println!("vJoy is still installed. If no other program needs it, remove \"vJoy Device Driver\" in Windows Settings > Apps.");
    }
    println!("To remove the rest, delete the ets2-panel folder.");
    Ok(())
}

fn ask(question: &str) -> Result<String, String> {
    print!("{question}");
    let _ = io::stdout().flush();
    let mut answer = String::new();
    match io::stdin().read_line(&mut answer) {
        Ok(0) => Err("setup was stopped before it was finished".into()),
        Ok(_) => Ok(answer.trim().into()),
        Err(error) => Err(error.to_string()),
    }
}
