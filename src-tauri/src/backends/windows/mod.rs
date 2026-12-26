pub mod descriptors;
pub mod hid_parser;
pub mod xinput;

use std::collections::HashMap;
use std::ffi::c_void;
use std::mem::size_of;
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
use std::sync::mpsc::Sender;
use std::sync::Arc;
use std::thread::{self, JoinHandle};

use windows::core::PCWSTR;
use windows::Win32::Foundation::{HANDLE, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Performance::{QueryPerformanceCounter, QueryPerformanceFrequency};
use windows::Win32::System::Threading::{
    GetCurrentThread, SetThreadPriority, THREAD_PRIORITY_HIGHEST,
};
use windows::Win32::UI::Input::{
    GetRawInputData, GetRawInputDeviceInfoW, GetRawInputDeviceList, RegisterRawInputDevices,
    HRAWINPUT, RAWINPUT, RAWINPUTDEVICE, RAWINPUTDEVICELIST, RAWINPUTHEADER, RIDEV_DEVNOTIFY,
    RIDEV_INPUTSINK, RIDI_DEVICEINFO, RIDI_DEVICENAME, RIDI_PREPARSEDDATA, RID_DEVICE_INFO,
    RID_INPUT, RIM_TYPEHID, RIM_TYPEKEYBOARD, RIM_TYPEMOUSE,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetAncestor,
    GetForegroundWindow, GetMessageW, PostMessageW, PostQuitMessage, RegisterClassW,
    TranslateMessage, GA_ROOT, HWND_MESSAGE, MSG, WM_CLOSE, WM_DESTROY, WM_INPUT,
    WM_INPUT_DEVICE_CHANGE, WM_USER, WNDCLASSW,
};

use crate::backends::windows::descriptors::query_hardware_descriptors;
use crate::backends::windows::hid_parser::{hid_usage_label, ParsedHidCaps};
use crate::backends::windows::xinput::XInputPoller;
use crate::backends::{BackendEvent, InputBackend};
use crate::naming::DiscoveredInterface;

const WM_TRACEHID_REENUM: u32 = WM_USER + 42;
const GIDC_ARRIVAL: usize = 1;
const GIDC_REMOVAL: usize = 2;

struct CachedDevice {
    interface_id: String,
    usage_label: String,
    hid_caps: Option<ParsedHidCaps>,
}

struct WindowState {
    sender: Sender<BackendEvent>,
    main_hwnd: Arc<AtomicIsize>,
    bg_mouse_kbd: Arc<AtomicBool>,
    qpc_freq: i64,
    devices: HashMap<isize, CachedDevice>,
}

static mut GLOBAL_STATE: *mut WindowState = std::ptr::null_mut();

fn qpc_now_us(freq: i64) -> u64 {
    let mut counter = 0i64;
    unsafe {
        let _ = QueryPerformanceCounter(&mut counter);
    }
    if freq <= 0 {
        0
    } else {
        ((counter as i128 * 1_000_000i128) / freq as i128) as u64
    }
}

pub fn monotonic_now_us() -> u64 {
    let mut freq = 0i64;
    unsafe {
        let _ = QueryPerformanceFrequency(&mut freq);
    }
    qpc_now_us(freq)
}

fn to_wide_null(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Disambiguates Left/Right Shift, Ctrl, Alt, and Numpad Enter from Win32 Raw Input.
pub fn normalize_raw_vkey(vkey: u16, scancode: u16, flags: u16) -> u16 {
    let is_e0 = (flags & 0x02) != 0; // RI_KEY_E0
    match vkey {
        0x10 => {
            if scancode == 0x36 {
                0xA1 // VK_RSHIFT
            } else {
                0xA0 // VK_LSHIFT
            }
        }
        0x11 => {
            if is_e0 {
                0xA3 // VK_RCONTROL
            } else {
                0xA2 // VK_LCONTROL
            }
        }
        0x12 => {
            if is_e0 {
                0xA5 // VK_RMENU (RAlt)
            } else {
                0xA4 // VK_LMENU (LAlt)
            }
        }
        0x0D => {
            if is_e0 {
                0xE00D // Synthetic code for Numpad Enter
            } else {
                0x0D
            }
        }
        _ => vkey,
    }
}

fn format_vkey_label(vkey: u16, scancode: u16) -> String {
    match vkey {
        0x08 => "Backspace".into(),
        0x09 => "Tab".into(),
        0x0D => "Enter".into(),
        0xE00D => "Num Enter".into(),
        0x10 | 0xA0 => "LShift".into(),
        0xA1 => "RShift".into(),
        0x11 | 0xA2 => "LCtrl".into(),
        0xA3 => "RCtrl".into(),
        0x12 | 0xA4 => "LAlt".into(),
        0xA5 => "RAlt".into(),
        0x13 => "Pause".into(),
        0x14 => "CapsLock".into(),
        0x1B => "Esc".into(),
        0x20 => "Space".into(),
        0x21 => "PgUp".into(),
        0x22 => "PgDn".into(),
        0x23 => "End".into(),
        0x24 => "Home".into(),
        0x25 => "Left".into(),
        0x26 => "Up".into(),
        0x27 => "Right".into(),
        0x28 => "Down".into(),
        0x2C => "PrtSc".into(),
        0x2D => "Insert".into(),
        0x2E => "Delete".into(),
        0x5B => "LWin".into(),
        0x5C => "RWin".into(),
        0x5D => "Menu".into(),
        0x60..=0x69 => format!("Num {}", vkey - 0x60),
        0x6A => "Num *".into(),
        0x6B => "Num +".into(),
        0x6D => "Num -".into(),
        0x6E => "Num .".into(),
        0x6F => "Num /".into(),
        0x90 => "NumLock".into(),
        0x91 => "ScrLk".into(),
        0xBA => ";".into(),
        0xBB => "=".into(),
        0xBC => ",".into(),
        0xBD => "-".into(),
        0xBE => ".".into(),
        0xBF => "/".into(),
        0xC0 => "`".into(),
        0xDB => "[".into(),
        0xDC => "\\".into(),
        0xDD => "]".into(),
        0xDE => "'".into(),
        0x30..=0x39 | 0x41..=0x5A => char::from_u32(vkey as u32)
            .map(|c| c.to_string())
            .unwrap_or_else(|| format!("VK:{vkey:02X}")),
        0x70..=0x87 => format!("F{}", vkey - 0x6F),
        _ => format!("VK:{vkey:02X}/SC:{scancode:02X}"),
    }
}

unsafe fn query_raw_device_name(hdevice: HANDLE) -> String {
    let mut size: u32 = 0;
    GetRawInputDeviceInfoW(hdevice, RIDI_DEVICENAME, None, &mut size);
    if size == 0 || size > 4096 {
        return String::new();
    }
    let mut buf = vec![0u16; size as usize];
    let res = GetRawInputDeviceInfoW(
        hdevice,
        RIDI_DEVICENAME,
        Some(buf.as_mut_ptr() as *mut c_void),
        &mut size,
    );
    if res == u32::MAX {
        return String::new();
    }
    let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..end])
}

