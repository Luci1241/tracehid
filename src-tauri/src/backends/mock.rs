use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::Duration;
#[cfg(not(windows))]
use std::time::Instant;

use crate::backends::BackendEvent;
use crate::model::ConnectionType;
use crate::naming::DiscoveredInterface;
use crate::telemetry::{AxisReading, HatReading};

pub const MOCK_HOTAS_IFACE: &str = "mock-vkb-gunfighter-mi00";
pub const MOCK_HOTAS_VENDOR_IFACE: &str = "mock-vkb-gunfighter-mi01";
pub const MOCK_MOUSE_IFACE: &str = "mock-logitech-gpx2-mi00";

/// Returns the deterministic mock interfaces used strictly in unit tests
/// and when the user explicitly enables the **Demo Devices** toggle.
pub fn mock_interfaces() -> Vec<DiscoveredInterface> {
    vec![
        DiscoveredInterface {
            interface_id: MOCK_HOTAS_IFACE.to_string(),
            device_path: "virtual://tracehid/vkb-gunfighter/mi_00".to_string(),
            container_id: Some("mock-vkb-gunfighter".to_string()),
            parent_instance_id: Some("VIRTUAL\\VID_231D&PID_0126\\DEMO01".to_string()),
            vid: 0x231D,
            pid: 0x0126,
            hid_product: Some("VKBsim Gunfighter Mk.IV (Demo)".to_string()),
            hid_manufacturer: Some("VKBsim".to_string()),
            hid_serial: Some("DEMO-VKB-0001".to_string()),
            bus_reported_desc: Some("VKBsim Gunfighter Mk.IV".to_string()),
            bus_manufacturer: Some("VKBsim".to_string()),
            location_info: Some("Virtual Port #1".to_string()),
            usage_page: 0x01,
            usage: 0x04,
            usage_label: "Joystick".to_string(),
            is_primary_input: true,
            input_report_bytes: 28,
            button_count: 128,
            axis_count: 6,
            hat_count: 2,
            connection_type: ConnectionType::Virtual,
            is_mock: true,
        },
        DiscoveredInterface {
            interface_id: MOCK_HOTAS_VENDOR_IFACE.to_string(),
            device_path: "virtual://tracehid/vkb-gunfighter/mi_01".to_string(),
            container_id: Some("mock-vkb-gunfighter".to_string()),
            parent_instance_id: Some("VIRTUAL\\VID_231D&PID_0126\\DEMO01".to_string()),
            vid: 0x231D,
            pid: 0x0126,
            hid_product: Some("VKBsim Gunfighter Mk.IV (Demo)".to_string()),
            hid_manufacturer: Some("VKBsim".to_string()),
            hid_serial: Some("DEMO-VKB-0001".to_string()),
            bus_reported_desc: Some("VKB Config / LED Telemetry".to_string()),
            bus_manufacturer: Some("VKBsim".to_string()),
            location_info: Some("Virtual Port #1".to_string()),
            usage_page: 0xFF00,
            usage: 0x01,
            usage_label: "Vendor-Defined (0xFF00:0x01)".to_string(),
            is_primary_input: false,
            input_report_bytes: 64,
            button_count: 0,
            axis_count: 0,
            hat_count: 0,
            connection_type: ConnectionType::Virtual,
            is_mock: true,
        },
        DiscoveredInterface {
            interface_id: MOCK_MOUSE_IFACE.to_string(),
            device_path: "virtual://tracehid/logitech-gpx2/mi_00".to_string(),
            container_id: Some("mock-logitech-gpx2".to_string()),
            parent_instance_id: Some("VIRTUAL\\VID_046D&PID_C54D\\DEMO02".to_string()),
            vid: 0x046D,
            pid: 0xC54D,
            hid_product: Some("Logitech G Pro X Superlight 2 (Demo)".to_string()),
            hid_manufacturer: Some("Logitech G".to_string()),
            hid_serial: Some("DEMO-GPX2-4000".to_string()),
            bus_reported_desc: Some("LIGHTSPEED Receiver".to_string()),
            bus_manufacturer: Some("Logitech G".to_string()),
            location_info: Some("Virtual Port #2".to_string()),
            usage_page: 0x01,
            usage: 0x02,
            usage_label: "Mouse".to_string(),
            is_primary_input: true,
            input_report_bytes: 8,
            button_count: 5,
            axis_count: 0,
            hat_count: 0,
            connection_type: ConnectionType::Virtual,
            is_mock: true,
        },
    ]
}

