pub mod mock;

#[cfg(windows)]
pub mod windows;

use crate::naming::DiscoveredInterface;
use crate::telemetry::{AxisReading, HatReading};

#[derive(Debug, Clone)]
pub enum BackendEvent {
    InventoryChanged(Vec<DiscoveredInterface>),
    HidReport {
        interface_id: String,
        interface_label: String,
        timestamp_us: u64,
        axes: Vec<AxisReading>,
        buttons: Vec<u16>,
        hats: Vec<HatReading>,
        raw_bytes: Vec<u8>,
    },
    MouseReport {
        interface_id: String,
        timestamp_us: u64,
        dx: i32,
        dy: i32,
        wheel_v: i32,
        wheel_h: i32,
        button_flags: u16,
    },
    KeyboardReport {
        interface_id: String,
        timestamp_us: u64,
        vkey: u16,
        scancode: u16,
        is_down: bool,
        label: String,
    },
    XInputTriggers {
        slot: u32,
        left: u8,
        right: u8,
    },
}

/// Cross-platform native input capture backend contract.
/// Future Linux (`evdev`/`hidraw`) and macOS (`IOHIDManager`) backends implement this trait.
pub trait InputBackend: Send {
    fn set_main_window_handle(&self, hwnd: isize);
    fn set_background_mouse_keyboard(&self, enabled: bool);
    fn request_re_enumerate(&self);
    fn shutdown(&mut self);
}