unsafe fn query_raw_device_info(hdevice: HANDLE) -> Option<RID_DEVICE_INFO> {
    let mut info = RID_DEVICE_INFO {
        cbSize: size_of::<RID_DEVICE_INFO>() as u32,
        ..Default::default()
    };
    let mut size = size_of::<RID_DEVICE_INFO>() as u32;
    let res = GetRawInputDeviceInfoW(
        hdevice,
        RIDI_DEVICEINFO,
        Some(&mut info as *mut _ as *mut c_void),
        &mut size,
    );
    if res == u32::MAX {
        None
    } else {
        Some(info)
    }
}

unsafe fn query_preparsed_data(hdevice: HANDLE) -> Option<Vec<u8>> {
    let mut size: u32 = 0;
    GetRawInputDeviceInfoW(hdevice, RIDI_PREPARSEDDATA, None, &mut size);
    if size == 0 || size > 1_048_576 {
        return None;
    }
    let mut buf = vec![0u8; size as usize];
    let res = GetRawInputDeviceInfoW(
        hdevice,
        RIDI_PREPARSEDDATA,
        Some(buf.as_mut_ptr() as *mut c_void),
        &mut size,
    );
    if res == u32::MAX {
        None
    } else {
        Some(buf)
    }
}

unsafe fn enumerate_all_devices(state: &mut WindowState) {
    state.devices.clear();
    let mut count: u32 = 0;
    let elem_size = size_of::<RAWINPUTDEVICELIST>() as u32;
    if GetRawInputDeviceList(None, &mut count, elem_size) == u32::MAX || count == 0 {
        let _ = state.sender.send(BackendEvent::InventoryChanged(Vec::new()));
        return;
    }

    let mut list = vec![RAWINPUTDEVICELIST::default(); count as usize];
    let actual = GetRawInputDeviceList(Some(list.as_mut_ptr()), &mut count, elem_size);
    if actual == u32::MAX {
        return;
    }

    let mut discovered = Vec::new();

    for entry in list.iter().take(actual as usize) {
        let hdev = entry.hDevice;
        let path = query_raw_device_name(hdev);
        let Some(info) = query_raw_device_info(hdev) else {
            continue;
        };

        let mut hw = query_hardware_descriptors(&path);

        let (usage_page, usage, is_primary_input, hid_caps) = match entry.dwType {
            RIM_TYPEMOUSE => (0x01u16, 0x02u16, true, None),
            RIM_TYPEKEYBOARD => (0x01u16, 0x06u16, true, None),
            RIM_TYPEHID => {
                let hid_info = info.Anonymous.hid;
                if hid_info.dwVendorId != 0 {
                    hw.vid = hid_info.dwVendorId as u16;
                }
                if hid_info.dwProductId != 0 {
                    hw.pid = hid_info.dwProductId as u16;
                }
                let caps = query_preparsed_data(hdev).and_then(ParsedHidCaps::from_preparsed);
                let primary = matches!(
                    (hid_info.usUsagePage, hid_info.usUsage),
                    (0x01, 0x04) | (0x01, 0x05) | (0x01, 0x08) | (0x02, _)
                );
                (hid_info.usUsagePage, hid_info.usUsage, primary, caps)
            }
            _ => continue,
        };

        // Skip virtual RDP/terminal synthetic zero-ID devices if they carry no path
        if path.is_empty() && hw.vid == 0 && hw.pid == 0 {
            continue;
        }

        let usage_label = hid_usage_label(usage_page, usage);
        let interface_id = if !path.is_empty() {
            path.to_ascii_lowercase()
        } else {
            format!("handle-{:x}", hdev.0 as isize)
        };

        let (input_report_bytes, button_count, axis_count, hat_count) = match &hid_caps {
            Some(c) => (
                c.caps.InputReportByteLength,
                c.button_count,
                c.axis_count,
                c.hat_count,
            ),
            None if entry.dwType == RIM_TYPEMOUSE => (8, 5, 0, 0),
            None => (8, 0, 0, 0),
        };

        discovered.push(DiscoveredInterface {
            interface_id: interface_id.clone(),
            device_path: path,
            container_id: hw.container_id,
            parent_instance_id: hw.parent_instance_id,
            vid: hw.vid,
            pid: hw.pid,
            hid_product: hw.hid_product,
            hid_manufacturer: hw.hid_manufacturer,
            hid_serial: hw.hid_serial,
            bus_reported_desc: hw.bus_reported_desc,
            bus_manufacturer: hw.bus_manufacturer,
            location_info: hw.location_info,
            usage_page,
            usage,
            usage_label: usage_label.clone(),
            is_primary_input,
            input_report_bytes,
            button_count,
            axis_count,
            hat_count,
            connection_type: hw.connection_type,
            is_mock: false,
        });

        state.devices.insert(
            hdev.0 as isize,
            CachedDevice {
                interface_id,
                usage_label,
                hid_caps,
            },
        );
    }

    let _ = state.sender.send(BackendEvent::InventoryChanged(discovered));
}

