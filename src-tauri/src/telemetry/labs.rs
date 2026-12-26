use std::collections::{BTreeSet, HashMap};

use crate::model::{BounceButtonStats, BounceEvent, DeadzoneAxisStats, DeviceLabStats};
use crate::telemetry::ring::RingBuffer;

const MAX_BOUNCE_BUTTONS: usize = 16;
const BOUNCE_EVENT_CAPACITY: usize = 32;
pub const DEFAULT_BOUNCE_THRESHOLD_MS: u32 = 80;

#[derive(Debug, Clone, Default)]
struct ButtonBounceState {
    press_count: u32,
    double_click_faults: u32,
    last_down_us: Option<u64>,
    last_up_us: Option<u64>,
    shortest_gap_us: Option<u32>,
    shortest_hold_us: Option<u32>,
}

/// Detects switch chatter / unintended double-clicks on mice, HOTAS triggers, and gamepads.
#[derive(Debug, Clone)]
pub struct BounceTracker {
    threshold_us: u64,
    buttons: HashMap<u16, ButtonBounceState>,
    events: RingBuffer<BounceEvent>,
}

impl Default for BounceTracker {
    fn default() -> Self {
        Self::new(DEFAULT_BOUNCE_THRESHOLD_MS)
    }
}

impl BounceTracker {
    pub fn new(threshold_ms: u32) -> Self {
        Self {
            threshold_us: (threshold_ms as u64) * 1_000,
            buttons: HashMap::new(),
            events: RingBuffer::with_capacity(BOUNCE_EVENT_CAPACITY),
        }
    }

    pub fn set_threshold_ms(&mut self, threshold_ms: u32) {
        self.threshold_us = (threshold_ms.clamp(10, 250) as u64) * 1_000;
    }

    pub fn reset(&mut self) {
        self.buttons.clear();
        self.events.clear();
    }

    pub fn record_transition(&mut self, button_1based: u16, is_down: bool, timestamp_us: u64) {
        if button_1based == 0 || (button_1based as usize) > MAX_BOUNCE_BUTTONS {
            return;
        }
        let state = self.buttons.entry(button_1based).or_default();
        if is_down {
            state.press_count = state.press_count.saturating_add(1);
            if let Some(prev_up) = state.last_up_us {
                if timestamp_us >= prev_up {
                    let gap_us = (timestamp_us - prev_up).min(u32::MAX as u64) as u32;
                    state.shortest_gap_us = Some(
                        state
                            .shortest_gap_us
                            .map(|cur| cur.min(gap_us))
                            .unwrap_or(gap_us),
                    );
                    let is_fault = (gap_us as u64) < self.threshold_us;
                    if is_fault {
                        state.double_click_faults = state.double_click_faults.saturating_add(1);
                    }
                    let hold_us = state
                        .last_down_us
                        .and_then(|d| prev_up.checked_sub(d))
                        .map(|h| h.min(u32::MAX as u64) as u32)
                        .unwrap_or(0);
                    if is_fault || self.events.len() < BOUNCE_EVENT_CAPACITY {
                        self.events.push(BounceEvent {
                            button: button_1based,
                            gap_us,
                            hold_us,
                            is_fault,
                            timestamp_us,
                        });
                    }
                }
            }
            state.last_down_us = Some(timestamp_us);
        } else {
            if let Some(prev_down) = state.last_down_us {
                if timestamp_us >= prev_down {
                    let hold_us = (timestamp_us - prev_down).min(u32::MAX as u64) as u32;
                    state.shortest_hold_us = Some(
                        state
                            .shortest_hold_us
                            .map(|cur| cur.min(hold_us))
                            .unwrap_or(hold_us),
                    );
                }
            }
            state.last_up_us = Some(timestamp_us);
        }
    }

