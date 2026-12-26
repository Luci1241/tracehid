use std::collections::HashMap;
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use parking_lot::Mutex;
use tauri::{AppHandle, Emitter};

use crate::backends::mock::{mock_interfaces, MockGenerator};
use crate::backends::{BackendEvent, InputBackend};
use crate::model::{CaptureOptions, LogicalDeviceInfo, ResetScope, TelemetryFrame};
use crate::naming::aliases::AliasStore;
use crate::naming::{group_composite_interfaces, DiscoveredInterface};
use crate::telemetry::TelemetryStore;

pub struct EngineState {
    aliases: AliasStore,
    real_interfaces: Vec<DiscoveredInterface>,
    inventory: Vec<LogicalDeviceInfo>,
    interface_to_device: HashMap<String, String>,
    xinput_slot_to_device: HashMap<u32, String>,
    telemetry: TelemetryStore,
    selected_device_id: Option<String>,
    options: CaptureOptions,
    mock_generator: Option<MockGenerator>,
    event_tx: Sender<BackendEvent>,
}

impl EngineState {
    pub fn new(event_tx: Sender<BackendEvent>) -> Self {
        Self {
            aliases: AliasStore::load_default(),
            real_interfaces: Vec::new(),
            inventory: Vec::new(),
            interface_to_device: HashMap::new(),
            xinput_slot_to_device: HashMap::new(),
            telemetry: TelemetryStore::new(),
            selected_device_id: None,
            options: CaptureOptions::default(),
            mock_generator: None,
            event_tx,
        }
    }

    pub fn inventory(&self) -> Vec<LogicalDeviceInfo> {
        self.inventory.clone()
    }

    pub fn options(&self) -> CaptureOptions {
        self.options.clone()
    }

    pub fn select_device(&mut self, device_id: Option<String>) {
        self.selected_device_id = device_id;
        self.telemetry.mark_dirty();
    }

    pub fn set_alias(
        &mut self,
        hardware_key: &str,
        alias: Option<String>,
    ) -> Vec<LogicalDeviceInfo> {
        let _ = self.aliases.set(hardware_key, alias);
        self.rebuild_inventory();
        self.inventory.clone()
    }

    pub fn set_options(&mut self, opts: CaptureOptions) -> bool {
        let mock_changed = opts.mock_mode_enabled != self.options.mock_mode_enabled;
        self.options = opts;
        if mock_changed {
            if self.options.mock_mode_enabled {
                self.mock_generator = Some(MockGenerator::start(self.event_tx.clone()));
            } else if let Some(mut g) = self.mock_generator.take() {
                g.stop();
            }
            self.rebuild_inventory();
        }
        self.telemetry.mark_dirty();
        mock_changed
    }

    pub fn reset_device(&mut self, device_id: &str, scope: ResetScope) {
        if let Some(t) = self.telemetry.get_mut(device_id) {
            t.reset(scope);
            self.telemetry.mark_dirty();
        }
    }

    pub fn set_circularity_axes(&mut self, device_id: &str, x_axis_id: u32, y_axis_id: u32) {
        if let Some(t) = self.telemetry.get_mut(device_id) {
            t.set_circularity_axes(x_axis_id, y_axis_id);
            self.telemetry.mark_dirty();
        }
    }

    pub fn rebuild_inventory(&mut self) {
        let mut combined = self.real_interfaces.clone();
        if self.options.mock_mode_enabled {
            combined.extend(mock_interfaces());
        }
        self.inventory = group_composite_interfaces(combined, &self.aliases);

        self.interface_to_device.clear();
        self.xinput_slot_to_device.clear();
        let mut valid_ids = Vec::with_capacity(self.inventory.len());

        let mut ig_slot = 0u32;
        for dev in &self.inventory {
            valid_ids.push(dev.id.clone());
            let entry = self.telemetry.ensure_device(&dev.id);
            let max_buttons: usize = dev.interfaces.iter().map(|i| i.button_count).sum();
            if max_buttons > 0 {
                entry.ensure_button_count(max_buttons);
            }
            let is_xbox_ig = dev
                .interfaces
                .iter()
                .any(|i| i.device_path.to_ascii_uppercase().contains("IG_"));
            if is_xbox_ig && ig_slot < 4 {
                self.xinput_slot_to_device.insert(ig_slot, dev.id.clone());
                ig_slot += 1;
            }
            for iface in &dev.interfaces {
                self.interface_to_device
                    .insert(iface.interface_id.clone(), dev.id.clone());
            }
        }

        self.telemetry.retain_devices(&valid_ids);

        if let Some(ref sel) = self.selected_device_id {
            if !valid_ids.contains(sel) {
                self.selected_device_id = valid_ids.first().cloned();
            }
        } else {
            self.selected_device_id = valid_ids.first().cloned();
        }
    }