unsafe fn handle_wm_input(state: &mut WindowState, lparam: LPARAM) {
    let ts_us = qpc_now_us(state.qpc_freq);
    let hraw = HRAWINPUT(lparam.0 as *mut c_void);

    let mut size: u32 = 0;
    let hdr_size = size_of::<RAWINPUTHEADER>() as u32;
    if GetRawInputData(hraw, RID_INPUT, None, &mut size, hdr_size) == u32::MAX || size == 0 {
        return;
    }

    let mut buf = vec![0u8; size as usize];
    let copied = GetRawInputData(
        hraw,
        RID_INPUT,
        Some(buf.as_mut_ptr() as *mut c_void),
        &mut size,
        hdr_size,
    );
    if copied == u32::MAX || copied < hdr_size {
        return;
    }

    let raw = &*(buf.as_ptr() as *const RAWINPUT);
    let hdev_key = raw.header.hDevice.0 as isize;
    let Some(cached) = state.devices.get(&hdev_key) else {
        return;
    };

    let rim_type = windows::Win32::UI::Input::RID_DEVICE_INFO_TYPE(raw.header.dwType);

    match rim_type {
        RIM_TYPEMOUSE => {
            // Focus gating for Mouse privacy (only active if user enables Focused Only)
            if !state.bg_mouse_kbd.load(Ordering::Relaxed) {
                let target = state.main_hwnd.load(Ordering::Relaxed);
                let fg_raw = GetForegroundWindow();
                let fg_root = GetAncestor(fg_raw, GA_ROOT).0 as isize;
                if target != 0 && fg_raw.0 as isize != target && fg_root != target {
                    return;
                }
            }
            let m = raw.data.mouse;
            let flags = m.Anonymous.Anonymous.usButtonFlags;
            let mut wheel_v = 0i32;
            let mut wheel_h = 0i32;
            if (flags & 0x0400) != 0 {
                wheel_v = (m.Anonymous.Anonymous.usButtonData as i16) as i32;
            }
            if (flags & 0x0800) != 0 {
                wheel_h = (m.Anonymous.Anonymous.usButtonData as i16) as i32;
            }
            let _ = state.sender.send(BackendEvent::MouseReport {
                interface_id: cached.interface_id.clone(),
                timestamp_us: ts_us,
                dx: m.lLastX,
                dy: m.lLastY,
                wheel_v,
                wheel_h,
                button_flags: flags,
            });
        }
        RIM_TYPEKEYBOARD => {
            // Focus gating for Keyboard privacy (only active if user enables Focused Only)
            if !state.bg_mouse_kbd.load(Ordering::Relaxed) {
                let target = state.main_hwnd.load(Ordering::Relaxed);
                let fg_raw = GetForegroundWindow();
                let fg_root = GetAncestor(fg_raw, GA_ROOT).0 as isize;
                if target != 0 && fg_raw.0 as isize != target && fg_root != target {
                    return;
                }
            }
            let kb = raw.data.keyboard;
            let is_down = (kb.Flags & 0x01) == 0; // RI_KEY_BREAK == 0x01
            let norm_vkey = normalize_raw_vkey(kb.VKey, kb.MakeCode, kb.Flags);
            let _ = state.sender.send(BackendEvent::KeyboardReport {
                interface_id: cached.interface_id.clone(),
                timestamp_us: ts_us,
                vkey: norm_vkey,
                scancode: kb.MakeCode,
                is_down,
                label: format_vkey_label(norm_vkey, kb.MakeCode),
            });
        }
        RIM_TYPEHID => {
            // Controllers, HOTAS, throttles, pedals, wheels & HID capture seamlessly in background.
            let hid = raw.data.hid;
            let report_size = hid.dwSizeHid as usize;
            let report_count = hid.dwCount as usize;
            let total_bytes = report_size * report_count;
            let header_offset =
                size_of::<RAWINPUTHEADER>() + size_of::<u32>() + size_of::<u32>();
            if report_size == 0 || buf.len() < header_offset + total_bytes {
                return;
            }
            let data = &buf[header_offset..header_offset + total_bytes];
            for idx in 0..report_count {
                let report = &data[idx * report_size..(idx + 1) * report_size];
                if let Some(caps) = &cached.hid_caps {
                    let parsed = caps.parse_report(report);
                    let _ = state.sender.send(BackendEvent::HidReport {
                        interface_id: cached.interface_id.clone(),
                        interface_label: cached.usage_label.clone(),
                        timestamp_us: ts_us,
                        axes: parsed.axes,
                        buttons: parsed.buttons,
                        hats: parsed.hats,
                        raw_bytes: report.to_vec(),
                    });
                } else {
                    let _ = state.sender.send(BackendEvent::HidReport {
                        interface_id: cached.interface_id.clone(),
                        interface_label: cached.usage_label.clone(),
                        timestamp_us: ts_us,
                        axes: Vec::new(),
                        buttons: Vec::new(),
                        hats: Vec::new(),
                        raw_bytes: report.to_vec(),
                    });
                }
            }
        }
        _ => {}
    }
}

