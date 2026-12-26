pub mod axis;
pub mod labs;
pub mod polling;
pub mod ring;

use std::collections::HashMap;

use crate::model::{
    AxisState, DeviceActivitySummary, DeviceSnapshot, HatState, KeyEntry, KeyboardState,
    MouseState, OverviewAxisMini, OverviewDeviceCard, RawPacketEntry, ResetScope, TelemetryFrame,
};
use axis::{normalize_axis, CircularityTracker};
use labs::DeviceLabs;
use polling::PollingTracker;
use ring::RingBuffer;

pub const MAX_BUTTONS: usize = 256;
const RAW_PACKET_RING_CAPACITY: usize = 256;
const MAX_RAW_HEX_BYTES: usize = 64;
const ACTIVITY_WINDOW_US: u64 = 350_000;

#[derive(Debug, Clone)]
pub struct AxisReading {
    pub id: u32,
    pub name: String,
    pub usage_page: u16,
    pub usage: u16,
    pub raw: i32,
    pub logical_min: i32,
    pub logical_max: i32,
    pub bipolar: bool,
}

#[derive(Debug, Clone)]
pub struct HatReading {
    pub id: u32,
    pub name: String,
    pub raw: i32,
    pub angle_deg: Option<u16>,
}

fn format_hex_bytes(bytes: &[u8]) -> String {
    let slice = &bytes[..bytes.len().min(MAX_RAW_HEX_BYTES)];
    let mut out = String::with_capacity(slice.len() * 3 + 4);
    for (i, b) in slice.iter().enumerate() {
        if i > 0 {
            out.push(' ');
        }
        use std::fmt::Write;
        let _ = write!(&mut out, "{b:02X}");
    }
    if bytes.len() > MAX_RAW_HEX_BYTES {
        out.push_str(" …");
    }
    out
}

#[derive(Debug, Clone)]
pub struct DeviceTelemetry {
    pub device_id: String,
    axes: Vec<AxisState>,
    axis_index: HashMap<u32, usize>,
    hats: Vec<HatState>,
    hat_index: HashMap<u32, usize>,
    button_count: usize,
    buttons_pressed: [u64; 4],
    buttons_latched: [u64; 4],
    button_press_counts: [u32; MAX_BUTTONS],
    polling: PollingTracker,
    circularity: Option<CircularityTracker>,
    mouse: Option<MouseState>,
    keyboard: Option<KeyboardState>,
    labs: DeviceLabs,
    raw_packets: RingBuffer<RawPacketEntry>,
    raw_seq: u64,
    last_timestamp_us: u64,
}

impl DeviceTelemetry {
    pub fn new(device_id: String) -> Self {
        Self {
            device_id,
            axes: Vec::new(),
            axis_index: HashMap::new(),
            hats: Vec::new(),
            hat_index: HashMap::new(),
            button_count: 0,
            buttons_pressed: [0; 4],
            buttons_latched: [0; 4],
            button_press_counts: [0; MAX_BUTTONS],
            polling: PollingTracker::new(),
            circularity: None,
            mouse: None,
            keyboard: None,
            labs: DeviceLabs::default(),
            raw_packets: RingBuffer::with_capacity(RAW_PACKET_RING_CAPACITY),
            raw_seq: 0,
            last_timestamp_us: 0,
        }
    }

    pub fn ensure_button_count(&mut self, count: usize) {
        let clamped = count.min(MAX_BUTTONS);
        if clamped > self.button_count {
            self.button_count = clamped;
        }
    }

    pub fn reset(&mut self, scope: ResetScope) {
        match scope {
            ResetScope::All => {
                self.polling.reset();
                if let Some(c) = &mut self.circularity {
                    c.reset();
                }
                self.buttons_latched = [0; 4];
                self.button_press_counts = [0; MAX_BUTTONS];
                for axis in &mut self.axes {
                    axis.observed_min = axis.raw;
                    axis.observed_max = axis.raw;
                }
                if let Some(m) = &mut self.mouse {
                    m.total_dx = 0;
                    m.total_dy = 0;
                    m.wheel_v = 0;
                    m.wheel_h = 0;
                }
                if let Some(k) = &mut self.keyboard {
                    k.max_rollover_seen = k.active_keys.len();
                }
                self.labs.reset();
                self.raw_packets.clear();
            }
            ResetScope::Circularity => {
                if let Some(c) = &mut self.circularity {
                    c.reset();
                }
            }
            ResetScope::Polling => {
                self.polling.reset();
            }
            ResetScope::LatchedButtons => {
                self.buttons_latched = [0; 4];
                self.button_press_counts = [0; MAX_BUTTONS];
            }
            ResetScope::ObservedAxes => {
                for axis in &mut self.axes {
                    axis.observed_min = axis.raw;
                    axis.observed_max = axis.raw;
                }
            }
            ResetScope::Labs => {
                self.labs.reset();
            }
            ResetScope::RawLog => {
                self.raw_packets.clear();
            }
        }
    }

