pub mod backends;
pub mod engine;
pub mod export;
pub mod model;
pub mod naming;
pub mod telemetry;

use tauri::{Emitter, Manager, State};

use crate::engine::AppEngine;
use crate::export::{ExportFormat, ExportResult};
use crate::model::{CaptureOptions, LogicalDeviceInfo, ResetScope};

#[tauri::command]
fn get_device_inventory(engine: State<'_, AppEngine>) -> Vec<LogicalDeviceInfo> {
    engine.state.lock().inventory()
}

#[tauri::command]
fn select_device(engine: State<'_, AppEngine>, device_id: Option<String>) {
    engine.state.lock().select_device(device_id);
}

#[tauri::command]
fn set_device_alias(
    app: tauri::AppHandle,
    engine: State<'_, AppEngine>,
    hardware_key: String,
    alias: Option<String>,
) -> Vec<LogicalDeviceInfo> {
    let inv = engine.state.lock().set_alias(&hardware_key, alias);
    let _ = app.emit("device-inventory-changed", inv.clone());
    inv
}

#[tauri::command]
fn set_device_hidden(
    app: tauri::AppHandle,
    engine: State<'_, AppEngine>,
    hardware_key: String,
    hidden: bool,
) -> Vec<LogicalDeviceInfo> {
    let inv = engine.state.lock().set_hidden(&hardware_key, hidden);
    let _ = app.emit("device-inventory-changed", inv.clone());
    inv
}

#[tauri::command]
fn set_bounce_threshold_ms(
    engine: State<'_, AppEngine>,
    device_id: String,
    threshold_ms: u32,
) {
    engine
        .state
        .lock()
        .set_bounce_threshold_ms(&device_id, threshold_ms);
}

#[tauri::command]
fn set_xinput_rumble(
    engine: State<'_, AppEngine>,
    device_id: String,
    left_pct: u8,
    right_pct: u8,
) -> Result<(), String> {
    let slot = engine
        .state
        .lock()
        .xinput_slot_for_device(&device_id)
        .ok_or_else(|| "Device is not mapped to an XInput controller slot".to_string())?;
    #[cfg(windows)]
    {
        crate::backends::windows::xinput::set_vibration(slot, left_pct, right_pct)?;
        if left_pct > 0 || right_pct > 0 {
            tauri::async_runtime::spawn(async move {
                tokio::time::sleep(std::time::Duration::from_secs(5)).await;
                let _ = crate::backends::windows::xinput::set_vibration(slot, 0, 0);
            });
        }
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let _ = (slot, left_pct, right_pct);
        Err("XInput rumble is only supported on Windows".to_string())
    }
}

#[tauri::command]
fn export_diagnostic_report(
    engine: State<'_, AppEngine>,
    device_id: String,
    format: ExportFormat,
) -> Result<ExportResult, String> {
    #[cfg(windows)]
    let now_us = crate::backends::windows::monotonic_now_us();
    #[cfg(not(windows))]
    let now_us = 0u64;
    engine.state.lock().export_report(&device_id, format, now_us)
}

#[tauri::command]
fn get_capture_options(engine: State<'_, AppEngine>) -> CaptureOptions {
    engine.state.lock().options()
}

#[tauri::command]
fn set_capture_options(
    app: tauri::AppHandle,
    engine: State<'_, AppEngine>,
    opts: CaptureOptions,
) {
    let bg = opts.background_mouse_keyboard;
    let mock_changed = engine.state.lock().set_options(opts);
    if let Some(backend) = engine.backend.lock().as_ref() {
        backend.set_background_mouse_keyboard(bg);
    }
    if mock_changed {
        let inv = engine.state.lock().inventory();
        let _ = app.emit("device-inventory-changed", inv);
    }
}

#[tauri::command]
fn reset_device_diagnostics(
    engine: State<'_, AppEngine>,
    device_id: String,
    scope: ResetScope,
) {
    engine.state.lock().reset_device(&device_id, scope);
}

#[tauri::command]
fn set_circularity_axes(
    engine: State<'_, AppEngine>,
    device_id: String,
    x_axis_id: u32,
    y_axis_id: u32,
) {
    engine
        .state
        .lock()
        .set_circularity_axes(&device_id, x_axis_id, y_axis_id);
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let engine = AppEngine::start(app.handle().clone());

            #[cfg(windows)]
            if let Some(win) = app.get_webview_window("main") {
                if let Ok(hwnd) = win.hwnd() {
                    if let Some(backend) = engine.backend.lock().as_ref() {
                        backend.set_main_window_handle(hwnd.0 as isize);
                    }
                }
            }

            app.manage(engine);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_device_inventory,
            select_device,
            set_device_alias,
            set_device_hidden,
            get_capture_options,
            set_capture_options,
            reset_device_diagnostics,
            set_circularity_axes,
            set_bounce_threshold_ms,
            set_xinput_rumble,
            export_diagnostic_report,
        ])
        .run(tauri::generate_context!())
        .expect("error while running TraceHID");
}
