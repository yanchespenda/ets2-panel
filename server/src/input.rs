//! Sending button presses to the game, through one of four backends.

use crate::config::{Backend, Button, Config};
use crate::functions::FUNCTIONS;
use crate::keyboard::Keyboard;
use crate::vjoy::{self, VJoy};
use std::collections::HashMap;
use std::net::UdpSocket;
use std::sync::Mutex;

/// Where the plugin listens for button datagrams.
const PLUGIN_ADDR: &str = "127.0.0.1:25802";

pub trait InputBackend: Send + Sync {
    /// What to press for a button, in order: a button number, a
    /// function, or the keys of a combination. Empty if the button lacks the field this backend needs.
    fn inputs(&self, button: &Button) -> Vec<u16>;
    fn send(&self, input: u16, pressed: bool) -> Result<(), String>;
}

pub fn open(config: &Config) -> Result<Box<dyn InputBackend>, String> {
    Ok(match config.backend {
        Backend::Direct => Box::new(Direct(plugin_socket()?)),
        Backend::Scs => Box::new(Scs(plugin_socket()?)),
        Backend::Keyboard => Box::new(Keyboard),
        Backend::Vjoy => match vjoy::find_dll() {
            Some(dll) => {
                let needed = config.buttons().filter_map(|b| b.button).max().unwrap_or(0);
                Box::new(VJoy::open(&dll, config.vjoy_device, needed)?)
            }
            None if cfg!(windows) => return Err("vJoy is not installed; run `ets2-panel vjoy setup`".into()),
            None => Box::new(VJoyLog),
        },
    })
}

/// The input for backends that press a numbered button.
pub fn number(button: &Button) -> Vec<u16> {
    button.button.map(|number| number as u16).into_iter().collect()
}

fn plugin_socket() -> Result<UdpSocket, String> {
    UdpSocket::bind("127.0.0.1:0").map_err(|e| format!("cannot open the button socket: {e}"))
}

/// The plugin runs a game function by name; nothing has to be bound.
struct Direct(UdpSocket);

impl InputBackend for Direct {
    fn inputs(&self, button: &Button) -> Vec<u16> {
        let position = |name: &String| FUNCTIONS.iter().position(|f| f == name);
        button.game.as_ref().and_then(position).map(|at| at as u16).into_iter().collect()
    }

    fn send(&self, function: u16, pressed: bool) -> Result<(), String> {
        let packet = [&[b'F', u8::from(pressed)], FUNCTIONS[usize::from(function)].as_bytes()].concat();
        self.0.send_to(&packet, PLUGIN_ADDR).map(drop).map_err(|e| e.to_string())
    }
}

/// The plugin presses a numbered button, which the player binds in the game.
struct Scs(UdpSocket);

impl InputBackend for Scs {
    fn inputs(&self, button: &Button) -> Vec<u16> {
        number(button)
    }

    fn send(&self, number: u16, pressed: bool) -> Result<(), String> {
        let packet = [b'B', (number - 1) as u8, u8::from(pressed)];
        self.0.send_to(&packet, PLUGIN_ADDR).map(drop).map_err(|e| e.to_string())
    }
}

/// Stands in for vJoy where it does not exist, so the server can be developed
/// without Windows.
struct VJoyLog;

impl InputBackend for VJoyLog {
    fn inputs(&self, button: &Button) -> Vec<u16> {
        number(button)
    }

    fn send(&self, number: u16, pressed: bool) -> Result<(), String> {
        println!("[vjoy] button {number} {}", if pressed { "down" } else { "up" });
        Ok(())
    }
}

/// Tracks what is down. An input goes down with the first press and up with the
/// last release, so two phones can share a button and two keys a modifier.
pub struct Presses {
    backend: Box<dyn InputBackend>,
    down: Mutex<HashMap<u16, usize>>,
}

impl Presses {
    pub fn new(backend: Box<dyn InputBackend>) -> Self {
        Self { backend, down: Mutex::default() }
    }

    pub fn press(&self, button: &Button) {
        let mut down = self.down.lock().unwrap();
        for input in self.backend.inputs(button) {
            let count = down.entry(input).or_default();
            *count += 1;
            if *count == 1 {
                self.send(input, true);
            }
        }
    }

    pub fn release(&self, button: &Button) {
        let mut down = self.down.lock().unwrap();
        for input in self.backend.inputs(button).into_iter().rev() {
            match down.get_mut(&input) {
                Some(count) if *count > 1 => *count -= 1,
                Some(_) => {
                    down.remove(&input);
                    self.send(input, false);
                }
                None => {}
            }
        }
    }

    pub fn release_all(&self) {
        for (input, _) in self.down.lock().unwrap().drain() {
            self.send(input, false);
        }
    }

    fn send(&self, input: u16, pressed: bool) {
        if let Err(error) = self.backend.send(input, pressed) {
            eprintln!("could not send a button: {error}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    /// Records what a numbered backend, or the keyboard, would send.
    #[derive(Clone, Default)]
    struct Recorder(Arc<Mutex<Vec<(u16, bool)>>>);

    impl Recorder {
        fn take(&self) -> Vec<(u16, bool)> {
            std::mem::take(&mut self.0.lock().unwrap())
        }
    }

    impl InputBackend for Recorder {
        fn inputs(&self, button: &Button) -> Vec<u16> {
            if button.key.is_some() { Keyboard.inputs(button) } else { number(button) }
        }
        fn send(&self, input: u16, pressed: bool) -> Result<(), String> {
            self.0.lock().unwrap().push((input, pressed));
            Ok(())
        }
    }

    fn button(number: Option<usize>, key: Option<&str>) -> Button {
        Button {
            id: "x".into(),
            label: "X".into(),
            game: None,
            button: number,
            key: key.map(Into::into),
            mode: Default::default(),
            state: None,
            value: None,
        }
    }

    #[test]
    fn shared_button_is_released_by_the_last_finger() {
        let log = Recorder::default();
        let presses = Presses::new(Box::new(log.clone()));
        let b = button(Some(64), None);
        presses.press(&b);
        presses.press(&b);
        presses.release(&b);
        assert_eq!(log.take(), [(64, true)]);
        presses.release(&b);
        presses.release(&b);
        assert_eq!(log.take(), [(64, false)]);
    }

    #[test]
    fn combinations_nest_and_share_modifiers() {
        let log = Recorder::default();
        let presses = Presses::new(Box::new(log.clone()));
        let (k, l) = (button(None, Some("ctrl+k")), button(None, Some("ctrl+l")));
        presses.press(&k);
        presses.press(&l);
        assert_eq!(log.take(), [(0x1D, true), (0x25, true), (0x26, true)]);
        presses.release(&k);
        assert_eq!(log.take(), [(0x25, false)]);
        presses.release(&l);
        assert_eq!(log.take(), [(0x26, false), (0x1D, false)]);
    }

    #[test]
    fn release_all_lifts_only_what_is_down() {
        let log = Recorder::default();
        let presses = Presses::new(Box::new(log.clone()));
        presses.press(&button(Some(1), None));
        presses.press(&button(Some(2), None));
        presses.release(&button(Some(1), None));
        log.take();
        presses.release_all();
        presses.release_all();
        assert_eq!(log.take(), [(2, false)]);
    }

    #[test]
    fn a_button_without_the_needed_field_does_nothing() {
        let log = Recorder::default();
        let presses = Presses::new(Box::new(log.clone()));
        presses.press(&button(None, None));
        presses.release(&button(None, None));
        assert!(log.take().is_empty());
    }
}