unsafe extern "system" fn wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if !GLOBAL_STATE.is_null() {
        let state = &mut *GLOBAL_STATE;
        match msg {
            WM_INPUT => {
                handle_wm_input(state, lparam);
                return LRESULT(0);
            }
            WM_INPUT_DEVICE_CHANGE => {
                let action = wparam.0;
                if action == GIDC_ARRIVAL || action == GIDC_REMOVAL {
                    enumerate_all_devices(state);
                }
                return LRESULT(0);
            }
            WM_TRACEHID_REENUM => {
                enumerate_all_devices(state);
                return LRESULT(0);
            }
            WM_CLOSE => {
                let _ = DestroyWindow(hwnd);
                return LRESULT(0);
            }
            WM_DESTROY => {
                PostQuitMessage(0);
                return LRESULT(0);
            }
            _ => {}
        }
    }
    DefWindowProcW(hwnd, msg, wparam, lparam)
}

pub struct WindowsRawInputBackend {
    hwnd: Arc<AtomicIsize>,
    main_hwnd: Arc<AtomicIsize>,
    bg_mouse_kbd: Arc<AtomicBool>,
    thread_handle: Option<JoinHandle<()>>,
    xinput: Option<XInputPoller>,
}

impl WindowsRawInputBackend {
    pub fn start(sender: Sender<BackendEvent>) -> Self {
        let hwnd_shared = Arc::new(AtomicIsize::new(0));
        let main_hwnd = Arc::new(AtomicIsize::new(0));
        let bg_mouse_kbd = Arc::new(AtomicBool::new(true));
        let xinput = Some(XInputPoller::start(sender.clone()));

        let hwnd_clone = Arc::clone(&hwnd_shared);
        let main_clone = Arc::clone(&main_hwnd);
        let bg_clone = Arc::clone(&bg_mouse_kbd);

        let thread_handle = thread::Builder::new()
            .name("tracehid-win-rawinput".into())
            .spawn(move || unsafe {
                let _ = SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_HIGHEST);

                let mut freq = 0i64;
                let _ = QueryPerformanceFrequency(&mut freq);

                let boxed = Box::new(WindowState {
                    sender,
                    main_hwnd: main_clone,
                    bg_mouse_kbd: bg_clone,
                    qpc_freq: freq,
                    devices: HashMap::new(),
                });
                GLOBAL_STATE = Box::into_raw(boxed);

                let class_name = to_wide_null("TraceHID_RawInput_Sink");
                let hinst = GetModuleHandleW(None).unwrap_or_default();
                let wc = WNDCLASSW {
                    lpfnWndProc: Some(wnd_proc),
                    hInstance: hinst.into(),
                    lpszClassName: PCWSTR(class_name.as_ptr()),
                    ..Default::default()
                };
                let _ = RegisterClassW(&wc);

                let Ok(hwnd) = CreateWindowExW(
                    Default::default(),
                    PCWSTR(class_name.as_ptr()),
                    PCWSTR(class_name.as_ptr()),
                    Default::default(),
                    0,
                    0,
                    0,
                    0,
                    HWND_MESSAGE,
                    None,
                    hinst,
                    None,
                ) else {
                    if !GLOBAL_STATE.is_null() {
                        drop(Box::from_raw(GLOBAL_STATE));
                        GLOBAL_STATE = std::ptr::null_mut();
                    }
                    return;
                };

                hwnd_clone.store(hwnd.0 as isize, Ordering::SeqCst);

                let flags = RIDEV_INPUTSINK | RIDEV_DEVNOTIFY;
                let targets = [
                    // Generic Desktop: Mouse, Joystick, Gamepad, Keyboard, Multi-Axis
                    RAWINPUTDEVICE { usUsagePage: 0x01, usUsage: 0x02, dwFlags: flags, hwndTarget: hwnd },
                    RAWINPUTDEVICE { usUsagePage: 0x01, usUsage: 0x04, dwFlags: flags, hwndTarget: hwnd },
                    RAWINPUTDEVICE { usUsagePage: 0x01, usUsage: 0x05, dwFlags: flags, hwndTarget: hwnd },
                    RAWINPUTDEVICE { usUsagePage: 0x01, usUsage: 0x06, dwFlags: flags, hwndTarget: hwnd },
                    RAWINPUTDEVICE { usUsagePage: 0x01, usUsage: 0x08, dwFlags: flags, hwndTarget: hwnd },
                    // Simulation Controls: Flight, Throttle, Wheel, Rudder, Yoke
                    RAWINPUTDEVICE { usUsagePage: 0x02, usUsage: 0x01, dwFlags: flags, hwndTarget: hwnd },
                    RAWINPUTDEVICE { usUsagePage: 0x02, usUsage: 0x04, dwFlags: flags, hwndTarget: hwnd },
                    RAWINPUTDEVICE { usUsagePage: 0x02, usUsage: 0x05, dwFlags: flags, hwndTarget: hwnd },
                    RAWINPUTDEVICE { usUsagePage: 0x02, usUsage: 0x06, dwFlags: flags, hwndTarget: hwnd },
                    RAWINPUTDEVICE { usUsagePage: 0x02, usUsage: 0x08, dwFlags: flags, hwndTarget: hwnd },
                ];
                let _ = RegisterRawInputDevices(&targets, size_of::<RAWINPUTDEVICE>() as u32);

                enumerate_all_devices(&mut *GLOBAL_STATE);

                let mut msg = MSG::default();
                while GetMessageW(&mut msg, None, 0, 0).as_bool() {
                    let _ = TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }

                if !GLOBAL_STATE.is_null() {
                    drop(Box::from_raw(GLOBAL_STATE));
                    GLOBAL_STATE = std::ptr::null_mut();
                }
            })
            .expect("failed to spawn windows raw input thread");

