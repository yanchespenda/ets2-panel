//! Keyboard backend, and the key names used in `panel.toml`.

use crate::config::Button;
use crate::input::InputBackend;

/// Set in a key code for keys whose scancode has the 0xE0 prefix.
const EXTENDED: u16 = 0xE000;

const MODIFIERS: &[(&str, u16)] = &[
    ("ctrl", 0x1D),
    ("shift", 0x2A),
    ("alt", 0x38),
    ("rctrl", EXTENDED | 0x1D),
    ("rshift", 0x36),
    ("ralt", EXTENDED | 0x38),
];

/// Scancodes (set 1). They name a position on the keyboard, so on a non-US
/// layout the names are those of the US key in the same place.
const KEYS: &[(&str, u16)] = &[
    ("a", 0x1E), ("b", 0x30), ("c", 0x2E), ("d", 0x20), ("e", 0x12), ("f", 0x21), ("g", 0x22), ("h", 0x23),
    ("i", 0x17), ("j", 0x24), ("k", 0x25), ("l", 0x26), ("m", 0x32), ("n", 0x31), ("o", 0x18), ("p", 0x19),
    ("q", 0x10), ("r", 0x13), ("s", 0x1F), ("t", 0x14), ("u", 0x16), ("v", 0x2F), ("w", 0x11), ("x", 0x2D),
    ("y", 0x15), ("z", 0x2C),
    ("1", 0x02), ("2", 0x03), ("3", 0x04), ("4", 0x05), ("5", 0x06), ("6", 0x07), ("7", 0x08), ("8", 0x09),
    ("9", 0x0A), ("0", 0x0B),
    ("f1", 0x3B), ("f2", 0x3C), ("f3", 0x3D), ("f4", 0x3E), ("f5", 0x3F), ("f6", 0x40), ("f7", 0x41), ("f8", 0x42),
    ("f9", 0x43), ("f10", 0x44), ("f11", 0x57), ("f12", 0x58), ("f13", 0x64), ("f14", 0x65), ("f15", 0x66),
    ("f16", 0x67), ("f17", 0x68), ("f18", 0x69), ("f19", 0x6A), ("f20", 0x6B), ("f21", 0x6C), ("f22", 0x6D),
    ("f23", 0x6E), ("f24", 0x76),
    ("-", 0x0C), ("=", 0x0D), ("[", 0x1A), ("]", 0x1B), (";", 0x27), ("'", 0x28), ("`", 0x29), ("\\", 0x2B),
    (",", 0x33), (".", 0x34), ("/", 0x35),
    ("space", 0x39), ("enter", 0x1C), ("tab", 0x0F), ("esc", 0x01), ("backspace", 0x0E),
    ("insert", EXTENDED | 0x52), ("delete", EXTENDED | 0x53), ("home", EXTENDED | 0x47), ("end", EXTENDED | 0x4F),
    ("pageup", EXTENDED | 0x49), ("pagedown", EXTENDED | 0x51),
    ("up", EXTENDED | 0x48), ("down", EXTENDED | 0x50), ("left", EXTENDED | 0x4B), ("right", EXTENDED | 0x4D),
    ("numpad0", 0x52), ("numpad1", 0x4F), ("numpad2", 0x50), ("numpad3", 0x51), ("numpad4", 0x4B),
    ("numpad5", 0x4C), ("numpad6", 0x4D), ("numpad7", 0x47), ("numpad8", 0x48), ("numpad9", 0x49),
    ("numpad.", 0x53), ("numpad-", 0x4A), ("numpad*", 0x37), ("numpad/", EXTENDED | 0x35),
    ("numpadplus", 0x4E), ("numpadenter", EXTENDED | 0x1C),
];

/// Key codes for a name like `k`, `F13` or `ctrl+numpad1`, in the order they
/// are pressed.
pub fn parse(text: &str) -> Result<Vec<u16>, String> {
    let find = |table: &[(&str, u16)], name: &str| table.iter().find(|(n, _)| *n == name).map(|(_, code)| *code);
    let text = text.to_ascii_lowercase();
    let mut names: Vec<&str> = text.split('+').map(str::trim).collect();
    let last = names.pop().unwrap_or_default();
    let mut codes = Vec::new();
    for name in names {
        codes.push(find(MODIFIERS, name).ok_or_else(|| {
            format!("\"{name}\" cannot come before \"+\"; use ctrl, shift, alt, rctrl, rshift or ralt (\"+\" itself is \"shift+=\" or \"numpadplus\")")
        })?);
    }
    codes.push(find(KEYS, last).or_else(|| find(MODIFIERS, last)).ok_or_else(|| format!("unknown key \"{last}\""))?);
    Ok(codes)
}

pub struct Keyboard;

impl InputBackend for Keyboard {
    fn inputs(&self, button: &Button) -> Vec<u16> {
        button.key.as_deref().and_then(|key| parse(key).ok()).unwrap_or_default()
    }

