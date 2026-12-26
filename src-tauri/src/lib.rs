pub mod backends;
pub mod engine;
pub mod model;
pub mod naming;
pub mod telemetry;

use tauri::{Emitter, Manager, State};

use crate::engine::AppEngine;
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
            get_capture_options,
            set_capture_options,
            reset_device_diagnostics,
            set_circularity_axes,
        ])
        .run(tauri::generate_context!())
        .expect("error while running TraceHID");
}
