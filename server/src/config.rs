//! `panel.toml`: pages, buttons and server settings.

use crate::functions::{AXES, AXIS_COUNT, FUNCTIONS};
use crate::keyboard;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fs;
use std::io;
use std::net::SocketAddr;
use std::path::Path;
use toml_edit::{value, ArrayOfTables, DocumentMut, Item, Table};

/// Written when there is no config yet.
pub const DEFAULT: &str = include_str!("../../panel.toml");

/// Buttons on the plugin's virtual device.
pub const BUTTON_COUNT: usize = 128;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    #[serde(default = "default_listen")]
    pub listen: SocketAddr,
    #[serde(default)]
    pub backend: Backend,
    /// Which of vJoy's devices the "vjoy" backend uses.
    #[serde(default = "default_vjoy_device")]
    pub vjoy_device: u32,
    /// Read and written by `game.rs`; listed here so it is not "unknown".
    #[serde(default, rename = "game_dir")]
    _game_dir: serde::de::IgnoredAny,
    #[serde(default, rename = "page")]
    pub pages: Vec<Page>,
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Backend {
    #[default]
    Direct,
    Scs,
    Keyboard,
    Vjoy,
}

/// Also sent to the panel and the editor.
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Page {
    pub title: String,
    pub layout: Layout,
    #[serde(default, rename(deserialize = "button", serialize = "buttons"), alias = "buttons")]
    pub buttons: Vec<Button>,
}

#[derive(Deserialize, Serialize, Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[serde(rename_all = "lowercase")]
pub enum Layout {
    Grid,
    Cruise,
    Brake,
    Suspension,
}

#[derive(Deserialize, Serialize, Clone)]
#[serde(deny_unknown_fields)]
pub struct Button {
    pub id: String,
    pub label: String,
    /// Game function for the "direct" backend, one of `FUNCTIONS`.
    pub game: Option<String>,
    /// Number shown in the game's controls menu, 1-128.
    pub button: Option<usize>,
    /// Axis number on the device, 1-8, instead of `button` for sliders.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub axis: Option<usize>,
    /// Key or combination for the "keyboard" backend; see `keyboard::parse`.
    pub key: Option<String>,
    #[serde(default)]
    pub mode: Mode,
    pub state: Option<String>,
    pub value: Option<String>,
}

#[derive(Deserialize, Serialize, Default, Clone, Copy, PartialEq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    /// The server releases the button by itself.
    #[default]
    Tap,
    /// Pressed for as long as the finger is down.
    Hold,
    /// A value from 0 to 1 that drops to 0 when released.
    Slider,
    /// A value from 0 to 1 that stays where it was left.
    Lever,
}

impl Mode {
    pub fn is_analog(self) -> bool {
        matches!(self, Mode::Slider | Mode::Lever)
    }
}

fn default_listen() -> SocketAddr {
    ([0, 0, 0, 0], 25800).into()
}

fn default_vjoy_device() -> u32 {
    1
}

impl Config {
    pub fn buttons(&self) -> impl Iterator<Item = &Button> {
        self.pages.iter().flat_map(|page| &page.buttons)
    }

    /// A warning if some buttons cannot work with the chosen backend.
    pub fn missing_fields(&self) -> Option<String> {
        let ids: Vec<_> = self
            .buttons()
            .filter(|b| match self.backend {
                Backend::Direct => b.game.is_none(),
                Backend::Scs | Backend::Vjoy if b.mode.is_analog() => b.axis.is_none(),
                Backend::Scs | Backend::Vjoy => b.button.is_none(),
                Backend::Keyboard => b.key.is_none(),
            })
            .map(|b| b.id.as_str())
            .collect();
        let field = match self.backend {
            Backend::Direct => "game",
            Backend::Scs | Backend::Vjoy => "button` or `axis",
            Backend::Keyboard => "key",
        };
        (!ids.is_empty()).then(|| format!("these buttons have no `{field}` in panel.toml and do nothing: {}", ids.join(", ")))
    }
}

/// Keys in the plugin's telemetry JSON (`CHANNELS` in `plugin/src/lib.rs`).
pub const ON_OFF_KEYS: &[&str] = &[
    "parking_brake", "engine_brake", "electric_on", "engine_on", "blinker_l", "blinker_r", "hazard",
    "parking_lights", "low_beam", "high_beam", "beacon", "wipers", "diff_lock", "lift_axle", "trailer_lift_axle",
];
pub const NUMBER_KEYS: &[&str] = &[
    "speed_kmh", "rpm", "gear", "cruise_kmh", "speed_limit_kmh", "retarder", "air_pressure", "fuel", "aux_front",
    "aux_roof", "retarder_steps", "fuel_capacity",
];