    /// Processes a single incoming event from any native or mock backend.
    /// Returns `true` if device inventory changed.
    pub fn handle_event(&mut self, event: BackendEvent) -> bool {
        let log_raw = self.options.raw_log_enabled;
        match event {
            BackendEvent::InventoryChanged(ifaces) => {
                self.real_interfaces = ifaces;
                self.rebuild_inventory();
                true
            }
            BackendEvent::HidReport {
                interface_id,
                interface_label,
                timestamp_us,
                axes,
                buttons,
                hats,
                raw_bytes,
            } => {
                if let Some(dev_id) = self.interface_to_device.get(&interface_id).cloned() {
                    let is_selected = self.selected_device_id.as_deref() == Some(dev_id.as_str());
                    self.telemetry.ensure_device(&dev_id).record_hid_report(
                        timestamp_us,
                        &interface_label,
                        &axes,
                        &buttons,
                        &hats,
                        &raw_bytes,
                        log_raw && is_selected,
                    );
                    self.telemetry.mark_dirty();
                }
                false
            }
            BackendEvent::MouseReport {
                interface_id,
                timestamp_us,
                dx,
                dy,
                wheel_v,
                wheel_h,
                button_flags,
            } => {
                if let Some(dev_id) = self.interface_to_device.get(&interface_id).cloned() {
                    let is_selected = self.selected_device_id.as_deref() == Some(dev_id.as_str());
                    let mut mask = 0u16;
                    // Map Win32 RI_MOUSE_* button flags into compact L/R/M/X1/X2 mask
                    if (button_flags & 0x0001) != 0 {
                        mask |= 1 << 0;
                    }
                    if (button_flags & 0x0004) != 0 {
                        mask |= 1 << 1;
                    }
                    if (button_flags & 0x0010) != 0 {
                        mask |= 1 << 2;
                    }
                    if (button_flags & 0x0040) != 0 {
                        mask |= 1 << 3;
                    }
                    if (button_flags & 0x0100) != 0 {
                        mask |= 1 << 4;
                    }
                    self.telemetry.ensure_device(&dev_id).record_mouse_report(
                        timestamp_us,
                        dx,
                        dy,
                        wheel_v,
                        wheel_h,
                        mask,
                        log_raw && is_selected,
                    );
                    self.telemetry.mark_dirty();
                }
                false
            }
            BackendEvent::KeyboardReport {
                interface_id,
                timestamp_us,
                vkey,
                scancode,
                is_down,
                label,
            } => {
                if let Some(dev_id) = self.interface_to_device.get(&interface_id).cloned() {
                    let is_selected = self.selected_device_id.as_deref() == Some(dev_id.as_str());
                    self.telemetry.ensure_device(&dev_id).record_keyboard_report(
                        timestamp_us,
                        vkey,
                        scancode,
                        is_down,
                        label,
                        log_raw && is_selected,
                    );
                    self.telemetry.mark_dirty();
                }
                false
            }
            BackendEvent::XInputTriggers { slot, left, right } => {
                if let Some(dev_id) = self.xinput_slot_to_device.get(&slot).cloned() {
                    self.telemetry
                        .ensure_device(&dev_id)
                        .update_xinput_triggers(left, right);
                    self.telemetry.mark_dirty();
                }
                false
            }
        }
    }

    pub fn build_frame_if_needed(
        &mut self,
        now_us: u64,
        force_heartbeat: bool,
    ) -> Option<TelemetryFrame> {
        if !self.telemetry.is_dirty() && !force_heartbeat {
            return None;
        }
        let ordered_ids: Vec<String> = self.inventory.iter().map(|d| d.id.clone()).collect();
        let selected = self.selected_device_id.clone();
        let include_raw = self.options.raw_log_enabled;
        Some(
            self.telemetry
                .build_frame(&ordered_ids, selected.as_deref(), now_us, include_raw),
        )
    }
}

pub struct AppEngine {
    pub state: Arc<Mutex<EngineState>>,
    pub backend: Arc<Mutex<Option<Box<dyn InputBackend>>>>,
}

impl AppEngine {
    pub fn start(app_handle: AppHandle) -> Self {
        let (tx, rx): (Sender<BackendEvent>, Receiver<BackendEvent>) = mpsc::channel();
        let state = Arc::new(Mutex::new(EngineState::new(tx.clone())));

        #[cfg(windows)]
        let backend_impl: Option<Box<dyn InputBackend>> = Some(Box::new(
            crate::backends::windows::WindowsRawInputBackend::start(tx),
        ));
        #[cfg(not(windows))]
        let backend_impl: Option<Box<dyn InputBackend>> = None;

        let backend = Arc::new(Mutex::new(backend_impl));

        // High-throughput event consumer thread (decoupled from UI thread)
        let consumer_state = Arc::clone(&state);
        let consumer_app = app_handle.clone();
        thread::Builder::new()
            .name("tracehid-event-consumer".into())
            .spawn(move || {
                while let Ok(evt) = rx.recv() {
                    let inv_snapshot = {
                        let mut guard = consumer_state.lock();
                        if guard.handle_event(evt) {
                            Some(guard.inventory())
                        } else {
                            None
                        }
                    };
                    if let Some(inv) = inv_snapshot {
                        let _ = consumer_app.emit("device-inventory-changed", inv);
                    }
                }
            })
            .expect("failed to spawn event consumer");

        // Frame-paced 60 Hz snapshot publisher loop (never emits per-packet IPC!)
        let pub_state = Arc::clone(&state);
        let pub_app = app_handle;
        let epoch = Instant::now();
        tauri::async_runtime::spawn(async move {
            let mut ticker = tokio::time::interval(Duration::from_millis(16));
            let mut last_heartbeat = Instant::now();
            loop {
                ticker.tick().await;
                #[cfg(windows)]
                let now_us = crate::backends::windows::monotonic_now_us();
                #[cfg(not(windows))]
                let now_us = epoch.elapsed().as_micros() as u64;
                let _ = &epoch;

                let force = last_heartbeat.elapsed() >= Duration::from_millis(250);
                let frame = {
                    let mut guard = pub_state.lock();
                    guard.build_frame_if_needed(now_us, force)
                };
                if let Some(f) = frame {
                    last_heartbeat = Instant::now();
                    let _ = pub_app.emit("telemetry-frame", f);
                }
            }
        });

        Self { state, backend }
    }
}
