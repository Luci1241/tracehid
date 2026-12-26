pub mod aliases;
pub mod vid_pid_db;

use std::collections::hash_map::DefaultHasher;
use std::collections::{BTreeMap, HashMap};
use std::hash::{Hash, Hasher};

use crate::model::{
    format_hex4, ConnectionType, DeviceCategory, HidInterfaceInfo, LogicalDeviceInfo, NameSource,
};
use aliases::AliasStore;
use vid_pid_db::{lookup_vendor, lookup_vid_pid};

#[derive(Debug, Clone)]
pub struct DiscoveredInterface {
    pub interface_id: String,
    pub device_path: String,
    pub container_id: Option<String>,
    pub parent_instance_id: Option<String>,
    pub vid: u16,
    pub pid: u16,
    pub hid_product: Option<String>,
    pub hid_manufacturer: Option<String>,
    pub hid_serial: Option<String>,
    pub bus_reported_desc: Option<String>,
    pub bus_manufacturer: Option<String>,
    pub location_info: Option<String>,
    pub usage_page: u16,
    pub usage: u16,
    pub usage_label: String,
    pub is_primary_input: bool,
    pub input_report_bytes: u16,
    pub button_count: usize,
    pub axis_count: usize,
    pub hat_count: usize,
    pub connection_type: ConnectionType,
    pub is_mock: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawDeviceMetadata {
    pub vid: u16,
    pub pid: u16,
    pub hid_product: Option<String>,
    pub hid_manufacturer: Option<String>,
    pub bus_reported_desc: Option<String>,
    pub bus_manufacturer: Option<String>,
    pub usage_page: u16,
    pub usage: u16,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedIdentity {
    pub product_name: String,
    pub manufacturer: String,
    pub name_source: NameSource,
    pub category_hint: Option<DeviceCategory>,
}

/// Strips NULs, control characters, and collapses repeated whitespace.
pub fn sanitize_descriptor(raw: &str) -> Option<String> {
    let filtered: String = raw
        .chars()
        .map(|c| {
            if c == '\0' || c.is_control() {
                ' '
            } else {
                c
            }
        })
        .collect();
    let collapsed = filtered.split_whitespace().collect::<Vec<_>>().join(" ");
    if collapsed.is_empty() {
        None
    } else {
        Some(collapsed)
    }
}

fn is_numbered_generic(lower: &str, prefix: &str) -> bool {
    if let Some(rest) = lower.strip_prefix(prefix) {
        let trimmed = rest.trim();
        !trimmed.is_empty() && trimmed.chars().all(|c| c.is_ascii_digit())
    } else {
        false
    }
}

/// Returns true for generic OS driver/class strings that must NEVER be shown as primary names.
pub fn is_generic_os_name(name: &str) -> bool {
    let Some(clean) = sanitize_descriptor(name) else {
        return true;
    };
    let lower = clean.to_ascii_lowercase();

    const EXACT_BLOCKLIST: &[&str] = &[
        "usb input device",
        "usb composite device",
        "composite device",
        "hid-compliant game controller",
        "hid-compliant mouse",
        "hid-compliant consumer control device",
        "hid-compliant vendor-defined device",
        "hid-compliant system controller",
        "hid-compliant touch pad",
        "hid-compliant pen",
        "hid-compliant device",
        "hid keyboard device",
        "hid mouse",
        "generic usb joystick",
        "usb gamepad",
        "usb joystick",
        "usb device",
        "input device",
        "hid device",
        "game controller",
        "(standard system devices)",
        "(standard keyboards)",
        "(standard mice and other pointing devices)",
        "standard ps/2 keyboard",
        "ps/2 compatible mouse",
        "xinput compatible hid device",
        "hid vhf driver",
        "microsoft",
        "unknown",
        "unknown device",
        "n/a",
        "none",
    ];

    if EXACT_BLOCKLIST.contains(&lower.as_str()) {
        return true;
    }

    if is_numbered_generic(&lower, "usb device")
        || is_numbered_generic(&lower, "hid device")
        || is_numbered_generic(&lower, "input device")
        || is_numbered_generic(&lower, "game controller")
        || is_numbered_generic(&lower, "generic joystick")
    {
        return true;
    }

    false
}

fn non_generic(candidate: &Option<String>) -> Option<String> {
    candidate
        .as_deref()
        .and_then(sanitize_descriptor)
        .filter(|s| !is_generic_os_name(s))
}

fn non_generic_manufacturer(candidate: &Option<String>) -> Option<String> {
    candidate
        .as_deref()
        .and_then(sanitize_descriptor)
        .filter(|s| {
            let lower = s.to_ascii_lowercase();
            !matches!(
                lower.as_str(),
                "(standard system devices)"
                    | "(standard keyboards)"
                    | "(standard mice and other pointing devices)"
                    | "(standard usb host controller)"
                    | "generic"
                    | "unknown"
                    | "n/a"
            )
        })
}

pub fn category_from_usage(usage_page: u16, usage: u16) -> DeviceCategory {
    match (usage_page, usage) {
        (0x01, 0x02) => DeviceCategory::Mouse,
        (0x01, 0x06) => DeviceCategory::Keyboard,
        (0x01, 0x04) => DeviceCategory::FlightStick,
        (0x01, 0x05) => DeviceCategory::Gamepad,
        (0x01, 0x08) => DeviceCategory::FlightStick,
        (0x02, 0x01..=0x03) | (0x02, 0x08) => DeviceCategory::FlightStick,
        (0x02, 0x04) => DeviceCategory::Throttle,
        (0x02, 0x05) | (0x02, 0x09) => DeviceCategory::RacingWheel,
        (0x02, 0x06) => DeviceCategory::RudderPedals,
        _ => DeviceCategory::GenericHid,
    }
}

fn category_label(cat: DeviceCategory) -> &'static str {
    match cat {
        DeviceCategory::FlightStick => "Flight Controller",
        DeviceCategory::Throttle => "Throttle",
        DeviceCategory::RudderPedals => "Rudder Pedals",
        DeviceCategory::RacingWheel => "Racing Wheel",
        DeviceCategory::Gamepad => "Gamepad",
        DeviceCategory::Mouse => "Mouse",
        DeviceCategory::Keyboard => "Keyboard",
        DeviceCategory::GenericHid => "HID Device",
        DeviceCategory::Composite => "Composite Device",
    }
}

/// Deterministic 4-layer hardware device-name resolution pipeline.
///
/// 1. `HidDescriptor` — Hardware USB/HID string descriptors (`HidD_GetProductString`).
/// 2. `BusReportedDesc` — OS bus-reported description (`DEVPKEY_Device_BusReportedDeviceDesc`).
/// 3. `VidPidDatabase` / `VendorFallback` — Curated local VID/PID database & vendor table.
/// 4. `UnknownFallback` — `Unknown HID Device (VID:XXXX PID:YYYY)`.
pub fn resolve_device_identity(meta: &RawDeviceMetadata) -> ResolvedIdentity {
    let known = lookup_vid_pid(meta.vid, meta.pid);
    let resolved_vendor = non_generic_manufacturer(&meta.hid_manufacturer)
        .or_else(|| non_generic_manufacturer(&meta.bus_manufacturer))
        .or_else(|| known.map(|k| k.manufacturer.to_string()))
        .or_else(|| lookup_vendor(meta.vid).map(str::to_string))
        .unwrap_or_else(|| "Unknown Manufacturer".to_string());

    // Layer 1: Hardware USB/HID product string descriptor
    if let Some(product) = non_generic(&meta.hid_product) {
        return ResolvedIdentity {
            product_name: product,
            manufacturer: resolved_vendor,
            name_source: NameSource::HidDescriptor,
            category_hint: known.map(|k| k.category),
        };
    }

    // Layer 2: Bus-reported device description
    if let Some(bus_desc) = non_generic(&meta.bus_reported_desc) {
        return ResolvedIdentity {
            product_name: bus_desc,
            manufacturer: resolved_vendor,
            name_source: NameSource::BusReportedDesc,
            category_hint: known.map(|k| k.category),
        };
    }

    // Layer 3a: Exact VID/PID database lookup
    if let Some(entry) = known {
        return ResolvedIdentity {
            product_name: entry.product.to_string(),
            manufacturer: entry.manufacturer.to_string(),
            name_source: NameSource::VidPidDatabase,
            category_hint: Some(entry.category),
        };
    }

    // Layer 3b: Known Vendor ID fallback
    if let Some(vendor) = lookup_vendor(meta.vid) {
        let cat = category_from_usage(meta.usage_page, meta.usage);
        return ResolvedIdentity {
            product_name: format!("{} {} (PID:{:04X})", vendor, category_label(cat), meta.pid),
            manufacturer: vendor.to_string(),
            name_source: NameSource::VendorFallback,
            category_hint: Some(cat),
        };
    }

    // Layer 4: Clean last-resort fallback (never generic OS driver names or numbered placeholders)
    ResolvedIdentity {
        product_name: format!("Unknown HID Device (VID:{:04X} PID:{:04X})", meta.vid, meta.pid),
        manufacturer: "Unknown Manufacturer".to_string(),
        name_source: NameSource::UnknownFallback,
        category_hint: None,
    }
}

fn is_valid_container_id(id: &str) -> bool {
    let trimmed = id.trim().trim_matches('{').trim_matches('}');
    !trimmed.is_empty() && trimmed != "00000000-0000-0000-0000-000000000000"
}

fn short_hash(value: &str) -> String {
    let mut h = DefaultHasher::new();
    value.hash(&mut h);
    format!("{:08X}", h.finish() as u32)
}

fn group_key_for(iface: &DiscoveredInterface) -> String {
    if iface.is_mock {
        return format!("mock:{}", iface.container_id.as_deref().unwrap_or(&iface.interface_id));
    }
    if let Some(cid) = iface.container_id.as_deref().filter(|c| is_valid_container_id(c)) {
        return format!("cid:{}:{:04X}:{:04X}", cid.to_ascii_lowercase(), iface.vid, iface.pid);
    }
    if let Some(parent) = iface.parent_instance_id.as_deref().filter(|p| !p.trim().is_empty()) {
        return format!("parent:{}", parent.to_ascii_lowercase());
    }
    format!("iface:{}", iface.interface_id)
}

fn pick_category(ifaces: &[DiscoveredInterface], hint: Option<DeviceCategory>) -> DeviceCategory {
    if let Some(h) = hint {
        return h;
    }
    // Prioritize primary input usages so a mouse with a keyboard macro sub-interface is still a Mouse.
    for iface in ifaces {
        if iface.is_primary_input {
            let cat = category_from_usage(iface.usage_page, iface.usage);
            if cat != DeviceCategory::GenericHid {
                return cat;
            }
        }
    }
    for iface in ifaces {
        let cat = category_from_usage(iface.usage_page, iface.usage);
        if cat != DeviceCategory::GenericHid {
            return cat;
        }
    }
    DeviceCategory::GenericHid
}

fn shorten_serial(serial: &str) -> String {
    let s = serial.trim();
    if s.len() > 10 {
        format!("SN …{}", &s[s.len() - 6..])
    } else {
        format!("SN {s}")
    }
}

/// Groups composite USB HID interfaces into unified `LogicalDeviceInfo` records,
/// enriches sibling naming metadata, applies custom aliases, and disambiguates identical devices.
pub fn group_composite_interfaces(
    interfaces: Vec<DiscoveredInterface>,
    aliases: &AliasStore,
) -> Vec<LogicalDeviceInfo> {
    let mut grouped: BTreeMap<String, Vec<DiscoveredInterface>> = BTreeMap::new();
    for iface in interfaces {
        grouped.entry(group_key_for(&iface)).or_default().push(iface);
    }

    let mut devices = Vec::with_capacity(grouped.len());

    for (gkey, mut group) in grouped {
        // Primary input interfaces first, ordered deterministically by usage/interface_id.
        group.sort_by(|a, b| {
            b.is_primary_input
                .cmp(&a.is_primary_input)
                .then_with(|| a.usage_page.cmp(&b.usage_page))
                .then_with(|| a.usage.cmp(&b.usage))
                .then_with(|| a.interface_id.cmp(&b.interface_id))
        });

        let primary = &group[0];
        // Enrich metadata across all sibling interfaces so MI_00 can name MI_01.
        let hid_product = group
            .iter()
            .find_map(|i| non_generic(&i.hid_product));
        let hid_manufacturer = group
            .iter()
            .find_map(|i| non_generic_manufacturer(&i.hid_manufacturer));
        let bus_reported_desc = group
            .iter()
            .find_map(|i| non_generic(&i.bus_reported_desc));
        let bus_manufacturer = group
            .iter()
            .find_map(|i| non_generic_manufacturer(&i.bus_manufacturer));
        let serial = group
            .iter()
            .find_map(|i| i.hid_serial.as_deref().and_then(sanitize_descriptor));
        let location = group
            .iter()
            .find_map(|i| i.location_info.as_deref().and_then(sanitize_descriptor));

        let identity = resolve_device_identity(&RawDeviceMetadata {
            vid: primary.vid,
            pid: primary.pid,
            hid_product,
            hid_manufacturer,
            bus_reported_desc,
            bus_manufacturer,
            usage_page: primary.usage_page,
            usage: primary.usage,
        });

        let category = pick_category(&group, identity.category_hint);
        let hardware_key = if let Some(ref sn) = serial {
            format!("{:04X}:{:04X}:{}", primary.vid, primary.pid, sn)
        } else if let Some(ref loc) = location {
            format!("{:04X}:{:04X}:LOC-{}", primary.vid, primary.pid, short_hash(loc))
        } else {
            format!("{:04X}:{:04X}:GRP-{}", primary.vid, primary.pid, short_hash(&gkey))
        };

        let custom_alias = aliases.get(&hardware_key).map(str::to_string);
        let display_name = custom_alias
            .clone()
            .unwrap_or_else(|| identity.product_name.clone());

        let iface_infos = group
            .iter()
            .map(|i| HidInterfaceInfo {
                interface_id: i.interface_id.clone(),
                device_path: i.device_path.clone(),
                usage_page: i.usage_page,
                usage: i.usage,
                usage_label: i.usage_label.clone(),
                is_primary_input: i.is_primary_input,
                input_report_bytes: i.input_report_bytes,
                button_count: i.button_count,
                axis_count: i.axis_count,
                hat_count: i.hat_count,
                raw_hid_product: i.hid_product.clone(),
                raw_bus_desc: i.bus_reported_desc.clone(),
            })
            .collect();

        let is_input_device = if primary.is_mock {
            true
        } else {
            let any_primary = group.iter().any(|i| i.is_primary_input);
            let any_standard_controls = group.iter().any(|i| {
                matches!(i.usage_page, 0x01 | 0x02 | 0x05)
                    && i.usage != 0x80
                    && (i.axis_count > 0 || i.button_count > 0 || i.hat_count > 0)
            });
            if primary.vid == 0 && primary.pid == 0 && !any_primary {
                false
            } else {
                any_primary || any_standard_controls
            }
        };

        let has_xinput = group
            .iter()
            .any(|i| i.device_path.to_ascii_uppercase().contains("IG_"));

        devices.push(LogicalDeviceInfo {
            id: format!("dev-{}", short_hash(&gkey)),
            hardware_key,
            display_name,
            resolved_name: identity.product_name,
            custom_alias,
            manufacturer: identity.manufacturer,
            name_source: identity.name_source,
            category,
            connection_type: primary.connection_type,
            vid: primary.vid,
            pid: primary.pid,
            vid_hex: format_hex4(primary.vid),
            pid_hex: format_hex4(primary.pid),
            serial,
            location,
            disambiguator: None,
            is_input_device,
            is_hidden: false,
            has_xinput,
            is_mock: primary.is_mock,
            interfaces: iface_infos,
        });
    }

    // Disambiguate identical devices sharing (vid, pid, resolved_name)
    let mut dup_buckets: HashMap<(u16, u16, String), Vec<usize>> = HashMap::new();
    for (idx, dev) in devices.iter().enumerate() {
        dup_buckets
            .entry((dev.vid, dev.pid, dev.resolved_name.clone()))
            .or_default()
            .push(idx);
    }

    for indices in dup_buckets.values() {
        if indices.len() < 2 {
            continue;
        }
        for (order, &idx) in indices.iter().enumerate() {
            let dev = &mut devices[idx];
            dev.disambiguator = if let Some(ref sn) = dev.serial {
                Some(shorten_serial(sn))
            } else if let Some(ref loc) = dev.location {
                Some(loc.clone())
            } else {
                Some(format!("Unit {}", order + 1))
            };
        }
    }

    devices.sort_by(|a, b| {
        a.is_mock
            .cmp(&b.is_mock)
            .then_with(|| category_sort_rank(a.category).cmp(&category_sort_rank(b.category)))
            .then_with(|| a.display_name.to_ascii_lowercase().cmp(&b.display_name.to_ascii_lowercase()))
    });

    devices
}

fn category_sort_rank(cat: DeviceCategory) -> u8 {
    match cat {
        DeviceCategory::FlightStick => 0,
        DeviceCategory::Throttle => 1,
        DeviceCategory::RudderPedals => 2,
        DeviceCategory::RacingWheel => 3,
        DeviceCategory::Gamepad => 4,
        DeviceCategory::Mouse => 5,
        DeviceCategory::Keyboard => 6,
        DeviceCategory::Composite => 7,
        DeviceCategory::GenericHid => 8,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[allow(clippy::too_many_arguments)]
    fn make_iface(
        id: &str,
        container: Option<&str>,
        vid: u16,
        pid: u16,
        hid_product: Option<&str>,
        bus_desc: Option<&str>,
        serial: Option<&str>,
        location: Option<&str>,
        usage_page: u16,
        usage: u16,
        primary: bool,
    ) -> DiscoveredInterface {
        DiscoveredInterface {
            interface_id: id.into(),
            device_path: format!("\\\\?\\hid#{id}"),
            container_id: container.map(str::to_string),
            parent_instance_id: None,
            vid,
            pid,
            hid_product: hid_product.map(str::to_string),
            hid_manufacturer: None,
            hid_serial: serial.map(str::to_string),
            bus_reported_desc: bus_desc.map(str::to_string),
            bus_manufacturer: None,
            location_info: location.map(str::to_string),
            usage_page,
            usage,
            usage_label: "Test".into(),
            is_primary_input: primary,
            input_report_bytes: 16,
            button_count: if primary { 32 } else { 0 },
            axis_count: if primary { 6 } else { 0 },
            hat_count: if primary { 1 } else { 0 },
            connection_type: ConnectionType::Usb,
            is_mock: false,
        }
    }

    #[test]
    fn rejects_generic_os_names() {
        for bad in [
            "",
            "   \0  ",
            "USB Input Device",
            "usb composite device",
            "HID-compliant game controller",
            "HID-compliant mouse",
            "HID-compliant vendor-defined device",
            "HID Keyboard Device",
            "Generic USB Joystick",
            "USB Device 1",
            "USB Device 42",
            "HID Device 3",
            "Game Controller 2",
            "(Standard system devices)",
            "XINPUT compatible HID device",
            "HID VHF Driver",
        ] {
            assert!(is_generic_os_name(bad), "expected generic rejection for {bad:?}");
        }

        for good in [
            "VKBsim Gunfighter Mk.IV",
            "WinWing Orion2 Throttle",
            "Logitech G Pro X Superlight 2",
            "DualSense Wireless Controller",
            "Wooting 80HE",
        ] {
            assert!(!is_generic_os_name(good), "expected valid product name for {good:?}");
        }
    }

    #[test]
    fn layer_priority_waterfall() {
        // Layer 1 wins over Layer 2 and Layer 3
        let l1 = resolve_device_identity(&RawDeviceMetadata {
            vid: 0x231D,
            pid: 0x0126,
            hid_product: Some("VKBsim Gunfighter Custom\0".into()),
            hid_manufacturer: Some("VKB".into()),
            bus_reported_desc: Some("Bus Desc Name".into()),
            bus_manufacturer: None,
            usage_page: 0x01,
            usage: 0x04,
        });
        assert_eq!(l1.name_source, NameSource::HidDescriptor);
        assert_eq!(l1.product_name, "VKBsim Gunfighter Custom");
        assert_eq!(l1.manufacturer, "VKB");

        // Generic Layer 1 falls through to Layer 2
        let l2 = resolve_device_identity(&RawDeviceMetadata {
            vid: 0x231D,
            pid: 0x0126,
            hid_product: Some("HID-compliant game controller".into()),
            hid_manufacturer: None,
            bus_reported_desc: Some("Orion2 F-15EX".into()),
            bus_manufacturer: None,
            usage_page: 0x01,
            usage: 0x04,
        });
        assert_eq!(l2.name_source, NameSource::BusReportedDesc);
        assert_eq!(l2.product_name, "Orion2 F-15EX");

        // Generic Layer 1 & Layer 2 fall through to Layer 3 VID/PID database
        let l3 = resolve_device_identity(&RawDeviceMetadata {
            vid: 0x231D,
            pid: 0x0126,
            hid_product: Some("USB Input Device".into()),
            hid_manufacturer: None,
            bus_reported_desc: Some("USB Device 1".into()),
            bus_manufacturer: None,
            usage_page: 0x01,
            usage: 0x04,
        });
        assert_eq!(l3.name_source, NameSource::VidPidDatabase);
        assert_eq!(l3.product_name, "VKBsim Gunfighter Mk.III/IV");
        assert_eq!(l3.manufacturer, "VKBsim");

        // Known VID, unknown PID -> VendorFallback
        let vfb = resolve_device_identity(&RawDeviceMetadata {
            vid: 0x3344,
            pid: 0x9999,
            hid_product: Some("HID-compliant game controller".into()),
            hid_manufacturer: None,
            bus_reported_desc: None,
            bus_manufacturer: None,
            usage_page: 0x01,
            usage: 0x04,
        });
        assert_eq!(vfb.name_source, NameSource::VendorFallback);
        assert_eq!(vfb.product_name, "Virpil Controls Flight Controller (PID:9999)");

        // Completely unknown VID/PID -> UnknownFallback
        let unk = resolve_device_identity(&RawDeviceMetadata {
            vid: 0xDEAD,
            pid: 0xBEEF,
            hid_product: Some("USB Input Device".into()),
            hid_manufacturer: None,
            bus_reported_desc: Some("HID-compliant device".into()),
            bus_manufacturer: None,
            usage_page: 0xFF00,
            usage: 0x01,
        });
        assert_eq!(unk.name_source, NameSource::UnknownFallback);
        assert_eq!(unk.product_name, "Unknown HID Device (VID:DEAD PID:BEEF)");
    }

    #[test]
    fn composite_grouping_enriches_and_disambiguates_identical_devices() {
        let aliases = AliasStore::in_memory_empty();
        let ifaces = vec![
            // Device 1: composite with vendor interface carrying the real product string
            make_iface(
                "d1_mi00",
                Some("{11111111-1111-1111-1111-111111111111}"),
                0x231D,
                0x0200,
                Some("HID-compliant game controller"),
                None,
                Some("SN-LEFT-001"),
                Some("Port_#0001.Hub_#0002"),
                0x01,
                0x04,
                true,
            ),
            make_iface(
                "d1_mi01",
                Some("{11111111-1111-1111-1111-111111111111}"),
                0x231D,
                0x0200,
                Some("VKBsim Gladiator NXT EVO"),
                None,
                Some("SN-LEFT-001"),
                Some("Port_#0001.Hub_#0002"),
                0xFF00,
                0x01,
                false,
            ),
            // Device 2: identical VID/PID, different container & serial
            make_iface(
                "d2_mi00",
                Some("{22222222-2222-2222-2222-222222222222}"),
                0x231D,
                0x0200,
                Some("VKBsim Gladiator NXT EVO"),
                None,
                Some("SN-RIGHT-002"),
                Some("Port_#0002.Hub_#0002"),
                0x01,
                0x04,
                true,
            ),
        ];

        let devs = group_composite_interfaces(ifaces, &aliases);
        assert_eq!(devs.len(), 2);
        assert_eq!(devs[0].interfaces.len() + devs[1].interfaces.len(), 3);
        assert_eq!(devs[0].resolved_name, "VKBsim Gladiator NXT EVO");
        assert_eq!(devs[1].resolved_name, "VKBsim Gladiator NXT EVO");
        assert_ne!(devs[0].disambiguator, devs[1].disambiguator);
        assert!(devs[0].disambiguator.is_some());
        assert!(devs[1].disambiguator.is_some());
    }

    #[test]
    fn classifies_system_hid_vs_real_input_devices() {
        let aliases = AliasStore::in_memory_empty();
        let ifaces = vec![
            // Real HOTAS joystick
            make_iface(
                "hotas_0",
                Some("{aaaa1111-1111-1111-1111-111111111111}"),
                0x044F,
                0x0404,
                Some("Throttle - HOTAS Warthog"),
                None,
                None,
                None,
                0x01,
                0x04,
                true,
            ),
            // Corsair PSU vendor telemetry
            make_iface(
                "psu_0",
                Some("{bbbb2222-2222-2222-2222-222222222222}"),
                0x1B1C,
                0x1C1E,
                Some("HX1000i Power Supply"),
                None,
                None,
                None,
                0xFF00,
                0x01,
                false,
            ),
            // MSI Mystic Light RGB controller
            make_iface(
                "rgb_0",
                Some("{cccc3333-3333-3333-3333-333333333333}"),
                0x1462,
                0x7D89,
                Some("MYSTIC LIGHT"),
                None,
                None,
                None,
                0x00FF,
                0x01,
                false,
            ),
            // Ghost 0000:0000 virtual device
            make_iface(
                "ghost_0",
                Some("{dddd4444-4444-4444-4444-444444444444}"),
                0x0000,
                0x0000,
                None,
                None,
                None,
                None,
                0x000C,
                0x01,
                false,
            ),
        ];

        let devs = group_composite_interfaces(ifaces, &aliases);
        let hotas = devs.iter().find(|d| d.vid == 0x044F).unwrap();
        let psu = devs.iter().find(|d| d.vid == 0x1B1C).unwrap();
        let rgb = devs.iter().find(|d| d.vid == 0x1462).unwrap();
        let ghost = devs.iter().find(|d| d.vid == 0x0000).unwrap();

        assert!(hotas.is_input_device);
        assert!(!psu.is_input_device);
        assert!(!rgb.is_input_device);
        assert!(!ghost.is_input_device);
    }
}
