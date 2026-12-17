//! Game functions the panel can press directly, without the player binding them.
//! Also compiled into the server, to check `panel.toml`.
//!
//! These are names of mixes in `controls.sii` whose expression contains
//! `semantical.<name>`, which is how the SDK says to recognise supported ones.
//! Only on/off functions; the ones the server sends are looked up by name.

pub const FUNCTIONS: &[&str] = &[
    "engine", "engineelect", "ignitionoff", "ignitionon", "ignitionstrt",
    "light", "lightoff", "lightpark", "lighton", "hblight", "lighthorn", "beacon", "flasher4way", "lblinker",
    "lblinkerh", "rblinker", "rblinkerh",
    "wipers", "wipersback", "wipers0", "wipers1", "wipers2", "wipers3", "wipers4", "horn", "airhorn",
    "motorbrake", "engbraketog", "engbrakeup", "engbrakedwn", "engbrakeauto", "retarderup", "retarderdown",
    "retarder0", "retarder1", "retarder2", "retarder3", "retarder4", "retarder5", "retarderauto",
    "parkingbrake", "trailerbrake", "cruiectrl", "cruiectrlinc", "cruiectrldec", "cruiectrlres", "accmode",
    "laneassist", "laneassmode",
    "frontsuspup", "frontsuspdwn", "rearsuspup", "rearsuspdwn", "suspreset", "trlrsuspup", "trlrsuspdwn",
    "liftaxle", "liftaxlet", "slideaxlefwd", "slideaxlebwd", "slideaxleman", "diflock", "tranpwrmode",
    "gearup", "geardown", "geardrive", "gearreverse", "gear0", "lwinopen", "lwinclose", "rwinopen",
    "rwinclose", "showmirrors",
    "attach", "activate", "display", "infotainment", "tripreset", "radio", "radionext", "radioprev",
    "radioup", "radiodown",
    "cam1", "cam2", "cam3", "cam4", "cam5", "cam6", "cam7", "cam8", "camcycle", "lookleft", "lookright",
    "quickpark", "quicksave", "screenshot",
];

/// Functions with a value from 0 to 1. The first three are pedals in
/// `controls.sii`; that the trailer brake is gradual is an assumption.
pub const AXES: &[&str] = &["aforward", "abackward", "clutch", "trailerbrake"];

/// Axes on the bindable device, besides its buttons.
pub const AXIS_COUNT: usize = 8;