impl Layout {
    /// Button ids a special layout has a place for; `None` if any id is fine.
    fn ids(self) -> Option<&'static [&'static str]> {
        match self {
            Layout::Grid => None,
            Layout::Cruise => Some(&["cruise", "cruise_up", "cruise_down", "cruise_resume", "acc_mode"]),
            Layout::Brake => Some(&[
                "retarder_up", "retarder_down", "engine_brake", "engine_brake_up", "engine_brake_down",
                "parking_brake", "trailer_brake",
            ]),
            Layout::Suspension => Some(&[
                "front_up", "front_down", "rear_up", "rear_down", "suspension_reset", "lift_axle", "trailer_lift_axle",
            ]),
        }
    }
}

/// The config as an editable document; the default one if there is no file yet.
pub fn document(path: &Path) -> Result<DocumentMut, String> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == io::ErrorKind::NotFound => DEFAULT.into(),
        Err(error) => return Err(format!("cannot read {}: {error}", path.display())),
    };
    text.parse().map_err(|e| format!("{} is not valid: {e}", path.display()))
}

/// Changes one setting and keeps the rest of the file, comments included.
pub fn set(path: &Path, key: &str, text: &str) -> Result<(), String> {
    let mut document = document(path)?;
    document[key] = value(text);
    fs::write(path, document.to_string()).map_err(|e| format!("cannot write {}: {e}", path.display()))
}

/// Replaces the pages and keeps the settings and comments above them. The old
/// file is kept as `panel.toml.bak`. Returns the new config if it is valid;
/// otherwise nothing is written.
pub fn save_pages(path: &Path, pages: &[Page]) -> Result<Config, String> {
    let mut document = document(path)?;
    // The explanation of the fields sits above the first page.
    let comment = document
        .get("page")
        .and_then(|pages| pages.as_array_of_tables()?.get(0)?.decor().prefix().cloned());
    let mut tables: ArrayOfTables = pages.iter().map(page_table).collect();
    if let (Some(first), Some(comment)) = (tables.get_mut(0), comment) {
        first.decor_mut().set_prefix(comment);
    }
    document["page"] = Item::ArrayOfTables(tables);

    let text = document.to_string();
    let config = parse(&text)?;
    if path.exists() {
        let backup = path.with_extension("toml.bak");
        fs::copy(path, &backup).map_err(|e| format!("cannot write {}: {e}", backup.display()))?;
    }
    fs::write(path, text).map_err(|e| format!("cannot write {}: {e}", path.display()))?;
    Ok(config)
}

fn page_table(page: &Page) -> Table {
    let mut table = Table::new();
    table["title"] = value(&page.title);
    table["layout"] = value(format!("{:?}", page.layout).to_lowercase());
    let buttons = page.buttons.iter().map(|button| {
        let mut table = Table::new();
        table["id"] = value(&button.id);
        table["label"] = value(&button.label);
        let mut set = |key: &str, item: Option<Item>| {
            if let Some(item) = item {
                table[key] = item;
            }
        };
        set("game", button.game.as_ref().map(value));
        set("button", button.button.map(|number| value(number as i64)));
        set("axis", button.axis.map(|number| value(number as i64)));
        set("key", button.key.as_ref().map(value));
        set("mode", (button.mode != Mode::Tap).then(|| value(format!("{:?}", button.mode).to_lowercase())));
        set("state", button.state.as_ref().map(value));
        set("value", button.value.as_ref().map(value));
        table
    });
    table["button"] = Item::ArrayOfTables(buttons.collect());
    table
}

/// Reads the config, creating the default one if there is none.
pub fn load(path: &Path) -> Result<Config, String> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            fs::write(path, DEFAULT).map_err(|e| format!("cannot create {}: {e}", path.display()))?;
            println!("Created {}", path.display());
            DEFAULT.into()
        }
        Err(error) => return Err(format!("cannot read {}: {error}", path.display())),
    };
    parse(&text).map_err(|e| format!("{} is not valid:\n{e}", path.display()))
}

pub fn parse(text: &str) -> Result<Config, String> {
    let config: Config = toml_edit::de::from_str(text).map_err(|e| e.to_string())?;
    let problems = problems(&config);
    if problems.is_empty() {
        Ok(config)
    } else {
        Err(problems.iter().map(|p| format!("  - {p}")).collect::<Vec<_>>().join("\n"))
    }
}