        Self {
            hwnd: hwnd_shared,
            main_hwnd,
            bg_mouse_kbd,
            thread_handle: Some(thread_handle),
            xinput,
        }
    }
}

impl InputBackend for WindowsRawInputBackend {
    fn set_main_window_handle(&self, hwnd: isize) {
        self.main_hwnd.store(hwnd, Ordering::SeqCst);
    }

    fn set_background_mouse_keyboard(&self, enabled: bool) {
        self.bg_mouse_kbd.store(enabled, Ordering::SeqCst);
    }

    fn request_re_enumerate(&self) {
        let raw = self.hwnd.load(Ordering::SeqCst);
        if raw != 0 {
            unsafe {
                let _ = PostMessageW(HWND(raw as *mut c_void), WM_TRACEHID_REENUM, WPARAM(0), LPARAM(0));
            }
        }
    }

    fn shutdown(&mut self) {
        if let Some(mut xi) = self.xinput.take() {
            xi.stop();
        }
        let raw = self.hwnd.swap(0, Ordering::SeqCst);
        if raw != 0 {
            unsafe {
                let _ = PostMessageW(HWND(raw as *mut c_void), WM_CLOSE, WPARAM(0), LPARAM(0));
            }
        }
        if let Some(h) = self.thread_handle.take() {
            let _ = h.join();
        }
    }
}