    pub fn set_bounce_threshold_ms(&mut self, threshold_ms: u32) {
        self.labs.bounce.set_threshold_ms(threshold_ms);
    }

    pub fn set_circularity_axes(&mut self, x_axis_id: u32, y_axis_id: u32) {
        match &mut self.circularity {
            Some(c) => c.set_axes(x_axis_id, y_axis_id),
            None => self.circularity = Some(CircularityTracker::new(x_axis_id, y_axis_id)),
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn record_hid_report(
        &mut self,
        timestamp_us: u64,
        interface_label: &str,
        axes: &[AxisReading],
        pressed_buttons_1based: &[u16],
        hats: &[HatReading],
        raw_bytes: &[u8],
        log_raw: bool,
    ) {
        let delta_us = self.polling.record_packet(timestamp_us);
        self.last_timestamp_us = timestamp_us;

        for a in axes {
            let norm = normalize_axis(a.raw, a.logical_min, a.logical_max, a.bipolar);
            self.labs
                .deadzone
                .record_axis(a.id, &a.name, norm, a.bipolar);
            if let Some(&idx) = self.axis_index.get(&a.id) {
                let state = &mut self.axes[idx];
                state.raw = a.raw;
                state.normalized = norm;
                state.observed_min = state.observed_min.min(a.raw);
                state.observed_max = state.observed_max.max(a.raw);
            } else {
                let idx = self.axes.len();
                self.axis_index.insert(a.id, idx);
                self.axes.push(AxisState {
                    id: a.id,
                    name: a.name.clone(),
                    usage_page: a.usage_page,
                    usage: a.usage,
                    raw: a.raw,
                    logical_min: a.logical_min,
                    logical_max: a.logical_max,
                    observed_min: a.raw,
                    observed_max: a.raw,
                    normalized: norm,
                    bipolar: a.bipolar,
                });
            }
        }

        // Auto-initialize circularity tracker once 2+ bipolar axes exist
        if self.circularity.is_none() && self.axes.len() >= 2 {
            let bipolar_ids: Vec<u32> = self
                .axes
                .iter()
                .filter(|a| a.bipolar)
                .take(2)
                .map(|a| a.id)
                .collect();
            if bipolar_ids.len() == 2 {
                self.circularity = Some(CircularityTracker::new(bipolar_ids[0], bipolar_ids[1]));
            }
        }

        if let Some(circ) = &mut self.circularity {
            let x = self
                .axis_index
                .get(&circ.x_axis_id)
                .map(|&i| self.axes[i].normalized)
                .unwrap_or(0.0);
            let y = self
                .axis_index
                .get(&circ.y_axis_id)
                .map(|&i| self.axes[i].normalized)
                .unwrap_or(0.0);
            circ.update(x, y);
        }

        for h in hats {
            if let Some(&idx) = self.hat_index.get(&h.id) {
                self.hats[idx].raw = h.raw;
                self.hats[idx].angle_deg = h.angle_deg;
            } else {
                let idx = self.hats.len();
                self.hat_index.insert(h.id, idx);
                self.hats.push(HatState {
                    id: h.id,
                    name: h.name.clone(),
                    raw: h.raw,
                    angle_deg: h.angle_deg,
                });
            }
        }

        let mut new_pressed = [0u64; 4];
        for &btn in pressed_buttons_1based {
            if btn >= 1 && (btn as usize) <= MAX_BUTTONS {
                let zero = (btn - 1) as usize;
                let word = zero / 64;
                let bit = zero % 64;
                new_pressed[word] |= 1u64 << bit;
                if (btn as usize) > self.button_count {
                    self.button_count = btn as usize;
                }
                // Detect rising edge for press counter
                if (self.buttons_pressed[word] & (1u64 << bit)) == 0 {
                    self.button_press_counts[zero] = self.button_press_counts[zero].saturating_add(1);
                }
                self.buttons_latched[word] |= 1u64 << bit;
            }
        }
        // Track press/release transitions for debounce lab (buttons 1..=16)
        for btn in 1..=16u16 {
            let zero = (btn - 1) as usize;
            let bit = 1u64 << zero;
            let was_down = (self.buttons_pressed[0] & bit) != 0;
            let is_down = (new_pressed[0] & bit) != 0;
            if is_down != was_down {
                self.labs.bounce.record_transition(btn, is_down, timestamp_us);
            }
        }
        self.buttons_pressed = new_pressed;

        if log_raw && !raw_bytes.is_empty() {
            self.raw_seq = self.raw_seq.saturating_add(1);
            self.raw_packets.push(RawPacketEntry {
                seq: self.raw_seq,
                timestamp_us,
                delta_us,
                interface_label: interface_label.to_string(),
                len: raw_bytes.len(),
                hex: format_hex_bytes(raw_bytes),
            });
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn record_mouse_report(
        &mut self,
        timestamp_us: u64,
        dx: i32,
        dy: i32,
        wheel_v: i32,
        wheel_h: i32,
        ri_button_flags: u16,
        log_raw: bool,
    ) {
        let delta_us = self.polling.record_packet(timestamp_us);
        self.last_timestamp_us = timestamp_us;

        let mouse = self.mouse.get_or_insert_with(MouseState::default);
        mouse.dx = dx;
        mouse.dy = dy;
        mouse.total_dx = mouse.total_dx.saturating_add(dx as i64);
        mouse.total_dy = mouse.total_dy.saturating_add(dy as i64);
        mouse.wheel_v = mouse.wheel_v.saturating_add(wheel_v);
        mouse.wheel_h = mouse.wheel_h.saturating_add(wheel_h);

        // Win32 Raw Input `usButtonFlags` sends DOWN/UP transitions, not full held state.
        let mut mask = mouse.buttons_mask;
        for (bit, (down_flag, up_flag)) in [
            (0u16, (0x0001u16, 0x0002u16)),
            (1u16, (0x0004u16, 0x0008u16)),
            (2u16, (0x0010u16, 0x0020u16)),
            (3u16, (0x0040u16, 0x0080u16)),
            (4u16, (0x0100u16, 0x0200u16)),
        ] {
            if (ri_button_flags & down_flag) != 0 {
                mask |= 1 << bit;
            }
            if (ri_button_flags & up_flag) != 0 {
                mask &= !(1 << bit);
            }
        }
        mouse.buttons_mask = mask;
        mouse.velocity_px_s = if delta_us > 0 {
            let dist = ((dx as f32).powi(2) + (dy as f32).powi(2)).sqrt();
            dist * (1_000_000.0 / delta_us as f32)
        } else {
            0.0
        };

        // Mirror held mouse buttons into the standard button tracker (M1..M5) + bounce lab
        self.ensure_button_count(5);
        let mut new_pressed = [0u64; 4];
        for bit in 0..5u16 {
            let zero = bit as usize;
            let b = zero % 64;
            let was_down = (self.buttons_pressed[0] & (1u64 << b)) != 0;
            let is_down = (mask & (1 << bit)) != 0;
            if is_down != was_down {
                self.labs
                    .bounce
                    .record_transition(bit + 1, is_down, timestamp_us);
            }
            if is_down {
                new_pressed[0] |= 1u64 << b;
                if !was_down {
                    self.button_press_counts[zero] = self.button_press_counts[zero].saturating_add(1);
                }
                self.buttons_latched[0] |= 1u64 << b;
            }
        }
        self.buttons_pressed = new_pressed;

        if log_raw {
            self.raw_seq = self.raw_seq.saturating_add(1);
            self.raw_packets.push(RawPacketEntry {
                seq: self.raw_seq,
                timestamp_us,
                delta_us,
                interface_label: "Mouse".to_string(),
                len: 8,
                hex: format!(
                    "DX:{dx:+} DY:{dy:+} WV:{wheel_v:+} WH:{wheel_h:+} BTN:0x{mask:02X}"
                ),
            });
        }
    }

    pub fn record_keyboard_report(
        &mut self,
        timestamp_us: u64,
        vkey: u16,
        scancode: u16,
        is_down: bool,
        label: String,
        log_raw: bool,
    ) {
        let delta_us = self.polling.record_packet(timestamp_us);
        self.last_timestamp_us = timestamp_us;

        let kb = self.keyboard.get_or_insert_with(KeyboardState::default);
        kb.last_interval_us = delta_us;
        kb.last_key_label = Some(label.clone());
        self.labs.key_timing.record_key(vkey, is_down, timestamp_us);

        if is_down {
            if !kb.active_keys.iter().any(|k| k.vkey == vkey && k.scancode == scancode) {
                kb.active_keys.push(KeyEntry {
                    vkey,
                    scancode,
                    label: label.clone(),
                    pressed_at_us: timestamp_us,
                });
            }
        } else {
            kb.active_keys.retain(|k| !(k.vkey == vkey && k.scancode == scancode));
        }
        kb.rollover_count = kb.active_keys.len();
        if kb.rollover_count > kb.max_rollover_seen {
            kb.max_rollover_seen = kb.rollover_count;
        }

        if log_raw {
            self.raw_seq = self.raw_seq.saturating_add(1);
            self.raw_packets.push(RawPacketEntry {
                seq: self.raw_seq,
                timestamp_us,
                delta_us,
                interface_label: "Keyboard".to_string(),
                len: 4,
                hex: format!(
                    "{} VK:0x{vkey:02X} SC:0x{scancode:02X} ({label})",
                    if is_down { "DN" } else { "UP" }
                ),
            });
        }
    }

    pub fn update_xinput_triggers(&mut self, left: u8, right: u8) {
        for (id, name, usage, raw) in [
            (0x02_00C4u32, "Left Trigger (LT)", 0xC4u16, left as i32),
            (0x02_00C5u32, "Right Trigger (RT)", 0xC5u16, right as i32),
        ] {
            let norm = normalize_axis(raw, 0, 255, false);
            if let Some(&idx) = self.axis_index.get(&id) {
                let s = &mut self.axes[idx];
                s.raw = raw;
                s.normalized = norm;
                s.observed_min = s.observed_min.min(raw);
                s.observed_max = s.observed_max.max(raw);
            } else {
                let idx = self.axes.len();
                self.axis_index.insert(id, idx);
                self.axes.push(AxisState {
                    id,
                    name: name.to_string(),
                    usage_page: 0x02,
                    usage,
                    raw,
                    logical_min: 0,
                    logical_max: 255,
                    observed_min: raw,
                    observed_max: raw,
                    normalized: norm,
                    bipolar: false,
                });
            }
        }
    }

    pub fn activity_summary(&self, now_us: u64) -> DeviceActivitySummary {
        let age_us = now_us.saturating_sub(self.last_timestamp_us);
        let active = self.last_timestamp_us > 0 && age_us <= ACTIVITY_WINDOW_US;
        DeviceActivitySummary {
            device_id: self.device_id.clone(),
            active,
            polling_hz: self.polling.quick_rate_hz(now_us),
            last_event_age_ms: if self.last_timestamp_us == 0 {
                u64::MAX
            } else {
                age_us / 1_000
            },
        }
    }

    pub fn overview_card(&self, now_us: u64) -> OverviewDeviceCard {
        let age_us = now_us.saturating_sub(self.last_timestamp_us);
        let active = self.last_timestamp_us > 0 && age_us <= ACTIVITY_WINDOW_US;
        let mut pressed = Vec::new();
        for zero in 0..self.button_count.min(MAX_BUTTONS) {
            let word = zero / 64;
            let bit = zero % 64;
            if (self.buttons_pressed[word] & (1u64 << bit)) != 0 {
                pressed.push((zero + 1) as u16);
                if pressed.len() >= 8 {
                    break;
                }
            }
        }
        let axes = self
            .axes
            .iter()
            .take(6)
            .map(|a| OverviewAxisMini {
                name: a.name.clone(),
                normalized: a.normalized,
                bipolar: a.bipolar,
            })
            .collect();
        let active_keys = self
            .keyboard
            .as_ref()
            .map(|kb| {
                kb.active_keys
                    .iter()
                    .take(6)
                    .map(|k| k.label.clone())
                    .collect()
            })
            .unwrap_or_default();

        OverviewDeviceCard {
            device_id: self.device_id.clone(),
            active,
            polling_hz: self.polling.quick_rate_hz(now_us),
            axes,
            buttons_pressed: pressed,
            hats: self.hats.clone(),
            active_keys,
            mouse_velocity_px_s: self.mouse.as_ref().map(|m| m.velocity_px_s),
            total_packets: self.polling.snapshot(now_us).total_packets,
        }
    }

    pub fn snapshot(&self, now_us: u64, include_raw_log: bool) -> DeviceSnapshot {
        let mut buttons_pressed = Vec::new();
        let mut buttons_latched = Vec::new();
        for zero in 0..self.button_count {
            let word = zero / 64;
            let bit = zero % 64;
            if (self.buttons_pressed[word] & (1u64 << bit)) != 0 {
                buttons_pressed.push((zero + 1) as u16);
            }
            if (self.buttons_latched[word] & (1u64 << bit)) != 0 {
                buttons_latched.push((zero + 1) as u16);
            }
        }

        DeviceSnapshot {
            device_id: self.device_id.clone(),
            timestamp_us: now_us,
            axes: self.axes.clone(),
            button_count: self.button_count,
            buttons_pressed,
            buttons_latched,
            button_press_counts: self.button_press_counts[..self.button_count].to_vec(),
            hats: self.hats.clone(),
            polling: self.polling.snapshot(now_us),
            circularity: self.circularity.as_ref().map(|c| c.snapshot()),
            mouse: self.mouse.clone(),
            keyboard: self.keyboard.clone(),
            labs: self.labs.snapshot(),
            raw_packets: if include_raw_log {
                self.raw_packets.to_vec()
            } else {
                Vec::new()
            },
        }
    }
}

/// Manages telemetry across all logical devices and produces coalesced 60 Hz frames.
#[derive(Debug, Default)]
pub struct TelemetryStore {
    devices: HashMap<String, DeviceTelemetry>,
    frame_seq: u64,
    dirty: bool,
}

impl TelemetryStore {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn ensure_device(&mut self, device_id: &str) -> &mut DeviceTelemetry {
        self.devices
            .entry(device_id.to_string())
            .or_insert_with(|| DeviceTelemetry::new(device_id.to_string()))
    }

    pub fn retain_devices(&mut self, valid_ids: &[String]) {
        self.devices.retain(|id, _| valid_ids.contains(id));
        self.dirty = true;
    }

    pub fn mark_dirty(&mut self) {
        self.dirty = true;
    }

    pub fn is_dirty(&self) -> bool {
        self.dirty
    }

    pub fn get_mut(&mut self, device_id: &str) -> Option<&mut DeviceTelemetry> {
        self.devices.get_mut(device_id)
    }

    pub fn build_frame(
        &mut self,
        ordered_device_ids: &[String],
        selected_device_id: Option<&str>,
        now_us: u64,
        include_raw_log: bool,
        include_overview: bool,
    ) -> TelemetryFrame {
        self.frame_seq = self.frame_seq.saturating_add(1);
        self.dirty = false;

        let activities = ordered_device_ids
            .iter()
            .map(|id| {
                self.devices
                    .get(id)
                    .map(|t| t.activity_summary(now_us))
                    .unwrap_or(DeviceActivitySummary {
                        device_id: id.clone(),
                        active: false,
                        polling_hz: 0.0,
                        last_event_age_ms: u64::MAX,
                    })
            })
            .collect();

        let selected_snapshot = if include_overview {
            None
        } else {
            selected_device_id
                .and_then(|id| self.devices.get(id))
                .map(|t| t.snapshot(now_us, include_raw_log))
        };

        let overview_cards = if include_overview {
            ordered_device_ids
                .iter()
                .filter_map(|id| self.devices.get(id).map(|t| t.overview_card(now_us)))
                .collect()
        } else {
            Vec::new()
        };

        TelemetryFrame {
            frame_seq: self.frame_seq,
            activities,
            selected_snapshot,
            overview_cards,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coalesces_10000_high_frequency_packets_into_single_bounded_frame() {
        let mut store = TelemetryStore::new();
        let dev_id = "dev-hotas".to_string();
        let mut t = 1_000_000u64;

        for i in 0..10_000u64 {
            let entry = store.ensure_device(&dev_id);
            let buttons = if i % 500 == 0 { vec![1u16, 128u16] } else { vec![] };
            let raw = [0x01, (i & 0xFF) as u8, 0x7F, 0x80];
            entry.record_hid_report(
                t,
                "Joystick",
                &[AxisReading {
                    id: 1,
                    name: "X".into(),
                    usage_page: 0x01,
                    usage: 0x30,
                    raw: (i % 65536) as i32,
                    logical_min: 0,
                    logical_max: 65535,
                    bipolar: true,
                }],
                &buttons,
                &[],
                &raw,
                false, // raw_log_enabled = false -> zero raw packet overhead
            );
            t += 125; // 8000 Hz
        }
        store.mark_dirty();

        let frame = store.build_frame(std::slice::from_ref(&dev_id), Some(&dev_id), t, false, false);
        assert_eq!(frame.frame_seq, 1);
        let snap = frame.selected_snapshot.unwrap();
        assert_eq!(snap.polling.total_packets, 10_000);
        assert!(snap.polling.rate_hz > 7_900.0 && snap.polling.rate_hz < 8_100.0);
        assert_eq!(snap.button_count, 128);
        assert!(snap.buttons_latched.contains(&128));
        assert!(snap.raw_packets.is_empty());
        assert!(frame.overview_cards.is_empty());
        assert!(snap.polling.history.len() <= 180);
    }

    #[test]
    fn raw_log_is_bounded_when_enabled() {
        let mut store = TelemetryStore::new();
        let dev_id = "dev-log".to_string();
        for i in 0..400u64 {
            store.ensure_device(&dev_id).record_hid_report(
                1000 * i,
                "HID",
                &[],
                &[],
                &[],
                &[0xAA, (i & 0xFF) as u8],
                true,
            );
        }
        let frame = store.build_frame(std::slice::from_ref(&dev_id), Some(&dev_id), 400_000, true, false);
        let snap = frame.selected_snapshot.unwrap();
        assert_eq!(snap.raw_packets.len(), RAW_PACKET_RING_CAPACITY);
        assert_eq!(snap.raw_packets.last().unwrap().seq, 400);
    }

    #[test]
    fn overview_cards_populated_only_in_overview_mode() {
        let mut store = TelemetryStore::new();
        let a = "dev-a".to_string();
        let b = "dev-b".to_string();
        store.ensure_device(&a).record_mouse_report(10_000, 3, -2, 0, 0, 0x0001, false);
        store.ensure_device(&b).record_keyboard_report(10_000, 0x41, 0x1E, true, "A".into(), false);
        let ids = vec![a.clone(), b];

        let ov = store.build_frame(&ids, Some(&a), 12_000, false, true);
        assert!(ov.selected_snapshot.is_none());
        assert_eq!(ov.overview_cards.len(), 2);
        assert_eq!(ov.overview_cards[1].active_keys, vec!["A".to_string()]);
    }

    #[test]
    fn mouse_buttons_persist_across_move_packets_until_release() {
        let mut dev = DeviceTelemetry::new("dev-mouse".into());
        // M1 down
        dev.record_mouse_report(1_000, 0, 0, 0, 0, 0x0001, false);
        assert_eq!(dev.snapshot(1_500, false).buttons_pressed, vec![1]);
        // Move with flags = 0 -> M1 must stay pressed!
        dev.record_mouse_report(2_000, 5, -3, 0, 0, 0x0000, false);
        assert_eq!(dev.snapshot(2_500, false).buttons_pressed, vec![1]);
        assert_eq!(dev.snapshot(2_500, false).button_press_counts[0], 1);
        // M1 up
        dev.record_mouse_report(3_000, 0, 0, 0, 0, 0x0002, false);
        let after = dev.snapshot(3_500, false);
        assert!(after.buttons_pressed.is_empty());
        assert_eq!(after.buttons_latched, vec![1]);
    }
}
