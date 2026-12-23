//! Stand-in for the game, for testing without ETS2.
//!
//! Calls the plugin's entry points the way the game does, feeds it a moving
//! truck, and prints every button event the plugin hands back.
//!
//!     cargo run -p ets2-panel-plugin --example fakegame -- 30
//!
//! The first argument is how many seconds to run; an optional second one is
//! when to pause (for 3 seconds). Add `ats` at the end to be American Truck
//! Simulator, or `brand=renault model=etech_t` to drive another truck than a Scania S.

use ets2_panel_plugin::sdk::*;
use ets2_panel_plugin::{scs_input_init, scs_input_shutdown, scs_telemetry_init, scs_telemetry_shutdown};
use std::ffi::{c_void, CStr, CString};
use std::sync::Mutex;
use std::time::{Duration, Instant};

struct ChannelSub {
    name: String,
    ty: scs_value_type_t,
    callback: scs_telemetry_channel_callback_t,
    context: usize,
}

static CHANNELS: Mutex<Vec<ChannelSub>> = Mutex::new(Vec::new());
static EVENTS: Mutex<Vec<(scs_event_t, scs_telemetry_event_callback_t)>> = Mutex::new(Vec::new());
/// Callback, context and inputs (name and type) of each registered device.
static DEVICES: Mutex<Vec<(scs_input_event_callback_t, usize, Vec<(String, scs_value_type_t)>)>> = Mutex::new(Vec::new());

unsafe extern "system" fn log(level: i32, message: scs_string_t) {
    println!("[game log {level}] {}", CStr::from_ptr(message).to_string_lossy());
}

unsafe extern "system" fn register_event(
    event: scs_event_t,
    callback: scs_telemetry_event_callback_t,
    _context: scs_context_t,
) -> scs_result_t {
    EVENTS.lock().unwrap().push((event, callback));
    SCS_RESULT_OK
}

unsafe extern "system" fn unregister_event(_event: scs_event_t) -> scs_result_t {
    SCS_RESULT_OK
}

unsafe extern "system" fn register_channel(
    name: scs_string_t,
    _index: u32,
    ty: scs_value_type_t,
    _flags: u32,
    callback: scs_telemetry_channel_callback_t,
    context: scs_context_t,
) -> scs_result_t {
    CHANNELS.lock().unwrap().push(ChannelSub {
        name: CStr::from_ptr(name).to_string_lossy().into_owned(),
        ty,
        callback,
        context: context as usize,
    });
    SCS_RESULT_OK
}

unsafe extern "system" fn unregister_channel(_name: scs_string_t, _index: u32, _ty: scs_value_type_t) -> scs_result_t {
    SCS_RESULT_OK
}

unsafe extern "system" fn register_device(device: *const scs_input_device_t) -> scs_result_t {
    let device = &*device;
    let inputs = std::slice::from_raw_parts(device.inputs, device.input_count as usize);
    let names = inputs
        .iter()
        .map(|input| (CStr::from_ptr(input.display_name).to_string_lossy().into_owned(), input.value_type))
        .collect::<Vec<_>>();
    println!(
        "[game] device '{}' ({}) registered with {} inputs, first '{}', last '{}'",
        CStr::from_ptr(device.display_name).to_string_lossy(),
        CStr::from_ptr(device.name).to_string_lossy(),
        names.len(),
        names.first().map_or("-", |(name, _)| name),
        names.last().map_or("-", |(name, _)| name),
    );
    DEVICES.lock().unwrap().push((device.input_event_callback, device.callback_context as usize, names));
    SCS_RESULT_OK
}

fn common() -> scs_sdk_init_params_v100_t {
    scs_sdk_init_params_v100_t {
        game_name: c"Fake Truck Simulator".as_ptr(),
        game_id: if std::env::args().any(|a| a == "ats") { c"ats".as_ptr() } else { c"eut2".as_ptr() },
        game_version: (1 << 16) | 18,
        _padding: 0,
        log: Some(log),
    }
}

fn fire(event: scs_event_t, info: *const c_void) {
    for (registered, callback) in EVENTS.lock().unwrap().iter() {
        if *registered == event {
            unsafe { callback.unwrap()(event, info, std::ptr::null_mut()) };
        }
    }
}

fn value(ty: scs_value_type_t, number: f64) -> scs_value_t {
    let mut data = scs_value_data_t { _raw: [0; 5] };
    match ty {
        SCS_VALUE_TYPE_BOOL => data.value_bool = (number != 0.0) as u8,
        SCS_VALUE_TYPE_S32 => data.value_s32 = number as i32,
        SCS_VALUE_TYPE_U32 => data.value_u32 = number as u32,
        _ => data.value_float = number as f32,
    }
    scs_value_t { type_: ty, _padding: 0, data }
}