/// Strictly isolated mock event generator (only spawned when dev/demo toggle is ON).
pub struct MockGenerator {
    running: Arc<AtomicBool>,
    handle: Option<JoinHandle<()>>,
}

impl MockGenerator {
    pub fn start(sender: std::sync::mpsc::Sender<BackendEvent>) -> Self {
        let running = Arc::new(AtomicBool::new(true));
        let flag = Arc::clone(&running);

        let handle = thread::Builder::new()
            .name("tracehid-mock-demo".into())
            .spawn(move || {
                #[cfg(not(windows))]
                let epoch = std::sync::OnceLock::<Instant>::new();
                let now_us = || -> u64 {
                    #[cfg(windows)]
                    {
                        crate::backends::windows::monotonic_now_us()
                    }
                    #[cfg(not(windows))]
                    {
                        epoch.get_or_init(Instant::now).elapsed().as_micros() as u64
                    }
                };
                let mut tick: u64 = 0;
                let mut prev_mock_click = false;

                // Batch simulated packets at ~125 Hz wall sleep while stamping QPC-aligned
                // microsecond intervals (500 Hz HOTAS + 4000 Hz mouse).
                while flag.load(Ordering::Relaxed) {
                    let base_us = now_us();
                    let phase = (base_us as f64) / 1_000_000.0;

                    // Simulated VKB Gunfighter (500 Hz equivalent ticks: 4 samples per 8ms batch)
                    for step in 0..4u64 {
                        let ts = base_us + step * 2_000;
                        let p = phase + (step as f64) * 0.002;
                        // Slight square-corner mix so circularity error shows realistic ~4-6%
                        let raw_ang = p * 2.1;
                        let cx = raw_ang.cos();
                        let sy = raw_ang.sin();
                        let r_mod = 0.96 + 0.07 * (raw_ang * 4.0).cos().abs();
                        let x_f = (cx * r_mod).clamp(-1.0, 1.0);
                        let y_f = (sy * r_mod).clamp(-1.0, 1.0);
                        let z_f = (p * 0.7).sin();
                        let rx_f = ((p * 1.1).sin() * 0.5 + 0.5).clamp(0.0, 1.0);
                        let ry_f = ((p * 0.45).cos() * 0.5 + 0.5).clamp(0.0, 1.0);
                        let rz_f = (p * 1.6).cos();

                        let to_u16_bi = |v: f64| ((v * 0.5 + 0.5).clamp(0.0, 1.0) * 65535.0) as i32;
                        let to_u16_uni = |v: f64| (v.clamp(0.0, 1.0) * 65535.0) as i32;

                        let x_raw = to_u16_bi(x_f);
                        let y_raw = to_u16_bi(y_f);
                        let mut buttons = Vec::new();
                        let sweep_btn = (((tick / 12) % 128) + 1) as u16;
                        buttons.push(sweep_btn);
                        if (tick / 40) % 2 == 0 {
                            buttons.push(1);
                        }
                        if (tick / 55) % 3 == 0 {
                            buttons.push(24);
                        }

                        let hat_idx = ((tick / 35) % 9) as i32;
                        let hat_angle = if hat_idx == 8 {
                            None
                        } else {
                            Some((hat_idx as u16) * 45)
                        };

                        let raw_bytes = [
                            0x01,
                            (x_raw & 0xFF) as u8,
                            ((x_raw >> 8) & 0xFF) as u8,
                            (y_raw & 0xFF) as u8,
                            ((y_raw >> 8) & 0xFF) as u8,
                            (sweep_btn & 0xFF) as u8,
                            hat_idx as u8,
                        ];

                        let _ = sender.send(BackendEvent::HidReport {
                            interface_id: MOCK_HOTAS_IFACE.to_string(),
                            interface_label: "Joystick (Demo)".to_string(),
                            timestamp_us: ts,
                            axes: vec![
                                AxisReading { id: 1, name: "X".into(), usage_page: 0x01, usage: 0x30, raw: x_raw, logical_min: 0, logical_max: 65535, bipolar: true },
                                AxisReading { id: 2, name: "Y".into(), usage_page: 0x01, usage: 0x31, raw: y_raw, logical_min: 0, logical_max: 65535, bipolar: true },
                                AxisReading { id: 3, name: "Z (Twist)".into(), usage_page: 0x01, usage: 0x32, raw: to_u16_bi(z_f), logical_min: 0, logical_max: 65535, bipolar: true },
                                AxisReading { id: 4, name: "Throttle (Slider)".into(), usage_page: 0x01, usage: 0x36, raw: to_u16_uni(rx_f), logical_min: 0, logical_max: 65535, bipolar: false },
                                AxisReading { id: 5, name: "Brake Lever".into(), usage_page: 0x02, usage: 0xC5, raw: to_u16_uni(ry_f), logical_min: 0, logical_max: 65535, bipolar: false },
                                AxisReading { id: 6, name: "Rz (Mini-stick)".into(), usage_page: 0x01, usage: 0x35, raw: to_u16_bi(rz_f), logical_min: 0, logical_max: 65535, bipolar: true },
                            ],
                            buttons,
                            hats: vec![
                                HatReading {
                                    id: 1,
                                    name: "POV Hat 1".into(),
                                    raw: hat_idx,
                                    angle_deg: hat_angle,
                                },
                                HatReading {
                                    id: 2,
                                    name: "POV Hat 2".into(),
                                    raw: 8 - (hat_idx % 9),
                                    angle_deg: if hat_idx == 0 { None } else { Some(((8 - hat_idx) as u16) * 45) },
                                },
                            ],
                            raw_bytes: raw_bytes.to_vec(),
                        });
                    }

                    // Simulated 4000 Hz gaming mouse (32 samples per 8ms batch, ~250 µs +/- tiny jitter)
                    let mut m_ts = base_us;
                    let want_click = (tick / 50) % 2 == 0;
                    for m in 0..32u64 {
                        let jitter = ((tick.wrapping_mul(31).wrapping_add(m * 17)) % 19) as i64 - 9;
                        m_ts = m_ts.saturating_add((250i64 + jitter).max(200) as u64);
                        let dx = ((phase * 4.0 + m as f64 * 0.05).cos() * 6.0) as i32;
                        let dy = ((phase * 6.0 + m as f64 * 0.05).sin() * 4.0) as i32;
                        // Emit Win32 Raw Input button DOWN/UP transitions (0x0001 / 0x0002)
                        let btn_flags = if m == 0 && want_click != prev_mock_click {
                            prev_mock_click = want_click;
                            if want_click { 0x0001 } else { 0x0002 }
                        } else {
                            0x0000
                        };
                        let _ = sender.send(BackendEvent::MouseReport {
                            interface_id: MOCK_MOUSE_IFACE.to_string(),
                            timestamp_us: m_ts,
                            dx,
                            dy,
                            wheel_v: 0,
                            wheel_h: 0,
                            button_flags: btn_flags,
                        });
                    }

                    tick = tick.wrapping_add(1);
                    thread::sleep(Duration::from_millis(8));
                }
            })
            .expect("failed to spawn mock demo thread");

        Self {
            running,
            handle: Some(handle),
        }
    }

    pub fn stop(&mut self) {
        self.running.store(false, Ordering::SeqCst);
        if let Some(h) = self.handle.take() {
            let _ = h.join();
        }
    }
}

impl Drop for MockGenerator {
    fn drop(&mut self) {
        self.stop();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mock_interfaces_are_flagged_as_mock() {
        let ifaces = mock_interfaces();
        assert_eq!(ifaces.len(), 3);
        assert!(ifaces.iter().all(|i| i.is_mock));
        assert!(ifaces.iter().any(|i| i.button_count == 128));
    }
}