fn problems(config: &Config) -> Vec<String> {
    let mut problems = Vec::new();
    if config.pages.is_empty() {
        problems.push("there is no [[page]]; delete the file to get the default one back".into());
    }
    if !(1..=16).contains(&config.vjoy_device) {
        problems.push(format!("vjoy_device = {} must be 1 to 16", config.vjoy_device));
    }
    let mut ids = HashSet::new();
    let mut layouts = HashSet::new();
    for page in &config.pages {
        let allowed = page.layout.ids();
        if allowed.is_some() && !layouts.insert(page.layout) {
            problems.push(format!("page \"{}\": layout {:?} is already used by another page", page.title, page.layout));
        }
        for button in &page.buttons {
            let id = &button.id;
            if !ids.insert(id) {
                problems.push(format!("button \"{id}\": this id is used more than once"));
            }
            if let Some(number) = button.button.filter(|n| !(1..=BUTTON_COUNT).contains(n)) {
                problems.push(format!("button \"{id}\": button = {number} must be 1 to {BUTTON_COUNT}"));
            }
            let analog = button.mode.is_analog();
            let functions = if analog { AXES } else { FUNCTIONS };
            if let Some(function) = button.game.as_deref().filter(|f| !functions.contains(f)) {
                problems.push(format!("button \"{id}\": unknown game \"{function}\"; use one of {}", functions.join(", ")));
            }
            if let Some(number) = button.axis.filter(|n| !(1..=AXIS_COUNT).contains(n)) {
                problems.push(format!("button \"{id}\": axis = {number} must be 1 to {AXIS_COUNT}"));
            }
            if analog && (button.button.is_some() || button.key.is_some()) {
                problems.push(format!("button \"{id}\": a slider uses axis, not button or key"));
            }
            if !analog && button.axis.is_some() {
                problems.push(format!("button \"{id}\": axis needs mode = \"slider\" or \"lever\""));
            }
            if analog && page.layout != Layout::Grid {
                problems.push(format!("button \"{id}\": a slider needs a page with layout = \"grid\""));
            }
            if let Some(Err(error)) = button.key.as_deref().map(keyboard::parse) {
                problems.push(format!("button \"{id}\": key: {error}"));
            }
            if let Some(allowed) = allowed.filter(|a| !a.contains(&id.as_str())) {
                problems.push(format!(
                    "button \"{id}\": page \"{}\" only has room for {}; use a page with layout = \"grid\"",
                    page.title,
                    allowed.join(", ")
                ));
            }
            if let Some(key) = button.state.as_deref().filter(|k| !ON_OFF_KEYS.contains(k) && !NUMBER_KEYS.contains(k)) {
                problems.push(format!(
                    "button \"{id}\": unknown state \"{key}\"; use one of {}, {}",
                    ON_OFF_KEYS.join(", "),
                    NUMBER_KEYS.join(", ")
                ));
            }
            if let Some(key) = button.value.as_deref().filter(|k| !NUMBER_KEYS.contains(k)) {
                problems.push(format!("button \"{id}\": unknown value \"{key}\"; use one of {}", NUMBER_KEYS.join(", ")));
            }
        }
    }
    problems
}

#[cfg(test)]
mod tests {
    use super::*;

    fn error(text: &str) -> String {
        parse(text).err().expect("should be rejected")
    }

    fn grid(buttons: &str) -> String {
        format!("[[page]]\ntitle = \"P\"\nlayout = \"grid\"\n{buttons}")
    }

    #[test]
    fn default_is_valid_and_numbers_are_distinct() {
        let config = parse(DEFAULT).unwrap();
        let buttons: Vec<_> = config.pages.iter().flat_map(|p| &p.buttons).collect();
        let numbers: HashSet<_> = buttons.iter().map(|b| b.button).collect();
        assert_eq!(numbers.len(), buttons.len());
        // Every place in the special layouts is filled.
        for page in &config.pages {
            assert_eq!(page.layout.ids().map_or(page.buttons.len(), <[_]>::len), page.buttons.len());
        }
    }

    #[test]
    fn mode_defaults_to_tap() {
        let config = parse(&grid("[[page.button]]\nid = \"a\"\nlabel = \"A\"\nbutton = 64")).unwrap();
        assert_eq!(config.pages[0].buttons[0].mode, Mode::Tap);
        assert_eq!(config.listen, default_listen());
    }

    #[test]
    fn warns_about_buttons_the_backend_cannot_press() {
        let buttons = "[[page.button]]\nid = \"a\"\nlabel = \"A\"\nbutton = 1\n\
                       [[page.button]]\nid = \"b\"\nlabel = \"B\"\nkey = \"ctrl+k\"\ngame = \"horn\"\n";
        let missing = |backend: &str| {
            parse(&format!("backend = \"{backend}\"\n{}", grid(buttons))).unwrap().missing_fields().unwrap()
        };
        assert!(missing("scs").ends_with("`button` or `axis` in panel.toml and do nothing: b"));
        assert!(missing("direct").ends_with("`game` in panel.toml and do nothing: a"));
        assert!(missing("vjoy").ends_with("nothing: b"));
        assert!(missing("keyboard").ends_with("`key` in panel.toml and do nothing: a"));
        assert!(parse(DEFAULT).unwrap().missing_fields().is_none());
        assert!(error("vjoy_device = 17").contains("1 to 16"));
    }

