use std::fs;
use std::io;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::model::{DeviceSnapshot, LogicalDeviceInfo};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ExportFormat {
    Json,
    Csv,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportResult {
    pub path: String,
    pub bytes: usize,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct DiagnosticReport<'a> {
    exported_at_unix_secs: u64,
    app_version: &'static str,
    device: &'a LogicalDeviceInfo,
    snapshot: &'a DeviceSnapshot,
}

fn unix_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn sanitize_filename(name: &str) -> String {
    let out: String = name
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '_' })
        .collect();
    let trimmed = out.trim_matches('_');
    if trimmed.is_empty() {
        "device".to_string()
    } else {
        trimmed.chars().take(48).collect()
    }
}

fn csv_escape(value: &str) -> String {
    if value.contains(',') || value.contains('"') || value.contains('\n') {
        format!("\"{}\"", value.replace('"', "\"\""))
    } else {
        value.to_string()
    }
}

pub fn build_json_report(device: &LogicalDeviceInfo, snapshot: &DeviceSnapshot) -> String {
    let report = DiagnosticReport {
        exported_at_unix_secs: unix_secs(),
        app_version: env!("CARGO_PKG_VERSION"),
        device,
        snapshot,
    };
    serde_json::to_string_pretty(&report).unwrap_or_else(|_| "{}".to_string())
}

pub fn build_csv_report(device: &LogicalDeviceInfo, snapshot: &DeviceSnapshot) -> String {
    let mut lines = Vec::new();
    lines.push("section,key_or_seq,field_1,field_2,field_3,field_4".to_string());
    lines.push(format!(
        "device,{},{},VID:{} PID:{},{:?},{}",
        csv_escape(&device.display_name),
        csv_escape(&device.manufacturer),
        device.vid_hex,
        device.pid_hex,
        device.name_source,
        csv_escape(&device.hardware_key),
    ));
    lines.push(format!(
        "polling,summary,{:.2}Hz,min={}us,avg={:.1}us,p99={}us",
        snapshot.polling.rate_hz,
        snapshot.polling.interval_min_us,
        snapshot.polling.interval_avg_us,
        snapshot.polling.interval_p99_us
    ));
    for axis in &snapshot.axes {
        lines.push(format!(
            "axis,{},raw={},norm={:.4},min={},max={}",
            csv_escape(&axis.name),
            axis.raw,
            axis.normalized,
            axis.observed_min,
            axis.observed_max
        ));
    }
    for s in &snapshot.polling.history {
        lines.push(format!(
            "polling_sample,{},t_ms={},hz={:.2},interval_us={},",
            s.t_ms, s.t_ms, s.hz, s.interval_us
        ));
    }
    for pkt in &snapshot.raw_packets {
        lines.push(format!(
            "raw_packet,{},delta_us={},iface={},len={},{}",
            pkt.seq,
            pkt.delta_us,
            csv_escape(&pkt.interface_label),
            pkt.len,
            csv_escape(&pkt.hex)
        ));
    }
    lines.join("\n") + "\n"
}

pub fn default_export_dir() -> std::path::PathBuf {
    dirs::download_dir()
        .or_else(dirs::document_dir)
        .unwrap_or_else(|| std::path::PathBuf::from("."))
}

pub fn write_export_file(
    dir: &Path,
    device: &LogicalDeviceInfo,
    snapshot: &DeviceSnapshot,
    format: ExportFormat,
) -> io::Result<ExportResult> {
    fs::create_dir_all(dir)?;
    let ext = match format {
        ExportFormat::Json => "json",
        ExportFormat::Csv => "csv",
    };
    let filename = format!(
        "tracehid_{}_{}.{}",
        sanitize_filename(&device.display_name),
        unix_secs(),
        ext
    );
    let path = dir.join(filename);
    let content = match format {
        ExportFormat::Json => build_json_report(device, snapshot),
        ExportFormat::Csv => build_csv_report(device, snapshot),
    };
    let bytes = content.len();
    fs::write(&path, content)?;
    Ok(ExportResult {
        path: path.to_string_lossy().to_string(),
        bytes,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{ConnectionType, DeviceCategory, DeviceLabStats, NameSource, PollingStats};
    use tempfile::tempdir;

    fn sample_device() -> LogicalDeviceInfo {
        LogicalDeviceInfo {
            id: "dev-1".into(),
            hardware_key: "231D:0126:SN01".into(),
            display_name: "VKBsim, Gunfighter".into(),
            resolved_name: "VKBsim Gunfighter".into(),
            custom_alias: None,
            manufacturer: "VKBsim".into(),
            name_source: NameSource::HidDescriptor,
            category: DeviceCategory::FlightStick,
            connection_type: ConnectionType::Usb,
            vid: 0x231D,
            pid: 0x0126,
            vid_hex: "231D".into(),
            pid_hex: "0126".into(),
            serial: Some("SN01".into()),
            location: None,
            disambiguator: None,
            is_input_device: true,
            is_hidden: false,
            has_xinput: false,
            is_mock: false,
            interfaces: Vec::new(),
        }
    }

    fn sample_snapshot() -> DeviceSnapshot {
        DeviceSnapshot {
            device_id: "dev-1".into(),
            timestamp_us: 1000,
            axes: Vec::new(),
            button_count: 32,
            buttons_pressed: vec![1],
            buttons_latched: vec![1, 2],
            button_press_counts: vec![3, 1],
            hats: Vec::new(),
            polling: PollingStats {
                rate_hz: 500.0,
                interval_min_us: 1990,
                interval_avg_us: 2000.0,
                interval_p99_us: 2020,
                interval_max_us: 2050,
                jitter_us: 12.0,
                total_packets: 1000,
                history: Vec::new(),
            },
            circularity: None,
            mouse: None,
            keyboard: None,
            labs: DeviceLabStats::default(),
            raw_packets: Vec::new(),
        }
    }

    #[test]
    fn json_and_csv_exports_write_valid_files() {
        let dir = tempdir().unwrap();
        let dev = sample_device();
        let snap = sample_snapshot();

        let json_res = write_export_file(dir.path(), &dev, &snap, ExportFormat::Json).unwrap();
        let json_text = fs::read_to_string(&json_res.path).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&json_text).unwrap();
        assert_eq!(parsed["device"]["vidHex"], "231D");

        let csv_res = write_export_file(dir.path(), &dev, &snap, ExportFormat::Csv).unwrap();
        let csv_text = fs::read_to_string(&csv_res.path).unwrap();
        assert!(csv_text.contains("\"VKBsim, Gunfighter\""));
        assert!(csv_text.contains("500.00Hz"));
    }
}
