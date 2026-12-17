//! ETS2 Panel plugin.
//!
//! Loaded by the game from `bin/win_x64/plugins`. It does two things:
//!
//! * Telemetry API: subscribes to a handful of truck channels and sends them
//!   as one small JSON datagram to the panel server (UDP, localhost).
//! * Input API: registers two virtual devices and feeds them with presses the
//!   panel server sends over UDP. One has [`BUTTON_COUNT`] buttons that can be
//!   bound in the game's controls menu; the other is connected directly to the
//!   game functions in [`FUNCTIONS`].
//!
//! Everything runs on the game's own callbacks. There are no threads and no
//! blocking calls, and nothing here may panic: a panic would take the game
//! down with it.

pub mod functions;
pub mod sdk;

use functions::FUNCTIONS;
use sdk::*;
use std::collections::VecDeque;
use std::ffi::{c_void, CStr, CString};
use std::fmt::Write as _;
use std::net::UdpSocket;
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// Where telemetry datagrams are sent (the panel server listens here).
pub const TELEMETRY_ADDR: &str = "127.0.0.1:25801";
/// Where the plugin listens for button datagrams from the panel server.
pub const INPUT_ADDR: &str = "127.0.0.1:25802";
/// Number of virtual buttons on the device.
pub const BUTTON_COUNT: usize = 64;
/// First byte of a button datagram: `[BUTTON_PACKET, index, pressed]`.
pub const BUTTON_PACKET: u8 = b'B';
/// First byte of a function datagram: `[FUNCTION_PACKET, pressed, name...]`.
/// By name, so a server and plugin of different versions cannot mix them up.
pub const FUNCTION_PACKET: u8 = b'F';

/// Positions in [`Input::queues`], also passed to the game as callback context.
const BUTTONS: usize = 0;
const DIRECT: usize = 1;
/// A device the game does not read must not make its queue grow forever.
const MAX_QUEUED: usize = 256;

const SEND_INTERVAL: Duration = Duration::from_millis(100);

#[derive(Clone, Copy)]
enum Kind {
    Bool,
    Int,
    Float,
}

struct Channel {
    name: &'static CStr,
    ty: scs_value_type_t,
    /// Key in the JSON sent to the server.
    key: &'static str,
    kind: Kind,
    scale: f64,
}

const fn ch(name: &'static CStr, ty: scs_value_type_t, key: &'static str, kind: Kind, scale: f64) -> Channel {
    Channel { name, ty, key, kind, scale }
}

const MS_TO_KMH: f64 = 3.6;

static CHANNELS: &[Channel] = &[
    ch(c"truck.speed", SCS_VALUE_TYPE_FLOAT, "speed_kmh", Kind::Float, MS_TO_KMH),
    ch(c"truck.engine.rpm", SCS_VALUE_TYPE_FLOAT, "rpm", Kind::Float, 1.0),
    ch(c"truck.displayed.gear", SCS_VALUE_TYPE_S32, "gear", Kind::Int, 1.0),
    ch(c"truck.cruise_control", SCS_VALUE_TYPE_FLOAT, "cruise_kmh", Kind::Float, MS_TO_KMH),
    ch(c"truck.navigation.speed.limit", SCS_VALUE_TYPE_FLOAT, "speed_limit_kmh", Kind::Float, MS_TO_KMH),
    ch(c"truck.brake.parking", SCS_VALUE_TYPE_BOOL, "parking_brake", Kind::Bool, 1.0),
    ch(c"truck.brake.motor", SCS_VALUE_TYPE_BOOL, "engine_brake", Kind::Bool, 1.0),
    ch(c"truck.brake.retarder", SCS_VALUE_TYPE_U32, "retarder", Kind::Int, 1.0),
    ch(c"truck.brake.air.pressure", SCS_VALUE_TYPE_FLOAT, "air_pressure", Kind::Float, 1.0),
    ch(c"truck.fuel.amount", SCS_VALUE_TYPE_FLOAT, "fuel", Kind::Float, 1.0),
    ch(c"truck.electric.enabled", SCS_VALUE_TYPE_BOOL, "electric_on", Kind::Bool, 1.0),
    ch(c"truck.engine.enabled", SCS_VALUE_TYPE_BOOL, "engine_on", Kind::Bool, 1.0),
    ch(c"truck.lblinker", SCS_VALUE_TYPE_BOOL, "blinker_l", Kind::Bool, 1.0),
    ch(c"truck.rblinker", SCS_VALUE_TYPE_BOOL, "blinker_r", Kind::Bool, 1.0),
    ch(c"truck.hazard.warning", SCS_VALUE_TYPE_BOOL, "hazard", Kind::Bool, 1.0),
    ch(c"truck.light.parking", SCS_VALUE_TYPE_BOOL, "parking_lights", Kind::Bool, 1.0),
    ch(c"truck.light.beam.low", SCS_VALUE_TYPE_BOOL, "low_beam", Kind::Bool, 1.0),
    ch(c"truck.light.beam.high", SCS_VALUE_TYPE_BOOL, "high_beam", Kind::Bool, 1.0),
    ch(c"truck.light.aux.front", SCS_VALUE_TYPE_U32, "aux_front", Kind::Int, 1.0),
    ch(c"truck.light.aux.roof", SCS_VALUE_TYPE_U32, "aux_roof", Kind::Int, 1.0),
    ch(c"truck.light.beacon", SCS_VALUE_TYPE_BOOL, "beacon", Kind::Bool, 1.0),
    ch(c"truck.wipers", SCS_VALUE_TYPE_BOOL, "wipers", Kind::Bool, 1.0),
    ch(c"truck.differential_lock", SCS_VALUE_TYPE_BOOL, "diff_lock", Kind::Bool, 1.0),
    ch(c"truck.lift_axle", SCS_VALUE_TYPE_BOOL, "lift_axle", Kind::Bool, 1.0),
    ch(c"truck.trailer.lift_axle", SCS_VALUE_TYPE_BOOL, "trailer_lift_axle", Kind::Bool, 1.0),
];