    #[test]
    fn sliders_have_their_own_rules() {
        let slider = |fields: &str| grid(&format!("[[page.button]]\nid = \"s\"\nlabel = \"S\"\n{fields}\n"));
        let text = slider("game = \"trailerbrake\"\naxis = 8\nmode = \"lever\"");
        let config = parse(&text).unwrap();
        assert!(config.missing_fields().is_none());
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("panel.toml");
        fs::write(&path, &text).unwrap();
        save_pages(&path, &config.pages).unwrap();
        let saved = &load(&path).unwrap().pages[0].buttons[0];
        assert_eq!((saved.mode, saved.axis), (Mode::Lever, Some(8)));

        assert!(error(&slider("game = \"horn\"\nmode = \"slider\"")).contains("unknown game \"horn\"; use one of aforward"));
        assert!(error(&slider("axis = 9\nmode = \"slider\"")).contains("axis = 9 must be 1 to 8"));
        assert!(error(&slider("button = 1\nmode = \"slider\"")).contains("uses axis, not button"));
        assert!(error(&slider("axis = 1")).contains("axis needs mode"));
        assert!(error(&DEFAULT.replace("game = \"trailerbrake\"\nbutton = 12\nmode = \"hold\"", "game = \"trailerbrake\"\nmode = \"slider\"")).contains("needs a page with layout"));
    }

    #[test]
    fn creates_the_default_file_once() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("panel.toml");
        load(&path).unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), DEFAULT);
        fs::write(&path, grid("")).unwrap();
        assert_eq!(load(&path).unwrap().pages.len(), 1);
    }

    #[test]
    fn saving_unchanged_pages_changes_nothing() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("panel.toml");
        let text = DEFAULT.replace("vjoy_device = 1", "vjoy_device = 3 # mine");
        fs::write(&path, &text).unwrap();
        save_pages(&path, &parse(&text).unwrap().pages).unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), text);
    }

    #[test]
    fn invalid_pages_are_not_saved() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("panel.toml");
        fs::write(&path, DEFAULT).unwrap();
        let mut pages = parse(DEFAULT).unwrap().pages;
        pages[3].buttons[0].button = Some(999);
        assert!(save_pages(&path, &pages).err().unwrap().contains("999"));
        assert!(save_pages(&path, &[]).is_err());
        assert_eq!(fs::read_to_string(&path).unwrap(), DEFAULT);

        pages[3].buttons[0].button = Some(128);
        save_pages(&path, &pages).unwrap();
        assert_eq!(load(&path).unwrap().pages[3].buttons[0].button, Some(128));
        assert_eq!(fs::read_to_string(temp.path().join("panel.toml.bak")).unwrap(), DEFAULT);
    }

    #[test]
    fn reports_every_problem() {
        let error = error(&grid(
            "[[page.button]]\nid = \"a\"\nlabel = \"A\"\nbutton = 0\nstate = \"lights\"\n\
             [[page.button]]\nid = \"a\"\nlabel = \"B\"\nbutton = 129\nkey = \"f99\"\ngame = \"retarder\"\nvalue = \"beacon\"",
        ));
        for part in ["button = 0 must be 1 to 128", "button = 129", "unknown key \"f99\"", "unknown game \"retarder\"", "more than once", "state \"lights\"", "value \"beacon\""] {
            assert!(error.contains(part), "{part:?} missing in:\n{error}");
        }
    }

    #[test]
    fn rejects_typos_and_misplaced_buttons() {
        assert!(error(&grid("[[page.button]]\nid = \"a\"\nlabel = \"A\"\nbutton = 1\nmod = \"hold\"")).contains("mod"));
        assert!(error("backend = \"joystick\"").contains("joystick"));
        assert!(error("").contains("no [[page]]"));
        let horn = "[[page]]\ntitle = \"C\"\nlayout = \"cruise\"\n[[page.button]]\nid = \"horn\"\nlabel = \"H\"\nbutton = 1\n";
        assert!(error(horn).contains("layout = \"grid\""));
        assert!(error("[[page]]\ntitle = \"1\"\nlayout = \"brake\"\n[[page]]\ntitle = \"2\"\nlayout = \"brake\"").contains("already used"));
    }
}
