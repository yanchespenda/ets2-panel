//! Hand-written bindings for the parts of the SCS SDK (1.14) this plugin uses.
//! Layouts follow the official headers; the sizes are asserted below against
//! the `scs_check_size` values from those headers (64-bit column).
#![allow(non_camel_case_types, dead_code)]

use std::os::raw::{c_char, c_void};

#[cfg(not(target_pointer_width = "64"))]
compile_error!("ets2-panel-plugin only supports 64-bit builds (ETS2/ATS are 64-bit only)");

pub type scs_string_t = *const c_char;
pub type scs_result_t = i32;
pub type scs_context_t = *mut c_void;
pub type scs_value_type_t = u32;
pub type scs_event_t = u32;

pub const SCS_RESULT_OK: scs_result_t = 0;
pub const SCS_RESULT_UNSUPPORTED: scs_result_t = -1;
pub const SCS_RESULT_NOT_FOUND: scs_result_t = -4;
pub const SCS_RESULT_GENERIC_ERROR: scs_result_t = -7;

pub const SCS_LOG_TYPE_MESSAGE: i32 = 0;
pub const SCS_LOG_TYPE_WARNING: i32 = 1;
pub const SCS_LOG_TYPE_ERROR: i32 = 2;

pub const SCS_VALUE_TYPE_BOOL: scs_value_type_t = 1;
pub const SCS_VALUE_TYPE_S32: scs_value_type_t = 2;
pub const SCS_VALUE_TYPE_U32: scs_value_type_t = 3;
pub const SCS_VALUE_TYPE_FLOAT: scs_value_type_t = 5;
pub const SCS_VALUE_TYPE_STRING: scs_value_type_t = 12;

pub const SCS_TELEMETRY_EVENT_FRAME_END: scs_event_t = 2;
pub const SCS_TELEMETRY_EVENT_PAUSED: scs_event_t = 3;
pub const SCS_TELEMETRY_EVENT_STARTED: scs_event_t = 4;
pub const SCS_TELEMETRY_EVENT_CONFIGURATION: scs_event_t = 5;

pub const SCS_TELEMETRY_CHANNEL_FLAG_NONE: u32 = 0;

pub const SCS_INPUT_VERSION_1_00: u32 = 1 << 16;
pub const SCS_INPUT_DEVICE_TYPE_GENERIC: u32 = 1;
pub const SCS_INPUT_DEVICE_TYPE_SEMANTICAL: u32 = 2;
pub const SCS_INPUT_EVENT_CALLBACK_FLAG_FIRST_IN_FRAME: u32 = 1;

pub type scs_log_t = Option<unsafe extern "system" fn(i32, scs_string_t)>;

#[repr(C)]
pub struct scs_sdk_init_params_v100_t {
    pub game_name: scs_string_t,
    pub game_id: scs_string_t,
    pub game_version: u32,
    pub _padding: u32,
    pub log: scs_log_t,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub union scs_value_data_t {
    pub value_bool: u8,
    pub value_s32: i32,
    pub value_u32: u32,
    pub value_float: f32,
    pub value_string: scs_string_t,
    pub _raw: [u64; 5],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct scs_value_t {
    pub type_: scs_value_type_t,
    pub _padding: u32,
    pub data: scs_value_data_t,
}

#[repr(C)]
pub struct scs_named_value_t {
    pub name: scs_string_t,
    pub index: u32,
    pub _padding: u32,
    pub value: scs_value_t,
}

#[repr(C)]
pub struct scs_telemetry_configuration_t {
    pub id: scs_string_t,
    pub attributes: *const scs_named_value_t,
}

pub type scs_telemetry_event_callback_t =
    Option<unsafe extern "system" fn(scs_event_t, *const c_void, scs_context_t)>;
pub type scs_telemetry_channel_callback_t =
    Option<unsafe extern "system" fn(scs_string_t, u32, *const scs_value_t, scs_context_t)>;

#[repr(C)]
pub struct scs_telemetry_init_params_v100_t {
    pub common: scs_sdk_init_params_v100_t,
    pub register_for_event: Option<
        unsafe extern "system" fn(scs_event_t, scs_telemetry_event_callback_t, scs_context_t) -> scs_result_t,
    >,
    pub unregister_from_event: Option<unsafe extern "system" fn(scs_event_t) -> scs_result_t>,
    pub register_for_channel: Option<
        unsafe extern "system" fn(
            scs_string_t,
            u32,
            scs_value_type_t,
            u32,
            scs_telemetry_channel_callback_t,
            scs_context_t,
        ) -> scs_result_t,
    >,
    pub unregister_from_channel:
        Option<unsafe extern "system" fn(scs_string_t, u32, scs_value_type_t) -> scs_result_t>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub union scs_input_event_value_t {
    pub value_bool: u8,
    pub value_float: f32,
    pub _sizing: [f32; 6],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct scs_input_event_t {
    pub input_index: u32,
    pub value: scs_input_event_value_t,
}

#[repr(C)]
pub struct scs_input_device_input_t {
    pub name: scs_string_t,
    pub display_name: scs_string_t,
    pub value_type: scs_value_type_t,
    pub _padding: u32,
}

pub type scs_input_active_callback_t = Option<unsafe extern "system" fn(u8, scs_context_t)>;
pub type scs_input_event_callback_t =
    Option<unsafe extern "system" fn(*mut scs_input_event_t, u32, scs_context_t) -> scs_result_t>;

#[repr(C)]
pub struct scs_input_device_t {
    pub name: scs_string_t,
    pub display_name: scs_string_t,
    pub type_: u32,
    pub input_count: u32,
    pub inputs: *const scs_input_device_input_t,
    pub callback_context: scs_context_t,
    pub input_active_callback: scs_input_active_callback_t,
    pub input_event_callback: scs_input_event_callback_t,
}

#[repr(C)]
pub struct scs_input_init_params_v100_t {
    pub common: scs_sdk_init_params_v100_t,
    pub register_device: Option<unsafe extern "system" fn(*const scs_input_device_t) -> scs_result_t>,
}

macro_rules! check_size {
    ($t:ty, $n:expr) => {
        const _: () = assert!(std::mem::size_of::<$t>() == $n);
    };
}
check_size!(scs_sdk_init_params_v100_t, 32);
check_size!(scs_value_t, 48);
check_size!(scs_named_value_t, 64);
check_size!(scs_telemetry_configuration_t, 16);
check_size!(scs_telemetry_init_params_v100_t, 64);
check_size!(scs_input_event_t, 28);
check_size!(scs_input_device_input_t, 24);
check_size!(scs_input_device_t, 56);
check_size!(scs_input_init_params_v100_t, 40);