struct Telemetry {
    values: Vec<f64>,
    /// The game is American Truck Simulator, which shows miles.
    ats: bool,
    paused: bool,
    retarder_steps: u32,
    fuel_capacity: f32,
    socket: UdpSocket,
    last_send: Option<Instant>,
}

struct Input {
    socket: UdpSocket,
    /// Waiting presses per device: input index and state.
    queues: [VecDeque<(u8, bool)>; 2],
}

static LOG: Mutex<scs_log_t> = Mutex::new(None);
static TELEMETRY: Mutex<Option<Telemetry>> = Mutex::new(None);
static INPUT: Mutex<Option<Input>> = Mutex::new(None);

fn log(level: i32, message: &str) {
    let Ok(guard) = LOG.lock() else { return };
    let Some(log_fn) = *guard else { return };
    if let Ok(text) = CString::new(format!("[ets2-panel] {message}")) {
        // SAFETY: the game provided this function pointer for logging and the
        // string is a valid NUL-terminated buffer for the duration of the call.
        unsafe { log_fn(level, text.as_ptr()) };
    }
}

// ---------------------------------------------------------------- telemetry

impl Telemetry {
    fn to_json(&self) -> String {
        let mut out = String::with_capacity(640);
        let _ = write!(out, "{{\"t\":\"tele\",\"ats\":{},\"paused\":{}", self.ats, self.paused);
        for (channel, &raw) in CHANNELS.iter().zip(&self.values) {
            let value = if raw.is_finite() { raw * channel.scale } else { 0.0 };
            let _ = match channel.kind {
                Kind::Bool => write!(out, ",\"{}\":{}", channel.key, value != 0.0),
                Kind::Int => write!(out, ",\"{}\":{}", channel.key, value as i64),
                Kind::Float => write!(out, ",\"{}\":{:.1}", channel.key, value),
            };
        }
        let capacity = if self.fuel_capacity.is_finite() { self.fuel_capacity } else { 0.0 };
        let _ = write!(
            out,
            ",\"retarder_steps\":{},\"fuel_capacity\":{:.1}}}",
            self.retarder_steps, capacity
        );
        out
    }

    fn send(&mut self) {
        let json = self.to_json();
        // Nobody listening is normal (server not started yet), so errors are ignored.
        let _ = self.socket.send_to(json.as_bytes(), TELEMETRY_ADDR);
        self.last_send = Some(Instant::now());
    }
}

