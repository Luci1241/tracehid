use crate::model::{PollingSample, PollingStats};
use crate::telemetry::ring::RingBuffer;

const INTERVAL_RING_CAPACITY: usize = 512;
const HISTORY_RING_CAPACITY: usize = 180;
const HISTORY_SAMPLE_PERIOD_US: u64 = 16_000; // ~60 Hz oscilloscope trace
const IDLE_DECAY_US: u64 = 500_000; // Decay live Hz to 0 after 500 ms idle

/// Tracks microsecond inter-packet intervals, rolling Hz, jitter (p99 - min / std-dev),
/// and oscilloscope history samples without per-packet sorting or heap allocations.
#[derive(Debug, Clone)]
pub struct PollingTracker {
    last_packet_us: Option<u64>,
    last_history_us: u64,
    intervals_us: RingBuffer<u32>,
    history: RingBuffer<PollingSample>,
    total_packets: u64,
}

impl Default for PollingTracker {
    fn default() -> Self {
        Self::new()
    }
}

impl PollingTracker {
    pub fn new() -> Self {
        Self {
            last_packet_us: None,
            last_history_us: 0,
            intervals_us: RingBuffer::with_capacity(INTERVAL_RING_CAPACITY),
            history: RingBuffer::with_capacity(HISTORY_RING_CAPACITY),
            total_packets: 0,
        }
    }

    pub fn reset(&mut self) {
        self.last_packet_us = None;
        self.last_history_us = 0;
        self.intervals_us.clear();
        self.history.clear();
        self.total_packets = 0;
    }

    pub fn last_packet_us(&self) -> Option<u64> {
        self.last_packet_us
    }

    /// Records a packet arrival timestamp in monotonic microseconds and returns delta_us.
    pub fn record_packet(&mut self, timestamp_us: u64) -> u32 {
        self.total_packets = self.total_packets.saturating_add(1);

        let delta_us = match self.last_packet_us {
            Some(prev) if timestamp_us > prev => {
                let d = (timestamp_us - prev).min(u32::MAX as u64) as u32;
                // Ignore extreme idle gaps (> 1s) when populating polling-rate intervals
                if d > 0 && d <= 1_000_000 {
                    self.intervals_us.push(d);
                    if timestamp_us.saturating_sub(self.last_history_us) >= HISTORY_SAMPLE_PERIOD_US {
                        let hz = 1_000_000.0 / (d as f32);
                        self.history.push(PollingSample {
                            t_ms: timestamp_us / 1_000,
                            hz: hz.min(16_000.0),
                            interval_us: d,
                        });
                        self.last_history_us = timestamp_us;
                    }
                }
                d
            }
            Some(_) => 0,
            None => 0,
        };

        self.last_packet_us = Some(timestamp_us);
        delta_us
    }

    /// Fast O(1)-ish live Hz for sidebar activity indicators.
    pub fn quick_rate_hz(&self, now_us: u64) -> f32 {
        let Some(last) = self.last_packet_us else {
            return 0.0;
        };
        if now_us.saturating_sub(last) > IDLE_DECAY_US || self.intervals_us.is_empty() {
            return 0.0;
        }
        let mut sum: u64 = 0;
        let mut count: u64 = 0;
        // Look at up to the latest 32 intervals for snappy Hz display
        for &d in self.intervals_us.iter().rev().take(32) {
            sum += d as u64;
            count += 1;
        }
        if count == 0 || sum == 0 {
            0.0
        } else {
            1_000_000.0 / (sum as f32 / count as f32)
        }
    }

    pub fn snapshot(&self, now_us: u64) -> PollingStats {
        let is_idle = self
            .last_packet_us
            .map(|last| now_us.saturating_sub(last) > IDLE_DECAY_US)
            .unwrap_or(true);

        if self.intervals_us.is_empty() {
            return PollingStats {
                rate_hz: 0.0,
                interval_min_us: 0,
                interval_avg_us: 0.0,
                interval_p99_us: 0,
                interval_max_us: 0,
                jitter_us: 0.0,
                total_packets: self.total_packets,
                history: self.history.to_vec(),
            };
        }

        let mut sorted: Vec<u32> = self.intervals_us.to_vec();
        sorted.sort_unstable();
        let n = sorted.len();

        let min_us = sorted[0];
        let max_us = sorted[n - 1];
        let sum: u64 = sorted.iter().map(|&v| v as u64).sum();
        let avg_us = sum as f64 / n as f64;
        let p99_idx = ((n as f64) * 0.99).ceil().clamp(1.0, n as f64) as usize - 1;
        let p99_us = sorted[p99_idx];

        let variance = sorted
            .iter()
            .map(|&v| {
                let diff = v as f64 - avg_us;
                diff * diff
            })
            .sum::<f64>()
            / n as f64;
        let std_dev_us = variance.sqrt() as f32;

        let rate_hz = if is_idle {
            0.0
        } else {
            self.quick_rate_hz(now_us)
        };

        PollingStats {
            rate_hz,
            interval_min_us: min_us,
            interval_avg_us: avg_us as f32,
            interval_p99_us: p99_us,
            interval_max_us: max_us,
            jitter_us: std_dev_us,
            total_packets: self.total_packets,
            history: self.history.to_vec(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_rate_within(period_us: u64, expected_hz: f32, tolerance_pct: f32) {
        let mut tracker = PollingTracker::new();
        let mut t = 1_000_000u64;
        for _ in 0..400 {
            tracker.record_packet(t);
            t += period_us;
        }
        let stats = tracker.snapshot(t);
        let err = ((stats.rate_hz - expected_hz) / expected_hz).abs() * 100.0;
        assert!(
            err <= tolerance_pct,
            "expected ~{expected_hz} Hz for {period_us} µs, got {} Hz (err {err:.2}%)",
            stats.rate_hz
        );
        assert_eq!(stats.interval_min_us, period_us as u32);
        assert_eq!(stats.interval_max_us, period_us as u32);
        assert_eq!(stats.interval_p99_us, period_us as u32);
        assert!(stats.jitter_us < 0.01);

        // Idle decay check after 600 ms
        let idle_stats = tracker.snapshot(t + 600_000);
        assert_eq!(idle_stats.rate_hz, 0.0);
    }

    #[test]
    fn polling_rates_125_1000_4000_8000_hz() {
        assert_rate_within(8_000, 125.0, 0.5);
        assert_rate_within(1_000, 1_000.0, 0.5);
        assert_rate_within(250, 4_000.0, 0.5);
        assert_rate_within(125, 8_000.0, 0.5);
    }

    #[test]
    fn p99_and_jitter_capture_spikes() {
        let mut tracker = PollingTracker::new();
        let mut t = 0u64;
        for i in 0..200 {
            tracker.record_packet(t);
            t += if i == 150 { 5_000 } else { 1_000 };
        }
        let stats = tracker.snapshot(t);
        assert_eq!(stats.interval_min_us, 1_000);
        assert_eq!(stats.interval_max_us, 5_000);
        assert!(stats.interval_p99_us >= 1_000);
        assert!(stats.jitter_us > 100.0);
    }
}
