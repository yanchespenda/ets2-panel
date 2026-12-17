//! vJoy backend. `vJoyInterface.dll` comes with the vJoy driver and is loaded
//! at run time, so the server starts without it when another backend is used.

use crate::config::Button;
use crate::input::{number, InputBackend};
use libloading::Library;
use std::ffi::{c_int, c_uchar, c_uint};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum State {
    /// The driver is installed but not running.
    Disabled,
    /// The device has not been created.
    Missing,
    /// Another program is using the device.
    Busy,
    /// The device can be used; it has this many buttons.
    Ready(usize),
}

pub struct Driver {
    enabled: unsafe extern "C" fn() -> c_int,
    status: unsafe extern "C" fn(c_uint) -> c_int,
    buttons: unsafe extern "C" fn(c_uint) -> c_int,
    acquire: unsafe extern "C" fn(c_uint) -> c_int,
    relinquish: unsafe extern "C" fn(c_uint),
    set_button: unsafe extern "C" fn(c_int, c_uint, c_uchar) -> c_int,
    /// Keeps the functions above valid.
    _library: Library,
}

impl Driver {
    pub fn load(dll: &Path) -> Result<Self, String> {
        let error = |e: libloading::Error| format!("cannot use {}: {e}", dll.display());
        // SAFETY: this is vJoy's own DLL, and the signatures are those in its
        // vjoyinterface.h.
        unsafe {
            let library = Library::new(dll).map_err(error)?;
            Ok(Self {
                enabled: *library.get(b"vJoyEnabled\0").map_err(error)?,
                status: *library.get(b"GetVJDStatus\0").map_err(error)?,
                buttons: *library.get(b"GetVJDButtonNumber\0").map_err(error)?,
                acquire: *library.get(b"AcquireVJD\0").map_err(error)?,
                relinquish: *library.get(b"RelinquishVJD\0").map_err(error)?,
                set_button: *library.get(b"SetBtn\0").map_err(error)?,
                _library: library,
            })
        }
    }

    pub fn state(&self, device: u32) -> State {
        // SAFETY: plain calls without pointers.
        unsafe {
            if (self.enabled)() == 0 {
                return State::Disabled;
            }
            // enum VjdStat: OWN, FREE, BUSY, MISS, UNKN
            match (self.status)(device) {
                0 | 1 => State::Ready((self.buttons)(device).max(0) as usize),
                2 => State::Busy,
                _ => State::Missing,
            }
        }
    }
}

pub struct VJoy {
    driver: Driver,
    device: u32,
}

impl VJoy {
    /// `needed` is the highest button number in use.
    pub fn open(dll: &Path, device: u32, needed: usize) -> Result<Self, String> {
        let driver = Driver::load(dll)?;
        match driver.state(device) {
            State::Ready(buttons) if buttons >= needed => {}
            State::Ready(buttons) => {
                return Err(format!(
                    "vJoy device {device} has {buttons} buttons but panel.toml uses {needed}; run `ets2-panel vjoy setup`"
                ))
            }
            state => return Err(describe(state, device)),
        }
        // SAFETY: plain call without pointers.
        if unsafe { (driver.acquire)(device) } == 0 {
            return Err(format!("vJoy device {device} could not be taken over; is another program using it?"));
        }
        Ok(Self { driver, device })
    }
}

impl Drop for VJoy {
    fn drop(&mut self) {
        // SAFETY: plain call without pointers; the device was acquired in `open`.
        unsafe { (self.driver.relinquish)(self.device) };
    }
}

impl InputBackend for VJoy {
    fn inputs(&self, button: &Button) -> Vec<u16> {
        number(button)
    }

    fn send(&self, number: u16, pressed: bool) -> Result<(), String> {
        // SAFETY: plain call without pointers.
        match unsafe { (self.driver.set_button)(c_int::from(pressed), self.device, number as c_uchar) } {
            0 => Err("vJoy refused the button".into()),
            _ => Ok(()),
        }
    }
}