unsafe extern "system" fn on_channel(
    _name: scs_string_t,
    _index: u32,
    value: *const scs_value_t,
    context: scs_context_t,
) {
    if value.is_null() {
        return;
    }
    // SAFETY: the game passes a valid scs_value_t; only the member matching
    // `type_` is read.
    let value = unsafe { &*value };
    let number = unsafe {
        match value.type_ {
            SCS_VALUE_TYPE_BOOL => f64::from(value.data.value_bool != 0),
            SCS_VALUE_TYPE_S32 => f64::from(value.data.value_s32),
            SCS_VALUE_TYPE_U32 => f64::from(value.data.value_u32),
            SCS_VALUE_TYPE_FLOAT => f64::from(value.data.value_float),
            _ => return,
        }
    };
    let index = context as usize;
    if let Ok(mut guard) = TELEMETRY.lock() {
        if let Some(slot) = guard.as_mut().and_then(|t| t.values.get_mut(index)) {
            *slot = number;
        }
    }
}

/// Reads the `truck` configuration (retarder step count, tank size).
unsafe fn read_configuration(info: *const c_void, telemetry: &mut Telemetry) {
    if info.is_null() {
        return;
    }
    // SAFETY: for the configuration event the game passes this structure; the
    // attribute array is terminated by an entry with a NULL name.
    let config = unsafe { &*(info as *const scs_telemetry_configuration_t) };
    if config.id.is_null() || config.attributes.is_null() {
        return;
    }
    if unsafe { CStr::from_ptr(config.id) }.to_bytes() != b"truck" {
        return;
    }
    let mut attribute = config.attributes;
    loop {
        let entry = unsafe { &*attribute };
        if entry.name.is_null() {
            break;
        }
        let name = unsafe { CStr::from_ptr(entry.name) }.to_bytes();
        match (name, entry.value.type_) {
            (b"retarder.steps", SCS_VALUE_TYPE_U32) => {
                telemetry.retarder_steps = unsafe { entry.value.data.value_u32 };
            }
            (b"fuel.capacity", SCS_VALUE_TYPE_FLOAT) => {
                telemetry.fuel_capacity = unsafe { entry.value.data.value_float };
            }
            _ => {}
        }
        attribute = unsafe { attribute.add(1) };
    }
}

unsafe extern "system" fn on_event(event: scs_event_t, info: *const c_void, _context: scs_context_t) {
    let Ok(mut guard) = TELEMETRY.lock() else { return };
    let Some(telemetry) = guard.as_mut() else { return };
    match event {
        SCS_TELEMETRY_EVENT_FRAME_END => {
            let due = telemetry.last_send.map_or(true, |at| at.elapsed() >= SEND_INTERVAL);
            if due {
                telemetry.send();
            }
        }
        SCS_TELEMETRY_EVENT_PAUSED => {
            telemetry.paused = true;
            telemetry.send();
        }
        SCS_TELEMETRY_EVENT_STARTED => {
            telemetry.paused = false;
            telemetry.send();
        }
        SCS_TELEMETRY_EVENT_CONFIGURATION => unsafe { read_configuration(info, telemetry) },
        _ => {}
    }
}

/// Telemetry API entry point, called by the game when the plugin is loaded.
///
/// # Safety
/// Must only be called by the game (or a test harness) with a valid
/// `scs_telemetry_init_params_v100_t` for the given version.
#[no_mangle]
pub unsafe extern "system" fn scs_telemetry_init(
    version: u32,
    params: *const scs_telemetry_init_params_v100_t,
) -> scs_result_t {
    // Any 1.x version has the v100 parameter layout.
    if version >> 16 != 1 || params.is_null() {
        return SCS_RESULT_UNSUPPORTED;
    }
    let params = unsafe { &*params };
    if let Ok(mut guard) = LOG.lock() {
        *guard = params.common.log;
    }
    let (Some(register_event), Some(register_channel)) =
        (params.register_for_event, params.register_for_channel)
    else {
        return SCS_RESULT_GENERIC_ERROR;
    };

    let game_id = params.common.game_id;
    // SAFETY: the game passes a NUL-terminated string.
    let ats = !game_id.is_null() && unsafe { CStr::from_ptr(game_id) }.to_bytes() == b"ats";

    let socket = match UdpSocket::bind("127.0.0.1:0").and_then(|s| s.set_nonblocking(true).map(|_| s)) {
        Ok(socket) => socket,
        Err(error) => {
            log(SCS_LOG_TYPE_ERROR, &format!("telemetry socket failed: {error}"));
            return SCS_RESULT_GENERIC_ERROR;
        }
    };
    if let Ok(mut guard) = TELEMETRY.lock() {
        *guard = Some(Telemetry {
            values: vec![0.0; CHANNELS.len()],
            ats,
            paused: true,
            retarder_steps: 0,
            fuel_capacity: 0.0,
            socket,
            last_send: None,
        });
    }

    for event in [
        SCS_TELEMETRY_EVENT_FRAME_END,
        SCS_TELEMETRY_EVENT_PAUSED,
        SCS_TELEMETRY_EVENT_STARTED,
        SCS_TELEMETRY_EVENT_CONFIGURATION,
    ] {
        if unsafe { register_event(event, Some(on_event), std::ptr::null_mut()) } != SCS_RESULT_OK {
            log(SCS_LOG_TYPE_WARNING, &format!("could not register event {event}"));
        }
    }
    let mut missing = 0;
    for (index, channel) in CHANNELS.iter().enumerate() {
        // A channel can be missing on older game versions; that is not fatal.
        let result = unsafe {
            register_channel(
                channel.name.as_ptr(),
                u32::MAX, // SCS_U32_NIL: not an indexed channel
                channel.ty,
                SCS_TELEMETRY_CHANNEL_FLAG_NONE,
                Some(on_channel),
                index as scs_context_t,
            )
        };
        if result != SCS_RESULT_OK {
            missing += 1;
        }
    }
    log(
        SCS_LOG_TYPE_MESSAGE,
        &format!(
            "telemetry ready, {} of {} channels, sending to {TELEMETRY_ADDR}",
            CHANNELS.len() - missing,
            CHANNELS.len()
        ),
    );
    SCS_RESULT_OK
}