    pub fn snapshot(&self) -> (u32, Vec<BounceButtonStats>, Vec<BounceEvent>) {
        let mut list: Vec<BounceButtonStats> = self
            .buttons
            .iter()
            .map(|(&button, s)| BounceButtonStats {
                button,
                press_count: s.press_count,
                double_click_faults: s.double_click_faults,
                shortest_gap_us: s.shortest_gap_us,
                shortest_hold_us: s.shortest_hold_us,
            })
            .collect();
        list.sort_by_key(|b| b.button);
        ((self.threshold_us / 1_000) as u32, list, self.events.to_vec())
    }
}

/// Tracks shortest key press duration (effective scan rate) and session-seen virtual keys.
#[derive(Debug, Clone, Default)]
pub struct KeyTimingTracker {
    down_times: HashMap<u16, u64>,
    shortest_hold_us: Option<u32>,
    seen_vkeys: BTreeSet<u16>,
    total_strokes: u64,
}

impl KeyTimingTracker {
    pub fn reset(&mut self) {
        self.down_times.clear();
        self.shortest_hold_us = None;
        self.seen_vkeys.clear();
        self.total_strokes = 0;
    }

    pub fn record_key(&mut self, vkey: u16, is_down: bool, timestamp_us: u64) {
        if is_down {
            if let std::collections::hash_map::Entry::Vacant(e) = self.down_times.entry(vkey) {
                e.insert(timestamp_us);
                self.total_strokes = self.total_strokes.saturating_add(1);
                self.seen_vkeys.insert(vkey);
            }
        } else if let Some(down_at) = self.down_times.remove(&vkey) {
            if timestamp_us > down_at {
                let hold = (timestamp_us - down_at).min(u32::MAX as u64) as u32;
                if hold >= 100 {
                    self.shortest_hold_us = Some(
                        self.shortest_hold_us
                            .map(|cur| cur.min(hold))
                            .unwrap_or(hold),
                    );
                }
            }
        }
    }

    pub fn snapshot(&self) -> (Option<u32>, Option<f32>, Vec<u16>, u64) {
        let est_hz = self
            .shortest_hold_us
            .filter(|&h| h > 0)
            .map(|h| (1_000_000.0 / h as f32).min(8_000.0));
        (
            self.shortest_hold_us,
            est_hz,
            self.seen_vkeys.iter().copied().collect(),
            self.total_strokes,
        )
    }
}

#[derive(Debug, Clone)]
struct AxisRestState {
    name: String,
    rest_sum: f64,
    rest_count: u64,
    rest_min: f32,
    rest_max: f32,
    saw_deflection: bool,
    return_error_max: f32,
    deflection_cycles: u32,
}

/// Measures bipolar axis noise floor at rest (suggested deadzone) and center-return repeatability.
#[derive(Debug, Clone, Default)]
pub struct DeadzoneTracker {
    axes: HashMap<u32, AxisRestState>,
}

impl DeadzoneTracker {
    pub fn reset(&mut self) {
        self.axes.clear();
    }

    pub fn record_axis(&mut self, axis_id: u32, name: &str, normalized: f32, bipolar: bool) {
        if !bipolar {
            return;
        }
        let abs_v = normalized.abs();
        let entry = self.axes.entry(axis_id).or_insert_with(|| AxisRestState {
            name: name.to_string(),
            rest_sum: 0.0,
            rest_count: 0,
            rest_min: normalized,
            rest_max: normalized,
            saw_deflection: false,
            return_error_max: 0.0,
            deflection_cycles: 0,
        });

        if abs_v >= 0.65 {
            entry.saw_deflection = true;
        } else if abs_v <= 0.15 {
            if entry.saw_deflection {
                entry.saw_deflection = false;
                entry.deflection_cycles = entry.deflection_cycles.saturating_add(1);
                entry.return_error_max = entry.return_error_max.max(abs_v);
            }
            entry.rest_sum += normalized as f64;
            entry.rest_count = entry.rest_count.saturating_add(1);
            entry.rest_min = entry.rest_min.min(normalized);
            entry.rest_max = entry.rest_max.max(normalized);
        }
    }

