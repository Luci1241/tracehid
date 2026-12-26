use std::f32::consts::TAU;

use crate::model::CircularityStats;

pub const CIRCULARITY_SECTORS: usize = 72; // 5° per bucket around 360°

/// Correctly sign-extends an arbitrary 1..=32-bit HID value when `logical_min < 0`.
pub fn decode_hid_value(raw: u32, bit_size: u16, logical_min: i32) -> i32 {
    if logical_min < 0 && (1..32).contains(&bit_size) {
        let sign_bit = 1u32 << (bit_size - 1);
        let mask = (1u32 << bit_size) - 1;
        let masked = raw & mask;
        if (masked & sign_bit) != 0 {
            (masked | !mask) as i32
        } else {
            masked as i32
        }
    } else {
        raw as i32
    }
}

/// Normalizes a raw HID axis reading to `-1.0..=1.0` (bipolar) or `0.0..=1.0` (unipolar).
pub fn normalize_axis(raw: i32, logical_min: i32, logical_max: i32, bipolar: bool) -> f32 {
    if logical_max <= logical_min {
        return 0.0;
    }
    let span = (logical_max as f64) - (logical_min as f64);
    let t = (((raw as f64) - (logical_min as f64)) / span).clamp(0.0, 1.0);
    if bipolar {
        (t * 2.0 - 1.0) as f32
    } else {
        t as f32
    }
}

/// 72-sector (5° resolution) polar circularity and center-drift tracker for 2D XY stick plots.
#[derive(Debug, Clone)]
pub struct CircularityTracker {
    pub x_axis_id: u32,
    pub y_axis_id: u32,
    current_x: f32,
    current_y: f32,
    sector_radii: [f32; CIRCULARITY_SECTORS],
    drift_sum_x: f64,
    drift_sum_y: f64,
    drift_count: u64,
}

impl CircularityTracker {
    pub fn new(x_axis_id: u32, y_axis_id: u32) -> Self {
        Self {
            x_axis_id,
            y_axis_id,
            current_x: 0.0,
            current_y: 0.0,
            sector_radii: [0.0; CIRCULARITY_SECTORS],
            drift_sum_x: 0.0,
            drift_sum_y: 0.0,
            drift_count: 0,
        }
    }

    pub fn set_axes(&mut self, x_axis_id: u32, y_axis_id: u32) {
        if self.x_axis_id != x_axis_id || self.y_axis_id != y_axis_id {
            self.x_axis_id = x_axis_id;
            self.y_axis_id = y_axis_id;
            self.reset();
        }
    }

    pub fn reset(&mut self) {
        self.sector_radii = [0.0; CIRCULARITY_SECTORS];
        self.drift_sum_x = 0.0;
        self.drift_sum_y = 0.0;
        self.drift_count = 0;
    }

    pub fn update(&mut self, x: f32, y: f32) {
        self.current_x = x.clamp(-1.0, 1.0);
        self.current_y = y.clamp(-1.0, 1.0);
        let r = (self.current_x * self.current_x + self.current_y * self.current_y).sqrt();

        if r >= 0.15 {
            let mut angle = self.current_y.atan2(self.current_x);
            if angle < 0.0 {
                angle += TAU;
            }
            let idx = ((angle / TAU) * CIRCULARITY_SECTORS as f32) as usize % CIRCULARITY_SECTORS;
            if r > self.sector_radii[idx] {
                self.sector_radii[idx] = r;
            }
        } else if r <= 0.12 {
            self.drift_sum_x += self.current_x as f64;
            self.drift_sum_y += self.current_y as f64;
            self.drift_count = self.drift_count.saturating_add(1);
        }
    }

    pub fn snapshot(&self) -> CircularityStats {
        let mut populated = 0usize;
        let mut error_sum = 0.0f32;
        for &r in &self.sector_radii {
            if r > 0.0 {
                populated += 1;
                error_sum += (r - 1.0).abs();
            }
        }
        let avg_error_pct = if populated > 0 {
            (error_sum / populated as f32) * 100.0
        } else {
            0.0
        };
        let (drift_x, drift_y) = if self.drift_count > 0 {
            (
                (self.drift_sum_x / self.drift_count as f64) as f32,
                (self.drift_sum_y / self.drift_count as f64) as f32,
            )
        } else {
            (0.0, 0.0)
        };

        CircularityStats {
            x_axis_id: self.x_axis_id,
            y_axis_id: self.y_axis_id,
            x: self.current_x,
            y: self.current_y,
            avg_error_pct,
            center_drift_x: drift_x,
            center_drift_y: drift_y,
            sector_radii: self.sector_radii.to_vec(),
            populated_sectors: populated,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sign_extension_and_normalization() {
        // 8-bit signed (-127..=127)
        assert_eq!(decode_hid_value(0xFF, 8, -127), -1);
        assert_eq!(decode_hid_value(0x81, 8, -127), -127);
        assert_eq!(decode_hid_value(0x7F, 8, -127), 127);

        // 12-bit unsigned (0..=4095)
        assert!((normalize_axis(0, 0, 4095, true) + 1.0).abs() < 1e-4);
        assert!((normalize_axis(4095, 0, 4095, true) - 1.0).abs() < 1e-4);
        assert!(normalize_axis(2047, 0, 4095, true).abs() < 0.001);

        // 16-bit unipolar throttle (0..=65535)
        assert_eq!(normalize_axis(0, 0, 65535, false), 0.0);
        assert!((normalize_axis(32768, 0, 65535, false) - 0.5).abs() < 0.001);
        assert_eq!(normalize_axis(65535, 0, 65535, false), 1.0);

        // 16-bit signed bipolar (-32768..=32767)
        assert_eq!(decode_hid_value(0x8000, 16, -32768), -32768);
        assert!((normalize_axis(-32768, -32768, 32767, true) + 1.0).abs() < 1e-4);
    }

    #[test]
    fn circularity_unit_circle_vs_square_overshoot() {
        let mut unit = CircularityTracker::new(0, 1);
        for i in 0..360 {
            let rad = (i as f32).to_radians();
            unit.update(rad.cos(), rad.sin());
        }
        let u_stats = unit.snapshot();
        assert_eq!(u_stats.populated_sectors, 72);
        assert!(u_stats.avg_error_pct < 0.5, "unit error was {}", u_stats.avg_error_pct);

        let mut square = CircularityTracker::new(0, 1);
        for i in 0..360 {
            let rad = (i as f32).to_radians();
            let c = rad.cos();
            let s = rad.sin();
            let max_abs = c.abs().max(s.abs());
            square.update(c / max_abs, s / max_abs);
        }
        let s_stats = square.snapshot();
        assert!(s_stats.avg_error_pct > 10.0, "square error was {}", s_stats.avg_error_pct);
    }
}