/// Telemetry API exit point.
///
/// # Safety
/// Must only be called by the game after a successful `scs_telemetry_init`.
#[no_mangle]
pub unsafe extern "system" fn scs_telemetry_shutdown() {
    if let Ok(mut guard) = TELEMETRY.lock() {
        if let Some(telemetry) = guard.take() {
            let _ = telemetry.socket.send_to(b"{\"t\":\"bye\"}", TELEMETRY_ADDR);
        }
    }
}

// -------------------------------------------------------------------- input

impl Input {
    /// Moves every pending datagram into the queue. Never blocks.
    fn drain_socket(&mut self) {
        let mut buffer = [0u8; 32];
        // Bounded so a flood of packets cannot stall a frame.
        for _ in 0..256 {
            let length = match self.socket.recv_from(&mut buffer) {
                Ok((length, _)) => length,
                Err(_) => break, // WouldBlock: nothing left
            };
            let (device, index, pressed) = match buffer[..length] {
                [BUTTON_PACKET, index, pressed] if usize::from(index) < BUTTON_COUNT => (BUTTONS, index, pressed),
                [FUNCTION_PACKET, pressed, ref name @ ..] => {
                    match FUNCTIONS.iter().position(|f| f.as_bytes() == name) {
                        Some(index) => (DIRECT, index as u8, pressed),
                        None => continue,
                    }
                }
                _ => continue,
            };
            if self.queues[device].len() < MAX_QUEUED {
                self.queues[device].push_back((index, pressed != 0));
            }
        }
    }
}

unsafe extern "system" fn on_input_event(
    event: *mut scs_input_event_t,
    flags: u32,
    context: scs_context_t,
) -> scs_result_t {
    if event.is_null() {
        return SCS_RESULT_NOT_FOUND;
    }
    let Ok(mut guard) = INPUT.lock() else { return SCS_RESULT_NOT_FOUND };
    let Some(input) = guard.as_mut() else { return SCS_RESULT_NOT_FOUND };
    if flags & SCS_INPUT_EVENT_CALLBACK_FLAG_FIRST_IN_FRAME != 0 {
        input.drain_socket();
    }
    let Some((index, pressed)) = input.queues.get_mut(context as usize).and_then(VecDeque::pop_front) else {
        return SCS_RESULT_NOT_FOUND;
    };
    let mut value = scs_input_event_value_t { _sizing: [0.0; 6] };
    value.value_bool = u8::from(pressed);
    // SAFETY: the game passes a valid, writable event structure.
    unsafe {
        event.write(scs_input_event_t { input_index: u32::from(index), value });
    }
    SCS_RESULT_OK
}