fn attribute(name: &CStr, value: scs_value_t) -> scs_named_value_t {
    scs_named_value_t { name: name.as_ptr(), index: u32::MAX, _padding: 0, value }
}

fn text(string: &CStr) -> scs_value_t {
    scs_value_t { type_: SCS_VALUE_TYPE_STRING, _padding: 0, data: scs_value_data_t { value_string: string.as_ptr() } }
}

/// Passes a configuration to the plugin, ended by an entry without a name.
fn configure(id: &CStr, mut attributes: Vec<scs_named_value_t>) {
    attributes.push(scs_named_value_t { name: std::ptr::null(), index: 0, _padding: 0, value: value(SCS_VALUE_TYPE_U32, 0.0) });
    let config = scs_telemetry_configuration_t { id: id.as_ptr(), attributes: attributes.as_ptr() };
    fire(SCS_TELEMETRY_EVENT_CONFIGURATION, &config as *const _ as *const c_void);
}

/// Button name or game function -> on/off channel it toggles. The buttons are
/// "bound" like the default `panel.toml` suggests. Retarder, wipers and cruise
/// control are handled separately.
const TOGGLES: &[(&str, &str, &str)] = &[
    ("Button 03", "engbraketog", "truck.brake.motor"),
    ("Button 11", "parkingbrake", "truck.brake.parking"),
    ("Button 18", "liftaxle", "truck.lift_axle"),
    ("Button 19", "liftaxlet", "truck.trailer.lift_axle"),
    ("Button 20", "light", "truck.light.beam.low"),
    ("Button 21", "lightpark", "truck.light.parking"),
    ("Button 22", "hblight", "truck.light.beam.high"),
    ("Button 23", "beacon", "truck.light.beacon"),
    ("Button 24", "flasher4way", "truck.hazard.warning"),
    ("Button 25", "lblinker", "truck.lblinker"),
    ("Button 26", "rblinker", "truck.rblinker"),
    ("Button 28", "engine", "truck.engine.enabled"),
    ("Button 29", "engineelect", "truck.electric.enabled"),
    ("Button 30", "diflock", "truck.differential_lock"),
];