pub fn describe(state: State, device: u32) -> String {
    match state {
        State::Disabled => "the vJoy driver is not running; restart Windows, then run `ets2-panel vjoy setup`".into(),
        State::Missing => format!("vJoy device {device} does not exist; run `ets2-panel vjoy setup`"),
        State::Busy => format!(
            "vJoy device {device} is used by another program; close it, or set vjoy_device in panel.toml to another number"
        ),
        State::Ready(buttons) => format!("vJoy device {device} is ready, with {buttons} buttons"),
    }
}

/// Where the vJoy installer put the DLL: the registry knows, and the default
/// folder is the fallback.
#[cfg(windows)]
pub fn find_dll() -> Option<PathBuf> {
    use winreg::{enums::HKEY_LOCAL_MACHINE, RegKey};
    let uninstall = r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\{8E31F76F-74C3-47F1-9550-E041EEDC5FBB}_is1";
    let registered = RegKey::predef(HKEY_LOCAL_MACHINE)
        .open_subkey(uninstall)
        .and_then(|key| key.get_value::<String, _>("DllX64Location"))
        .map(PathBuf::from);
    let default = std::env::var_os("ProgramFiles").map(|dir| PathBuf::from(dir).join(r"vJoy\x64"));
    registered.ok().into_iter().chain(default).map(|dir| dir.join("vJoyInterface.dll")).find(|dll| dll.is_file())
}

#[cfg(not(windows))]
pub fn find_dll() -> Option<PathBuf> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::Command;

    /// Stands in for vJoyInterface.dll. Device 1 has 8 buttons, 2 is busy,
    /// 3 is missing. A button press is recorded in GetVJDStatus(100).
    const FAKE: &str = r#"
        use std::sync::atomic::{AtomicI32, Ordering::SeqCst};
        static LAST: AtomicI32 = AtomicI32::new(0);
        #[no_mangle] pub extern "C" fn vJoyEnabled() -> i32 { 1 }
        #[no_mangle] pub extern "C" fn GetVJDStatus(id: u32) -> i32 {
            match id { 1 => 1, 2 => 2, 100 => LAST.load(SeqCst), _ => 3 }
        }
        #[no_mangle] pub extern "C" fn GetVJDButtonNumber(_: u32) -> i32 { 8 }
        #[no_mangle] pub extern "C" fn AcquireVJD(_: u32) -> i32 { 1 }
        #[no_mangle] pub extern "C" fn RelinquishVJD(_: u32) { LAST.store(-1, SeqCst) }
        #[no_mangle] pub extern "C" fn SetBtn(on: i32, id: u32, button: u8) -> i32 {
            LAST.store(on * 10000 + id as i32 * 100 + button as i32, SeqCst);
            (button <= 8) as i32
        }
    "#;

    #[test]
    fn talks_to_the_dll() {
        let temp = tempfile::tempdir().unwrap();
        let (source, dll) = (temp.path().join("fake.rs"), temp.path().join("vJoyInterface.dll"));
        std::fs::write(&source, FAKE).unwrap();
        let built = Command::new("rustc").args(["--crate-type", "cdylib", "-o"]).arg(&dll).arg(&source).status();
        assert!(built.unwrap().success());

        let driver = Driver::load(&dll).unwrap();
        assert_eq!(driver.state(1), State::Ready(8));
        assert_eq!(driver.state(2), State::Busy);
        assert_eq!(driver.state(3), State::Missing);

        let error = |device, needed| VJoy::open(&dll, device, needed).err().unwrap();
        assert!(error(1, 9).contains("has 8 buttons but panel.toml uses 9"));
        assert!(error(2, 1).contains("another program"));
        assert!(error(3, 1).contains("does not exist"));

        let recorded = || unsafe { (driver.status)(100) };
        let vjoy = VJoy::open(&dll, 1, 8).unwrap();
        vjoy.send(8, true).unwrap();
        assert_eq!(recorded(), 10108);
        vjoy.send(8, false).unwrap();
        assert_eq!(recorded(), 108);
        assert!(vjoy.send(9, true).is_err());
        drop(vjoy);
        assert_eq!(recorded(), -1);
    }

    #[test]
    fn a_missing_dll_is_an_error() {
        assert!(Driver::load(Path::new("/nonexistent/vJoyInterface.dll")).is_err());
    }
}
