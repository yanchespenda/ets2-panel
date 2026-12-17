//! Finding the game folders. Works the same for both games.

use crate::config;
use std::fs;
use std::io::{self, IsTerminal, Write};
use std::path::{Path, PathBuf};

pub struct Title {
    /// Also the name of its folder in Documents.
    pub name: &'static str,
    app_id: &'static str,
    exe: &'static str,
}

const TITLES: [Title; 2] = [
    Title { name: "Euro Truck Simulator 2", app_id: "227300", exe: "bin/win_x64/eurotrucks2.exe" },
    Title { name: "American Truck Simulator", app_id: "270880", exe: "bin/win_x64/amtrucks.exe" },
];

pub struct Game {
    pub title: &'static Title,
    dir: PathBuf,
}

impl Game {
    /// Accepts `dir` only if the executable of one of the games is in it.
    pub fn at(dir: impl Into<PathBuf>) -> Option<Self> {
        let dir = dir.into();
        let title = TITLES.iter().find(|title| dir.join(title.exe).is_file())?;
        Some(Self { title, dir })
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    pub fn exe(&self) -> PathBuf {
        self.dir.join(self.title.exe)
    }

    pub fn plugins(&self) -> PathBuf {
        self.dir.join("bin/win_x64/plugins")
    }
}

/// Only `--game-dir` if given; otherwise the folder saved in the config and
/// every game found through Steam.
pub fn find(game_dir: Option<&Path>, config: &Path) -> Result<Vec<Game>, String> {
    if let Some(dir) = game_dir {
        return Ok(vec![Game::at(dir).ok_or_else(|| not_found(dir))?]);
    }
    let mut games: Vec<Game> = saved_dir(config)?.and_then(Game::at).into_iter().collect();
    for game in steam_root().map(|root| find_in_steam(&root)).unwrap_or_default() {
        if games.iter().all(|known| known.title.name != game.title.name) {
            games.push(game);
        }
    }
    Ok(games)
}

/// Like [`find`], but asks for the folder when nothing is found, and saves it.
pub fn find_or_ask(game_dir: Option<&Path>, config: &Path) -> Result<Vec<Game>, String> {
    let games = find(game_dir, config)?;
    if !games.is_empty() {
        return Ok(games);
    }
    if !io::stdin().is_terminal() {
        return Err("no ETS2 or ATS folder was found; pass it with --game-dir".into());
    }
    println!("The ETS2 or ATS folder was not found automatically.");
    print!("Folder that contains \"bin\" and \"base.scs\": ");
    let _ = io::stdout().flush();
    let mut line = String::new();
    io::stdin().read_line(&mut line).map_err(|e| e.to_string())?;
    // "Copy as path" in Explorer adds quotes.
    let dir = line.trim().trim_matches('"');
    let game = Game::at(dir).ok_or_else(|| not_found(Path::new(dir)))?;
    config::set(config, "game_dir", dir)?;
    println!("Saved to {}", config.display());
    Ok(vec![game])
}

fn not_found(dir: &Path) -> String {
    format!("neither {} nor {} was found in {}", TITLES[0].exe, TITLES[1].exe, dir.display())
}

fn saved_dir(config: &Path) -> Result<Option<String>, String> {
    Ok(config::document(config)?.get("game_dir").and_then(|v| v.as_str()).map(String::from))
}

#[cfg(windows)]
fn steam_root() -> Option<PathBuf> {
    let key = winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER).open_subkey(r"Software\Valve\Steam").ok()?;
    key.get_value::<String, _>("SteamPath").ok().map(PathBuf::from)
}

#[cfg(not(windows))]
fn steam_root() -> Option<PathBuf> {
    eprintln!("Looking up Steam only works on Windows; skipped.");
    None
}

fn find_in_steam(root: &Path) -> Vec<Game> {
    let libraries = fs::read_to_string(root.join("steamapps/libraryfolders.vdf")).unwrap_or_default();
    let libraries = vdf_values(&libraries, "path");
    let find = |title: &Title| {
        libraries.iter().find_map(|library| {
            let steamapps = Path::new(library).join("steamapps");
            let manifest = fs::read_to_string(steamapps.join(format!("appmanifest_{}.acf", title.app_id))).ok()?;
            let folder = vdf_values(&manifest, "installdir").into_iter().next()?;
            Game::at(steamapps.join("common").join(folder))
        })
    };
    TITLES.iter().filter_map(find).collect()
}

