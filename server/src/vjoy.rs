//! vJoy backend. `vJoyInterface.dll` comes with the vJoy driver and is loaded
//! at run time, so the server starts without it when another backend is used.

use crate::config::Button;
use crate::functions::AXIS_COUNT;
use crate::input::{axis_number, number, InputBackend};
use libloading::Library;
use std::ffi::{c_int, c_long, c_uchar, c_uint};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum State {
    /// The driver is installed but not running.
    Disabled,
    /// The device has not been created.
    Missing,
    /// Another program is using the device.
    Busy,
    /// The device can be used.
    Ready { buttons: usize, axes: usize },
}

/// HID usages of vJoy's axes: X, Y, Z, RX, RY, RZ and two sliders.
const FIRST_AXIS: c_uint = 0x30;
/// What SetAxis accepts.
const AXIS_MIN: c_long = 1;
const AXIS_MAX: c_long = 0x8000;

pub struct Driver {
    enabled: unsafe extern "C" fn() -> c_int,
    status: unsafe extern "C" fn(c_uint) -> c_int,
    buttons: unsafe extern "C" fn(c_uint) -> c_int,
    axis_exists: unsafe extern "C" fn(c_uint, c_uint) -> c_int,
    acquire: unsafe extern "C" fn(c_uint) -> c_int,
    relinquish: unsafe extern "C" fn(c_uint),
    set_button: unsafe extern "C" fn(c_int, c_uint, c_uchar) -> c_int,
    set_axis: unsafe extern "C" fn(c_long, c_uint, c_uint) -> c_int,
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
                axis_exists: *library.get(b"GetVJDAxisExist\0").map_err(error)?,
                acquire: *library.get(b"AcquireVJD\0").map_err(error)?,
                relinquish: *library.get(b"RelinquishVJD\0").map_err(error)?,
                set_button: *library.get(b"SetBtn\0").map_err(error)?,
                set_axis: *library.get(b"SetAxis\0").map_err(error)?,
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
                0 | 1 => State::Ready {
                    buttons: (self.buttons)(device).max(0) as usize,
                    axes: (0..AXIS_COUNT as c_uint)
                        .take_while(|axis| (self.axis_exists)(device, FIRST_AXIS + axis) != 0)
                        .count(),
                },
                2 => State::Busy,
                _ => State::Missing,
            }
        }
    }
}

pub struct VJoy {
    driver: Driver,
    device: u32,
    axes: usize,
}

impl VJoy {
    /// `buttons` and `axes` are the highest numbers in use.
    pub fn open(dll: &Path, device: u32, buttons: usize, axes: usize) -> Result<Self, String> {
        let driver = Driver::load(dll)?;
        match driver.state(device) {
            State::Ready { buttons: b, axes: a } if b >= buttons && a >= axes => {}
            State::Ready { buttons: b, axes: a } => {
                return Err(format!(
                    "vJoy device {device} has {b} buttons and {a} axes, but panel.toml uses {buttons} and {axes}; \
                     run `ets2-panel vjoy setup`"
                ))
            }
            state => return Err(describe(state, device)),
        }
        // SAFETY: plain call without pointers.
        if unsafe { (driver.acquire)(device) } == 0 {
            return Err(format!("vJoy device {device} could not be taken over; is another program using it?"));
        }
        let vjoy = Self { driver, device, axes };
        // vJoy starts axes in the middle, which would be a pedal half pressed.
        for axis in vjoy.idle_axes() {
            vjoy.move_axis(axis, 0)?;
        }
        Ok(vjoy)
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

    fn axis(&self, slider: &Button) -> Option<u16> {
        axis_number(slider)
    }

    /// A program that opens the device later only sees positions sent after
    /// that; until then it takes every axis to be in the middle.
    fn idle_axes(&self) -> Vec<u16> {
        (1..=self.axes as u16).collect()
    }

    fn move_axis(&self, number: u16, value: u16) -> Result<(), String> {
        let position = AXIS_MIN + c_long::from(value) * (AXIS_MAX - AXIS_MIN) / c_long::from(u16::MAX);
        let axis = FIRST_AXIS + c_uint::from(number) - 1;
        // SAFETY: plain call without pointers.
        match unsafe { (self.driver.set_axis)(position, self.device, axis) } {
            0 => Err("vJoy refused the axis".into()),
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
        State::Ready { buttons, axes } => {
            format!("vJoy device {device} is ready, with {buttons} buttons and {axes} axes")
        }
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

    /// Stands in for vJoyInterface.dll. Device 1 has 8 buttons and 2 axes, 2 is
    /// busy, 3 is missing. GetVJDStatus(100) returns the last call.
    const FAKE: &str = r#"
        use std::sync::atomic::{AtomicI32, Ordering::SeqCst};
        static LAST: AtomicI32 = AtomicI32::new(0);
        #[no_mangle] pub extern "C" fn vJoyEnabled() -> i32 { 1 }
        #[no_mangle] pub extern "C" fn GetVJDStatus(id: u32) -> i32 {
            match id { 1 => 1, 2 => 2, 100 => LAST.load(SeqCst), _ => 3 }
        }
        #[no_mangle] pub extern "C" fn GetVJDButtonNumber(_: u32) -> i32 { 8 }
        #[no_mangle] pub extern "C" fn GetVJDAxisExist(_: u32, axis: u32) -> i32 { (axis < 0x32) as i32 }
        #[no_mangle] pub extern "C" fn SetAxis(value: std::ffi::c_long, _: u32, axis: u32) -> i32 {
            LAST.store(axis as i32 * 100000 + value as i32, SeqCst);
            1
        }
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
        assert_eq!(driver.state(1), State::Ready { buttons: 8, axes: 2 });
        assert_eq!(driver.state(2), State::Busy);
        assert_eq!(driver.state(3), State::Missing);

        let error = |device, buttons, axes| VJoy::open(&dll, device, buttons, axes).err().unwrap();
        assert!(error(1, 9, 0).contains("has 8 buttons and 2 axes, but panel.toml uses 9 and 0"));
        assert!(error(1, 8, 3).contains("uses 8 and 3"));
        assert!(error(2, 1, 0).contains("another program"));
        assert!(error(3, 1, 0).contains("does not exist"));

        let recorded = || unsafe { (driver.status)(100) };
        let vjoy = VJoy::open(&dll, 1, 8, 2).unwrap();
        assert_eq!(vjoy.idle_axes(), [1, 2]);
        assert_eq!(recorded(), 0x31 * 100000 + 1);
        vjoy.move_axis(1, u16::MAX).unwrap();
        assert_eq!(recorded(), 0x30 * 100000 + 0x8000);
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
