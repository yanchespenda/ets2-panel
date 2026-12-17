//! Finding the game folder.

use std::fs;
use std::io::{self, IsTerminal, Write};
use std::path::{Path, PathBuf};
use toml_edit::DocumentMut;

const ETS2_APP_ID: &str = "227300";
const ETS2_EXE: &str = "bin/win_x64/eurotrucks2.exe";

pub struct Game {
    dir: PathBuf,
}

impl Game {
    /// Accepts `dir` only if the game's executable is in it.
    pub fn at(dir: impl Into<PathBuf>) -> Option<Self> {
        let game = Self { dir: dir.into() };
        game.exe().is_file().then_some(game)
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    pub fn exe(&self) -> PathBuf {
        self.dir.join(ETS2_EXE)
    }

    pub fn plugins(&self) -> PathBuf {
        self.dir.join("bin/win_x64/plugins")
    }
}

/// `--game-dir`, then the folder saved in the config, then Steam.
pub fn find(game_dir: Option<&Path>, config: &Path) -> Result<Option<Game>, String> {
    if let Some(dir) = game_dir {
        return Game::at(dir).map(Some).ok_or_else(|| format!("{ETS2_EXE} was not found in {}", dir.display()));
    }
    if let Some(game) = saved_dir(config)?.and_then(Game::at) {
        return Ok(Some(game));
    }
    Ok(steam_root().and_then(|root| find_in_steam(&root)))
}

/// Like [`find`], but asks for the folder when it is not found, and saves it.
pub fn find_or_ask(game_dir: Option<&Path>, config: &Path) -> Result<Game, String> {
    if let Some(game) = find(game_dir, config)? {
        return Ok(game);
    }
    if !io::stdin().is_terminal() {
        return Err("the ETS2 folder was not found; pass it with --game-dir".into());
    }
    println!("The ETS2 folder was not found automatically.");
    print!("Folder that contains \"bin\" and \"base.scs\": ");
    let _ = io::stdout().flush();
    let mut line = String::new();
    io::stdin().read_line(&mut line).map_err(|e| e.to_string())?;
    // "Copy as path" in Explorer adds quotes.
    let dir = line.trim().trim_matches('"');
    let game = Game::at(dir).ok_or_else(|| format!("{ETS2_EXE} was not found in {dir}"))?;
    save_dir(config, dir)?;
    println!("Saved to {}", config.display());
    Ok(game)
}

fn read_config(config: &Path) -> Result<DocumentMut, String> {
    let text = match fs::read_to_string(config) {
        Ok(text) => text,
        Err(error) if error.kind() == io::ErrorKind::NotFound => crate::config::DEFAULT.into(),
        Err(error) => return Err(format!("cannot read {}: {error}", config.display())),
    };
    text.parse().map_err(|e| format!("{} is not valid: {e}", config.display()))
}

fn saved_dir(config: &Path) -> Result<Option<String>, String> {
    Ok(read_config(config)?.get("game_dir").and_then(|v| v.as_str()).map(String::from))
}

fn save_dir(config: &Path, dir: &str) -> Result<(), String> {
    let mut document = read_config(config)?;
    document["game_dir"] = toml_edit::value(dir);
    fs::write(config, document.to_string()).map_err(|e| format!("cannot write {}: {e}", config.display()))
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

fn find_in_steam(root: &Path) -> Option<Game> {
    let libraries = fs::read_to_string(root.join("steamapps/libraryfolders.vdf")).ok()?;
    vdf_values(&libraries, "path").into_iter().find_map(|library| {
        let steamapps = Path::new(&library).join("steamapps");
        let manifest = fs::read_to_string(steamapps.join(format!("appmanifest_{ETS2_APP_ID}.acf"))).ok()?;
        let folder = vdf_values(&manifest, "installdir").into_iter().next()?;
        Game::at(steamapps.join("common").join(folder))
    })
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
        fs::create_dir_all(dir.join("bin/win_x64")).unwrap();
        fs::write(dir.join(ETS2_EXE), "").unwrap();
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
    fn finds_the_game_in_a_second_library() {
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
        assert!(find_in_steam(&steam).is_none());

        fs::write(other.join("steamapps/appmanifest_227300.acf"), MANIFEST).unwrap();
        let dir = other.join("steamapps/common/Euro Truck Simulator 2");
        fake_game(&dir);
        assert_eq!(find_in_steam(&steam).unwrap().dir(), dir);
    }

    #[test]
    fn saved_folder_is_used_and_other_config_is_kept() {
        let temp = tempfile::tempdir().unwrap();
        let config = temp.path().join("panel.toml");
        fs::write(&config, "# my comment\nother = 1\n").unwrap();
        let dir = temp.path().join("game");
        fake_game(&dir);
        save_dir(&config, dir.to_str().unwrap()).unwrap();

        assert_eq!(find(None, &config).unwrap().unwrap().dir(), dir);
        assert!(fs::read_to_string(&config).unwrap().starts_with("# my comment\nother = 1\n"));
    }

    #[test]
    fn saving_the_folder_first_still_gives_a_complete_config() {
        let temp = tempfile::tempdir().unwrap();
        let config = temp.path().join("panel.toml");
        save_dir(&config, r"D:\Games\ETS 2").unwrap();
        assert_eq!(saved_dir(&config).unwrap().unwrap(), r"D:\Games\ETS 2");
        assert!(!crate::config::load(&config).unwrap().pages.is_empty());
    }

    #[test]
    fn rejects_a_folder_without_the_game() {
        let temp = tempfile::tempdir().unwrap();
        assert!(find(Some(temp.path()), &temp.path().join("panel.toml")).is_err());
    }
}