    #[cfg(windows)]
    fn send(&self, code: u16, pressed: bool) -> Result<(), String> {
        use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
            SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_EXTENDEDKEY, KEYEVENTF_KEYUP,
            KEYEVENTF_SCANCODE,
        };
        let mut flags = KEYEVENTF_SCANCODE;
        if code & EXTENDED != 0 {
            flags |= KEYEVENTF_EXTENDEDKEY;
        }
        if !pressed {
            flags |= KEYEVENTF_KEYUP;
        }
        let key = KEYBDINPUT { wVk: 0, wScan: code & 0xFF, dwFlags: flags, time: 0, dwExtraInfo: 0 };
        let input = INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: key } };
        // SAFETY: one initialised INPUT is passed, with its size.
        match unsafe { SendInput(1, &input, size_of::<INPUT>() as i32) } {
            1 => Ok(()),
            _ => Err(format!("Windows refused the key: {}", std::io::Error::last_os_error())),
        }
    }

    /// Only logs, so the server can be developed without Windows.
    #[cfg(not(windows))]
    fn send(&self, code: u16, pressed: bool) -> Result<(), String> {
        let name = KEYS.iter().chain(MODIFIERS).find(|(_, c)| *c == code).map_or("?", |(name, _)| name);
        println!("[keyboard] {name} {}", if pressed { "down" } else { "up" });
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn parses_single_keys_in_any_case() {
        assert_eq!(parse("k"), Ok(vec![0x25]));
        assert_eq!(parse("F13"), Ok(vec![0x64]));
        assert_eq!(parse("Numpad1"), Ok(vec![0x4F]));
        assert_eq!(parse("up"), Ok(vec![0xE048]));
        assert_eq!(parse("rctrl"), Ok(vec![0xE01D]));
    }

    #[test]
    fn parses_combinations_in_press_order() {
        assert_eq!(parse("ctrl+k"), Ok(vec![0x1D, 0x25]));
        assert_eq!(parse(" Ctrl + Shift + F2 "), Ok(vec![0x1D, 0x2A, 0x3C]));
        assert_eq!(parse("alt+numpad-"), Ok(vec![0x38, 0x4A]));
    }

    #[test]
    fn rejects_what_it_does_not_know() {
        assert!(parse("").is_err());
        assert!(parse("f25").unwrap_err().contains("f25"));
        assert!(parse("k+ctrl").unwrap_err().contains("\"k\" cannot come before"));
        assert!(parse("ctrl+").is_err());
        assert!(parse("+").is_err());
    }

    #[test]
    fn every_key_has_its_own_name_and_code() {
        let all: Vec<_> = KEYS.iter().chain(MODIFIERS).collect();
        assert_eq!(all.iter().map(|(name, _)| name).collect::<HashSet<_>>().len(), all.len());
        assert_eq!(all.iter().map(|(_, code)| code).collect::<HashSet<_>>().len(), all.len());
        for (name, code) in all {
            assert_eq!(parse(name), Ok(vec![*code]));
        }
    }

    /// Asks Windows which key each code is. Only the codes that differ from a
    /// plain typewriter key: those are the easy ones to get wrong.
    #[cfg(windows)]
    #[test]
    fn windows_agrees_on_the_codes() {
        use windows_sys::Win32::UI::Input::KeyboardAndMouse::{MapVirtualKeyW, MAPVK_VSC_TO_VK_EX};
        let expected = (1..=24).map(|n| (format!("f{n}"), 0x6F + n)).chain(
            [
                ("pageup", 0x21), ("pagedown", 0x22), ("end", 0x23), ("home", 0x24), ("left", 0x25), ("up", 0x26),
                ("right", 0x27), ("down", 0x28), ("insert", 0x2D), ("delete", 0x2E), ("numpad/", 0x6F),
                ("numpadenter", 0x0D), ("shift", 0xA0), ("rshift", 0xA1), ("ctrl", 0xA2), ("rctrl", 0xA3),
                ("alt", 0xA4), ("ralt", 0xA5),
            ]
            .map(|(name, vk)| (name.to_owned(), vk)),
        );
        for (name, vk) in expected {
            let code = parse(&name).unwrap()[0];
            // SAFETY: plain call without pointers.
            assert_eq!(unsafe { MapVirtualKeyW(code.into(), MAPVK_VSC_TO_VK_EX) }, vk, "{name}");
        }
    }

    /// Really presses keys, but only ones that do nothing by themselves.
    #[cfg(windows)]
    #[test]
    fn presses_real_keys() {
        use windows_sys::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
        // SAFETY: plain call without pointers.
        let is_down = |vk| unsafe { GetAsyncKeyState(vk) } < 0;
        for (name, vk) in [("f13", 0x7C), ("f24", 0x87), ("ctrl", 0xA2), ("rctrl", 0xA3)] {
            let code = parse(name).unwrap()[0];
            for pressed in [true, false] {
                Keyboard.send(code, pressed).unwrap();
                std::thread::sleep(std::time::Duration::from_millis(50));
                assert_eq!(is_down(vk), pressed, "{name}");
            }
        }
    }
}