impl Drop for WindowsRawInputBackend {
    fn drop(&mut self) {
        self.shutdown();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_left_right_modifiers_and_numpad_enter() {
        assert_eq!(normalize_raw_vkey(0x10, 0x2A, 0), 0xA0); // LShift
        assert_eq!(normalize_raw_vkey(0x10, 0x36, 0), 0xA1); // RShift
        assert_eq!(normalize_raw_vkey(0x11, 0x1D, 0), 0xA2); // LCtrl
        assert_eq!(normalize_raw_vkey(0x11, 0x1D, 0x02), 0xA3); // RCtrl (E0)
        assert_eq!(normalize_raw_vkey(0x12, 0x38, 0), 0xA4); // LAlt
        assert_eq!(normalize_raw_vkey(0x12, 0x38, 0x02), 0xA5); // RAlt (E0)
        assert_eq!(normalize_raw_vkey(0x0D, 0x1C, 0), 0x0D); // Enter
        assert_eq!(normalize_raw_vkey(0x0D, 0x1C, 0x02), 0xE00D); // Num Enter (E0)
        assert_eq!(format_vkey_label(0xE00D, 0x1C), "Num Enter");
        assert_eq!(format_vkey_label(0x74, 0x3F), "F5");
        assert_eq!(format_vkey_label(0x6B, 0x4E), "Num +");
    }
}