fn main() {
    let mut args = std::env::args().skip(1).map(|s| s.parse().ok());
    let seconds: u64 = args.next().flatten().unwrap_or(20);
    let pause_at: Option<u64> = args.next().flatten();

    let telemetry_params = scs_telemetry_init_params_v100_t {
        common: common(),
        register_for_event: Some(register_event),
        unregister_from_event: Some(unregister_event),
        register_for_channel: Some(register_channel),
        unregister_from_channel: Some(unregister_channel),
    };
    let input_params = scs_input_init_params_v100_t { common: common(), register_device: Some(register_device) };
    unsafe {
        assert_eq!(scs_telemetry_init((1 << 16) | 1, &telemetry_params), SCS_RESULT_OK);
        assert_eq!(scs_input_init(SCS_INPUT_VERSION_1_00, &input_params), SCS_RESULT_OK);
    }

    let option = |name: &str, default: &str| {
        std::env::args().find_map(|a| a.strip_prefix(name).map(str::to_owned)).unwrap_or(default.into())
    };
    let (brand, model) = (option("brand=", "scania"), option("model=", "s_2016"));
    let id = CString::new(format!("vehicle.{brand}.{model}")).unwrap();
    let brand_name = CString::new(brand.to_uppercase()).unwrap();
    let brand = CString::new(brand).unwrap();
    configure(
        c"truck",
        vec![
            attribute(c"brand_id", text(&brand)),
            attribute(c"brand", text(&brand_name)),
            attribute(c"id", text(&id)),
            attribute(c"name", text(c"\"XG+\" \\ 480")),
            attribute(c"retarder.steps", value(SCS_VALUE_TYPE_U32, 3.0)),
            attribute(c"fuel.capacity", value(SCS_VALUE_TYPE_FLOAT, 600.0)),
            attribute(c"adblue.capacity", value(SCS_VALUE_TYPE_FLOAT, 80.0)),
        ],
    );
    configure(c"controls", vec![attribute(c"shifter.type", text(c"automatic"))]);
    fire(SCS_TELEMETRY_EVENT_STARTED, std::ptr::null());

    let start = Instant::now();
    let mut retarder = 0u32;
    let mut wipers = 0u32;
    let mut cruise = 80.0;
    let mut cruise_on = true;
    let mut on = vec!["truck.engine.enabled", "truck.electric.enabled", "truck.light.beam.low"];
    let mut paused = false;
    let mut axes = std::collections::HashMap::new();
    while start.elapsed() < Duration::from_secs(seconds) {
        let t = start.elapsed().as_secs_f64();
        let pause = pause_at.is_some_and(|at| (at..at + 3).contains(&start.elapsed().as_secs()));
        if pause != paused {
            paused = pause;
            fire(if paused { SCS_TELEMETRY_EVENT_PAUSED } else { SCS_TELEMETRY_EVENT_STARTED }, std::ptr::null());
        }
        let speed = 22.0 + 6.0 * (t / 4.0).sin(); // m/s
        let blink = |side| f64::from((on.contains(&side) || on.contains(&"truck.hazard.warning")) && t % 0.8 < 0.4);
        for sub in CHANNELS.lock().unwrap().iter() {
            let number = match sub.name.as_str() {
                "truck.speed" => speed,
                "truck.engine.rpm" => 1100.0 + 300.0 * (t / 2.0).sin(),
                "truck.displayed.gear" => 11.0,
                "truck.cruise_control" => if cruise_on { cruise / 3.6 } else { 0.0 },
                "truck.navigation.speed.limit" => 90.0 / 3.6,
                "truck.brake.retarder" => f64::from(retarder),
                "truck.wipers" => f64::from(wipers),
                "truck.fuel.amount" => 420.0 - t,
                "truck.brake.air.pressure" => 118.0,
                "truck.light.lblinker" => blink("truck.lblinker"),
                "truck.light.rblinker" => blink("truck.rblinker"),
                "truck.effective.throttle" => (t / 2.0).sin().max(0.0),
                "truck.effective.brake" => (-(t / 2.0).sin()).max(0.0),
                "truck.adblue" => 52.0,
                "truck.fuel.range" => 1240.0,
                "truck.fuel.consumption.average" => 0.274,
                "truck.water.temperature" => 88.0,
                "truck.oil.temperature" => 96.0,
                "truck.odometer" => 182_450.0 + t * speed / 1000.0,
                "game.time" => 602.0 + t / 3.0,
                name => f64::from(on.contains(&name)),
            };
            let v = value(sub.ty, number);
            let name = CString::new(sub.name.as_str()).unwrap();
            unsafe { sub.callback.unwrap()(name.as_ptr(), u32::MAX, &v, sub.context as scs_context_t) };
        }
        fire(SCS_TELEMETRY_EVENT_FRAME_END, std::ptr::null());

        // Poll the input devices the way the game does each frame.
        for (callback, context, names) in DEVICES.lock().unwrap().iter() {
            let mut flags = SCS_INPUT_EVENT_CALLBACK_FLAG_FIRST_IN_FRAME;
            loop {
                let mut event = scs_input_event_t { input_index: 0, value: scs_input_event_value_t { _sizing: [0.0; 6] } };
                let result = unsafe { callback.unwrap()(&mut event, flags, *context as scs_context_t) };
                flags = 0;
                if result != SCS_RESULT_OK {
                    break;
                }
                let Some((name, ty)) = names.get(event.input_index as usize) else { continue };
                if *ty == SCS_VALUE_TYPE_FLOAT {
                    let value = unsafe { event.value.value_float };
                    // The server repeats values; only show changes.
                    if axes.insert(name.clone(), value) != Some(value) {
                        println!("[game] {name} = {value:.2}");
                    }
                    continue;
                }
                let pressed = unsafe { event.value.value_bool } != 0;
                println!("[game] {name} {}", if pressed { "DOWN" } else { "up" });
                if pressed {
                    match name.as_str() {
                        "Button 01" | "retarderup" => retarder = (retarder + 1).min(3),
                        "Button 02" | "retarderdown" => retarder = retarder.saturating_sub(1),
                        // Like the real game, this never goes back to off.
                        "Button 27" | "wipers" => wipers = (wipers + 1).min(3),
                        "wipersback" => wipers = wipers.saturating_sub(1),
                        "wipers0" => wipers = 0,
                        "Button 04" | "cruiectrl" => cruise_on = !cruise_on,
                        "Button 05" | "cruiectrlinc" => cruise += 1.0,
                        "Button 06" | "cruiectrldec" => cruise -= 1.0,
                        "Button 07" | "cruiectrlres" => cruise_on = true,
                        name => {
                            if let Some((.., channel)) = TOGGLES.iter().find(|(b, f, _)| *b == name || *f == name) {
                                match on.iter().position(|c| c == channel) {
                                    Some(at) => drop(on.remove(at)),
                                    None => on.push(channel),
                                }
                            }
                        }
                    }
                }
            }
        }
        std::thread::sleep(Duration::from_millis(16));
    }

    unsafe {
        scs_input_shutdown();
        scs_telemetry_shutdown();
    }
    println!("[game] shut down");
}