    pub fn snapshot(&self) -> Vec<DeadzoneAxisStats> {
        let mut out: Vec<DeadzoneAxisStats> = self
            .axes
            .iter()
            .filter(|(_, s)| s.rest_count > 0)
            .map(|(&axis_id, s)| {
                let center = (s.rest_sum / s.rest_count as f64) as f32;
                let noise_band_pct = ((s.rest_max - s.rest_min).max(0.0)) * 100.0;
                DeadzoneAxisStats {
                    axis_id,
                    name: s.name.clone(),
                    resting_center: center,
                    noise_band_pct,
                    return_error_max_pct: s.return_error_max * 100.0,
                    deflection_cycles: s.deflection_cycles,
                }
            })
            .collect();
        out.sort_by_key(|a| a.axis_id);
        out
    }
}

/// Combined diagnostic labs state per device.
#[derive(Debug, Clone, Default)]
pub struct DeviceLabs {
    pub bounce: BounceTracker,
    pub key_timing: KeyTimingTracker,
    pub deadzone: DeadzoneTracker,
}

impl DeviceLabs {
    pub fn reset(&mut self) {
        self.bounce.reset();
        self.key_timing.reset();
        self.deadzone.reset();
    }

    pub fn snapshot(&self) -> DeviceLabStats {
        let (threshold_ms, bounce_buttons, bounce_events) = self.bounce.snapshot();
        let (key_shortest_hold_us, key_est_scan_hz, key_seen_vkeys, key_total_strokes) =
            self.key_timing.snapshot();
        DeviceLabStats {
            bounce_threshold_ms: threshold_ms,
            bounce_buttons,
            bounce_events,
            deadzone_axes: self.deadzone.snapshot(),
            key_shortest_hold_us,
            key_est_scan_hz,
            key_seen_vkeys,
            key_total_strokes,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bounce_tracker_detects_double_click_faults() {
        let mut tracker = BounceTracker::new(80);
        // Normal press & release (150 ms gap before next press)
        tracker.record_transition(1, true, 100_000);
        tracker.record_transition(1, false, 150_000);
        tracker.record_transition(1, true, 300_000); // gap = 150 ms -> OK
        tracker.record_transition(1, false, 340_000);
        tracker.record_transition(1, true, 362_000); // gap = 22 ms -> FAULT!
        tracker.record_transition(1, false, 400_000);

        let (_, buttons, events) = tracker.snapshot();
        assert_eq!(buttons.len(), 1);
        assert_eq!(buttons[0].press_count, 3);
        assert_eq!(buttons[0].double_click_faults, 1);
        assert_eq!(buttons[0].shortest_gap_us, Some(22_000));
        assert!(events.iter().any(|e| e.is_fault && e.gap_us == 22_000));
    }

    #[test]
    fn deadzone_tracker_measures_return_cycles_and_noise() {
        let mut dz = DeadzoneTracker::default();
        dz.record_axis(1, "X", 0.01, true);
        dz.record_axis(1, "X", -0.01, true);
        dz.record_axis(1, "X", 0.95, true); // Full deflection
        dz.record_axis(1, "X", 0.03, true); // Returned slightly off-center

        let stats = dz.snapshot();
        assert_eq!(stats.len(), 1);
        assert_eq!(stats[0].deflection_cycles, 1);
        assert!((stats[0].noise_band_pct - 4.0).abs() < 0.01);
        assert!((stats[0].return_error_max_pct - 3.0).abs() < 0.01);
    }

    #[test]
    fn key_timing_tracker_latches_vkeys_and_estimates_scan_rate() {
        let mut kt = KeyTimingTracker::default();
        kt.record_key(0x41, true, 1_000_000);
        kt.record_key(0x41, false, 1_004_000); // 4 ms hold -> 250 Hz est
        let (hold, hz, seen, total) = kt.snapshot();
        assert_eq!(hold, Some(4_000));
        assert!((hz.unwrap() - 250.0).abs() < 1.0);
        assert_eq!(seen, vec![0x41]);
        assert_eq!(total, 1);
    }
}