/// Input API entry point, called by the game when the plugin is loaded.
///
/// # Safety
/// Must only be called by the game (or a test harness) with a valid
/// `scs_input_init_params_v100_t` for the given version.
#[no_mangle]
pub unsafe extern "system" fn scs_input_init(
    version: u32,
    params: *const scs_input_init_params_v100_t,
) -> scs_result_t {
    if version != SCS_INPUT_VERSION_1_00 || params.is_null() {
        return SCS_RESULT_UNSUPPORTED;
    }
    let params = unsafe { &*params };
    if let Ok(mut guard) = LOG.lock() {
        *guard = params.common.log;
    }
    let Some(register_device) = params.register_device else {
        return SCS_RESULT_GENERIC_ERROR;
    };

    let socket = match UdpSocket::bind(INPUT_ADDR).and_then(|s| s.set_nonblocking(true).map(|_| s)) {
        Ok(socket) => socket,
        Err(error) => {
            log(SCS_LOG_TYPE_ERROR, &format!("cannot listen on {INPUT_ADDR}: {error}"));
            return SCS_RESULT_GENERIC_ERROR;
        }
    };

    if let Ok(mut guard) = INPUT.lock() {
        *guard = Some(Input { socket, queues: Default::default() });
    }

    let buttons = (1..=BUTTON_COUNT).map(|n| (format!("b{n:02}"), format!("Button {n:02}"))).collect();
    let result = unsafe {
        register(register_device, BUTTONS, SCS_INPUT_DEVICE_TYPE_GENERIC, c"ets2panel", c"ETS2 Panel", buttons)
    };
    if result != SCS_RESULT_OK {
        if let Ok(mut guard) = INPUT.lock() {
            *guard = None;
        }
        log(SCS_LOG_TYPE_ERROR, &format!("device registration failed: {result}"));
        return result;
    }
    log(
        SCS_LOG_TYPE_MESSAGE,
        &format!("input device ready, {BUTTON_COUNT} buttons, listening on {INPUT_ADDR}"),
    );

    // The buttons keep working if the game does not accept this one.
    let functions = FUNCTIONS.iter().map(|f| (f.to_string(), f.to_string())).collect();
    let result = unsafe {
        register(
            register_device,
            DIRECT,
            SCS_INPUT_DEVICE_TYPE_SEMANTICAL,
            c"ets2panel_direct",
            c"ETS2 Panel direct",
            functions,
        )
    };
    if result == SCS_RESULT_OK {
        log(SCS_LOG_TYPE_MESSAGE, &format!("direct device ready, {} functions", FUNCTIONS.len()));
    } else {
        log(SCS_LOG_TYPE_ERROR, &format!("direct device registration failed: {result}; bind the buttons instead"));
    }
    SCS_RESULT_OK
}

/// Registers a device of on/off inputs, given as (name, display name).
///
/// # Safety
/// `register_device` must be the function the game passed to `scs_input_init`.
unsafe fn register(
    register_device: unsafe extern "system" fn(*const scs_input_device_t) -> scs_result_t,
    queue: usize,
    type_: u32,
    name: &CStr,
    display_name: &CStr,
    inputs: Vec<(String, String)>,
) -> scs_result_t {
    // Names: lower-case letters, digits, underscore. Display names: letters,
    // digits, underscore, space, dot. All are fixed strings, so CString::new
    // cannot fail; the fallback keeps this panic-free anyway.
    let names: Vec<(CString, CString)> = inputs
        .into_iter()
        .map(|(name, display)| (CString::new(name).unwrap_or_default(), CString::new(display).unwrap_or_default()))
        .collect();
    let inputs: Vec<scs_input_device_input_t> = names
        .iter()
        .map(|(name, display)| scs_input_device_input_t {
            name: name.as_ptr(),
            display_name: display.as_ptr(),
            value_type: SCS_VALUE_TYPE_BOOL,
            _padding: 0,
        })
        .collect();
    let device = scs_input_device_t {
        name: name.as_ptr(),
        display_name: display_name.as_ptr(),
        type_,
        input_count: inputs.len() as u32,
        inputs: inputs.as_ptr(),
        callback_context: queue as scs_context_t,
        input_active_callback: None,
        input_event_callback: Some(on_input_event),
    };
    // The device description is fully processed during this call, so the
    // local strings only need to live until it returns.
    unsafe { register_device(&device) }
}

/// Input API exit point.
///
/// # Safety
/// Must only be called by the game after a successful `scs_input_init`.
#[no_mangle]
pub unsafe extern "system" fn scs_input_shutdown() {
    if let Ok(mut guard) = INPUT.lock() {
        *guard = None;
    }
}
