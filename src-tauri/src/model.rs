use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum DeviceCategory {
    FlightStick,
    Throttle,
    RudderPedals,
    RacingWheel,
    Gamepad,
    Mouse,
    Keyboard,
    GenericHid,
    Composite,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ConnectionType {
    Usb,
    Bluetooth,
    WirelessDongle,
    Virtual,
    #[default]
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum NameSource {
    HidDescriptor,
    BusReportedDesc,
    VidPidDatabase,
    VendorFallback,
    UnknownFallback,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HidInterfaceInfo {
    pub interface_id: String,
    pub device_path: String,
    pub usage_page: u16,
    pub usage: u16,
    pub usage_label: String,
    pub is_primary_input: bool,
    pub input_report_bytes: u16,
    pub button_count: usize,
    pub axis_count: usize,
    pub hat_count: usize,
    pub raw_hid_product: Option<String>,
    pub raw_bus_desc: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LogicalDeviceInfo {
    pub id: String,
    pub hardware_key: String,
    pub display_name: String,
    pub resolved_name: String,
    pub custom_alias: Option<String>,
    pub manufacturer: String,
    pub name_source: NameSource,
    pub category: DeviceCategory,
    pub connection_type: ConnectionType,
    pub vid: u16,
    pub pid: u16,
    pub vid_hex: String,
    pub pid_hex: String,
    pub serial: Option<String>,
    pub location: Option<String>,
    pub disambiguator: Option<String>,
    pub is_input_device: bool,
    pub is_hidden: bool,
    pub has_xinput: bool,
    pub is_mock: bool,
    pub interfaces: Vec<HidInterfaceInfo>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AxisState {
    pub id: u32,
    pub name: String,
    pub usage_page: u16,
    pub usage: u16,
    pub raw: i32,
    pub logical_min: i32,
    pub logical_max: i32,
    pub observed_min: i32,
    pub observed_max: i32,
    pub normalized: f32,
    pub bipolar: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HatState {
    pub id: u32,
    pub name: String,
    pub raw: i32,
    pub angle_deg: Option<u16>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PollingSample {
    pub t_ms: u64,
    pub hz: f32,
    pub interval_us: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PollingStats {
    pub rate_hz: f32,
    pub interval_min_us: u32,
    pub interval_avg_us: f32,
    pub interval_p99_us: u32,
    pub interval_max_us: u32,
    pub jitter_us: f32,
    pub total_packets: u64,
    pub history: Vec<PollingSample>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CircularityStats {
    pub x_axis_id: u32,
    pub y_axis_id: u32,
    pub x: f32,
    pub y: f32,
    pub avg_error_pct: f32,
    pub center_drift_x: f32,
    pub center_drift_y: f32,
    pub sector_radii: Vec<f32>,
    pub populated_sectors: usize,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MouseState {
    pub dx: i32,
    pub dy: i32,
    pub total_dx: i64,
    pub total_dy: i64,
    pub wheel_v: i32,
    pub wheel_h: i32,
    pub buttons_mask: u16,
    pub velocity_px_s: f32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KeyEntry {
    pub vkey: u16,
    pub scancode: u16,
    pub label: String,
    pub pressed_at_us: u64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KeyboardState {
    pub active_keys: Vec<KeyEntry>,
    pub rollover_count: usize,
    pub max_rollover_seen: usize,
    pub last_key_label: Option<String>,
    pub last_interval_us: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RawPacketEntry {
    pub seq: u64,
    pub timestamp_us: u64,
    pub delta_us: u32,
    pub interface_label: String,
    pub len: usize,
    pub hex: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BounceButtonStats {
    pub button: u16,
    pub press_count: u32,
    pub double_click_faults: u32,
    pub shortest_gap_us: Option<u32>,
    pub shortest_hold_us: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BounceEvent {
    pub button: u16,
    pub gap_us: u32,
    pub hold_us: u32,
    pub is_fault: bool,
    pub timestamp_us: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeadzoneAxisStats {
    pub axis_id: u32,
    pub name: String,
    pub resting_center: f32,
    pub noise_band_pct: f32,
    pub return_error_max_pct: f32,
    pub deflection_cycles: u32,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeviceLabStats {
    pub bounce_threshold_ms: u32,
    pub bounce_buttons: Vec<BounceButtonStats>,
    pub bounce_events: Vec<BounceEvent>,
    pub deadzone_axes: Vec<DeadzoneAxisStats>,
    pub key_shortest_hold_us: Option<u32>,
    pub key_est_scan_hz: Option<f32>,
    pub key_seen_vkeys: Vec<u16>,
    pub key_total_strokes: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeviceSnapshot {
    pub device_id: String,
    pub timestamp_us: u64,
    pub axes: Vec<AxisState>,
    pub button_count: usize,
    pub buttons_pressed: Vec<u16>,
    pub buttons_latched: Vec<u16>,
    pub button_press_counts: Vec<u32>,
    pub hats: Vec<HatState>,
    pub polling: PollingStats,
    pub circularity: Option<CircularityStats>,
    pub mouse: Option<MouseState>,
    pub keyboard: Option<KeyboardState>,
    pub labs: DeviceLabStats,
    pub raw_packets: Vec<RawPacketEntry>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OverviewAxisMini {
    pub name: String,
    pub normalized: f32,
    pub bipolar: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OverviewDeviceCard {
    pub device_id: String,
    pub active: bool,
    pub polling_hz: f32,
    pub axes: Vec<OverviewAxisMini>,
    pub buttons_pressed: Vec<u16>,
    pub hats: Vec<HatState>,
    pub active_keys: Vec<String>,
    pub mouse_velocity_px_s: Option<f32>,
    pub total_packets: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeviceActivitySummary {
    pub device_id: String,
    pub active: bool,
    pub polling_hz: f32,
    pub last_event_age_ms: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TelemetryFrame {
    pub frame_seq: u64,
    pub activities: Vec<DeviceActivitySummary>,
    pub selected_snapshot: Option<DeviceSnapshot>,
    pub overview_cards: Vec<OverviewDeviceCard>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CaptureOptions {
    pub background_mouse_keyboard: bool,
    pub raw_log_enabled: bool,
    pub mock_mode_enabled: bool,
    pub overview_mode: bool,
}

impl Default for CaptureOptions {
    fn default() -> Self {
        Self {
            background_mouse_keyboard: true,
            raw_log_enabled: false,
            mock_mode_enabled: false,
            overview_mode: false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ResetScope {
    All,
    Circularity,
    Polling,
    LatchedButtons,
    ObservedAxes,
    Labs,
    RawLog,
}

pub fn format_hex4(value: u16) -> String {
    format!("{value:04X}")
}