/// Every string value stored under `key`, at any depth, in Valve's text format:
/// `"key" "value"` pairs and `"key" { ... }` blocks.
fn vdf_values(text: &str, key: &str) -> Vec<String> {
    let mut values = Vec::new();
    let mut pending: Option<String> = None;
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        match c {
            '{' | '}' => pending = None,
            '"' => {
                let mut token = String::new();
                while let Some(c) = chars.next() {
                    match c {
                        '"' => break,
                        '\\' => token.extend(chars.next()),
                        _ => token.push(c),
                    }
                }
                match pending.take() {
                    None => pending = Some(token),
                    Some(name) if name == key => values.push(token),
                    Some(_) => {}
                }
            }
            _ => {}
        }
    }
    values
}

#[cfg(test)]
pub mod tests {
    use super::*;

    const LIBRARIES: &str = include_str!("../tests/fixtures/libraryfolders.vdf");
    const MANIFEST: &str = include_str!("../tests/fixtures/appmanifest_227300.acf");

    pub fn fake_game(dir: &Path) -> Game {
        fake(dir, &TITLES[0])
    }

    fn fake(dir: &Path, title: &Title) -> Game {
        fs::create_dir_all(dir.join("bin/win_x64")).unwrap();
        fs::write(dir.join(title.exe), "").unwrap();
        Game::at(dir).unwrap()
    }

    #[test]
    fn reads_library_paths() {
        assert_eq!(vdf_values(LIBRARIES, "path"), [r"C:\Program Files (x86)\Steam", r#"D:\Game "Lama"\Steam"#]);
        assert_eq!(vdf_values(MANIFEST, "installdir"), ["Euro Truck Simulator 2"]);
    }

    #[test]
    fn broken_vdf_does_not_panic() {
        assert!(vdf_values("", "path").is_empty());
        assert!(vdf_values("\"path\" {", "path").is_empty());
        assert_eq!(vdf_values("\"path\" \"C:\\", "path"), ["C:"]);
    }

    #[test]
    fn finds_both_games_in_different_libraries() {
        let temp = tempfile::tempdir().unwrap();
        let (steam, other) = (temp.path().join("steam"), temp.path().join("other"));
        fs::create_dir_all(steam.join("steamapps")).unwrap();
        fs::create_dir_all(other.join("steamapps")).unwrap();
        let escape = |p: &Path| p.display().to_string().replace('\\', "\\\\");
        let libraries = format!(
            "\"libraryfolders\" {{ \"0\" {{ \"path\" \"{}\" }} \"1\" {{ \"path\" \"{}\" }} }}",
            escape(&steam),
            escape(&other)
        );
        fs::write(steam.join("steamapps/libraryfolders.vdf"), libraries).unwrap();
        assert!(find_in_steam(&steam).is_empty());

        fs::write(other.join("steamapps/appmanifest_227300.acf"), MANIFEST).unwrap();
        let dir = other.join("steamapps/common/Euro Truck Simulator 2");
        fake_game(&dir);
        assert_eq!(find_in_steam(&steam)[0].dir(), dir);

        fs::write(steam.join("steamapps/appmanifest_270880.acf"), MANIFEST.replace("Euro Truck Simulator 2", "ATS")).unwrap();
        fake(&steam.join("steamapps/common/ATS"), &TITLES[1]);
        let names: Vec<_> = find_in_steam(&steam).iter().map(|game| game.title.name).collect();
        assert_eq!(names, ["Euro Truck Simulator 2", "American Truck Simulator"]);
    }

    #[test]
    fn saved_folder_is_used_and_other_config_is_kept() {
        let temp = tempfile::tempdir().unwrap();
        let config = temp.path().join("panel.toml");
        fs::write(&config, "# my comment\nother = 1\n").unwrap();
        let dir = temp.path().join("game");
        fake_game(&dir);
        config::set(&config, "game_dir", dir.to_str().unwrap()).unwrap();

        assert_eq!(find(None, &config).unwrap()[0].dir(), dir);
        assert!(fs::read_to_string(&config).unwrap().starts_with("# my comment\nother = 1\n"));
    }

    #[test]
    fn saving_the_folder_first_still_gives_a_complete_config() {
        let temp = tempfile::tempdir().unwrap();
        let config = temp.path().join("panel.toml");
        config::set(&config, "game_dir", r"D:\Games\ETS 2").unwrap();
        assert_eq!(saved_dir(&config).unwrap().unwrap(), r"D:\Games\ETS 2");
        assert!(!config::load(&config).unwrap().pages.is_empty());
    }

    #[test]
    fn rejects_a_folder_without_the_game() {
        let temp = tempfile::tempdir().unwrap();
        assert!(find(Some(temp.path()), &temp.path().join("panel.toml")).is_err());
    }
}
