use windows::Win32::Devices::HumanInterfaceDevice::{
    HidP_GetButtonCaps, HidP_GetCaps, HidP_GetUsageValue, HidP_GetUsages, HidP_GetValueCaps,
    HidP_Input, HIDP_BUTTON_CAPS, HIDP_CAPS, HIDP_STATUS_SUCCESS, HIDP_VALUE_CAPS,
    PHIDP_PREPARSED_DATA,
};

use crate::telemetry::axis::decode_hid_value;
use crate::telemetry::{AxisReading, HatReading, MAX_BUTTONS};

#[derive(Debug, Clone)]
pub struct ButtonMapping {
    pub usage_page: u16,
    pub usage_min: u16,
    pub usage_max: u16,
    pub base_index_1based: u16,
}

#[derive(Debug, Clone)]
pub struct ValueMapping {
    pub id: u32,
    pub name: String,
    pub usage_page: u16,
    pub usage: u16,
    pub logical_min: i32,
    pub logical_max: i32,
    pub bit_size: u16,
    pub is_hat: bool,
    pub bipolar: bool,
}

#[derive(Debug, Clone)]
pub struct ParsedHidCaps {
    pub preparsed: Vec<u8>,
    pub caps: HIDP_CAPS,
    pub button_mappings: Vec<ButtonMapping>,
    pub button_count: usize,
    pub value_mappings: Vec<ValueMapping>,
    pub axis_count: usize,
    pub hat_count: usize,
}

#[derive(Debug, Default)]
pub struct ParsedHidReport {
    pub axes: Vec<AxisReading>,
    pub buttons: Vec<u16>,
    pub hats: Vec<HatReading>,
}

pub fn hid_usage_label(usage_page: u16, usage: u16) -> String {
    match (usage_page, usage) {
        (0x01, 0x01) => "Pointer".into(),
        (0x01, 0x02) => "Mouse".into(),
        (0x01, 0x04) => "Joystick".into(),
        (0x01, 0x05) => "Gamepad".into(),
        (0x01, 0x06) => "Keyboard".into(),
        (0x01, 0x07) => "Keypad".into(),
        (0x01, 0x08) => "Multi-Axis Controller".into(),
        (0x01, 0x80) => "System Control".into(),
        (0x02, 0x01) => "Flight Simulation".into(),
        (0x02, 0x04) => "Flight Throttle".into(),
        (0x02, 0x05) => "Racing Wheel".into(),
        (0x02, 0x06) => "Rudder / Sim Pedals".into(),
        (0x02, 0x08) => "Flight Yoke".into(),
        (0x0C, 0x01) => "Consumer Control".into(),
        (0x0D, _) => "Digitizer".into(),
        (0xFF00..=0xFFFF, _) => format!("Vendor-Defined (0x{usage_page:04X}:0x{usage:02X})"),
        _ => format!("HID (0x{usage_page:04X}:0x{usage:02X})"),
    }
}

/// Returns true only for standard HID axis/hat usages (excludes vendor pages like `0x00FF` and `0xFF00..=0xFFFF`).
pub fn is_standard_axis_usage(usage_page: u16, usage: u16) -> bool {
    match usage_page {
        0x01 => (0x30..=0x39).contains(&usage), // X, Y, Z, Rx, Ry, Rz, Slider, Dial, Wheel, Hat Switch
        0x02 => true,                           // Simulation Controls (Throttle, Rudder, Brake, etc.)
        0x05 => true,                           // Game Controls
        _ => false,
    }
}

pub fn axis_name_for_usage(usage_page: u16, usage: u16) -> (String, bool) {
    match (usage_page, usage) {
        (0x01, 0x30) => ("X".into(), true),
        (0x01, 0x31) => ("Y".into(), true),
        (0x01, 0x32) => ("Z".into(), true),
        (0x01, 0x33) => ("Rx".into(), true),
        (0x01, 0x34) => ("Ry".into(), true),
        (0x01, 0x35) => ("Rz".into(), true),
        (0x01, 0x36) => ("Slider".into(), false),
        (0x01, 0x37) => ("Dial".into(), false),
        (0x01, 0x38) => ("Wheel".into(), true),
        (0x02, 0xBA) => ("Rudder".into(), true),
        (0x02, 0xBB) => ("Throttle".into(), false),
        (0x02, 0xC4) => ("Accelerator".into(), false),
        (0x02, 0xC5) => ("Brake".into(), false),
        (0x02, 0xC6) => ("Clutch".into(), false),
        (0x02, 0xC8) => ("Steering".into(), true),
        _ => (format!("Axis {usage_page:02X}:{usage:02X}"), false),
    }
}

/// Decodes an 8-way HID POV hat value to degrees (0, 45, ..., 315) or `None` for centered.
pub fn decode_hat_angle(raw: i32, logical_min: i32, logical_max: i32) -> Option<u16> {
    if raw < logical_min || raw > logical_max {
        return None;
    }
    let span = logical_max - logical_min + 1;
    let offset = raw - logical_min;
    match span {
        8 => Some((offset as u16) * 45),
        4 => Some((offset as u16) * 90),
        _ => None,
    }
}

impl ParsedHidCaps {
    /// Builds cached button/axis/hat mappings from raw Win32 `RIDI_PREPARSEDDATA`.
    pub fn from_preparsed(preparsed: Vec<u8>) -> Option<Self> {
        if preparsed.is_empty() {
            return None;
        }
        unsafe {
            let pp = PHIDP_PREPARSED_DATA(preparsed.as_ptr() as isize);
            let mut caps = HIDP_CAPS::default();
            if HidP_GetCaps(pp, &mut caps) != HIDP_STATUS_SUCCESS {
                return None;
            }

            let mut button_mappings = Vec::new();
            let mut next_btn: u16 = 1;
            let btn_cap_count = caps.NumberInputButtonCaps as usize;
            if btn_cap_count > 0 {
                let mut len = btn_cap_count as u16;
                let mut btn_caps = vec![HIDP_BUTTON_CAPS::default(); btn_cap_count];
                if HidP_GetButtonCaps(HidP_Input, btn_caps.as_mut_ptr(), &mut len, pp)
                    == HIDP_STATUS_SUCCESS
                {
                    for bc in btn_caps.iter().take(len as usize) {
                        // Only map genuine HID Button Page (0x09) usages; skip Consumer/Keyboard/Vendor pages.
                        if bc.UsagePage != 0x09 {
                            continue;
                        }
                        let (umin, umax) = if bc.IsRange.as_bool() {
                            (bc.Anonymous.Range.UsageMin, bc.Anonymous.Range.UsageMax)
                        } else {
                            let u = bc.Anonymous.NotRange.Usage;
                            (u, u)
                        };
                        if umax >= umin && next_btn <= MAX_BUTTONS as u16 {
                            let count = (umax - umin + 1).min((MAX_BUTTONS as u16) - next_btn + 1);
                            button_mappings.push(ButtonMapping {
                                usage_page: bc.UsagePage,
                                usage_min: umin,
                                usage_max: umin + count - 1,
                                base_index_1based: next_btn,
                            });
                            next_btn = next_btn.saturating_add(count);
                        }
                    }
                }
            }
            let button_count = (next_btn - 1) as usize;

            let mut value_mappings = Vec::new();
            let mut axis_count = 0usize;
            let mut hat_count = 0usize;
            let val_cap_count = caps.NumberInputValueCaps as usize;
            if val_cap_count > 0 {
                let mut len = val_cap_count as u16;
                let mut val_caps = vec![HIDP_VALUE_CAPS::default(); val_cap_count];
                if HidP_GetValueCaps(HidP_Input, val_caps.as_mut_ptr(), &mut len, pp)
                    == HIDP_STATUS_SUCCESS
                {
                    for vc in val_caps.iter().take(len as usize) {
                        let (umin, umax) = if vc.IsRange.as_bool() {
                            (vc.Anonymous.Range.UsageMin, vc.Anonymous.Range.UsageMax)
                        } else {
                            let u = vc.Anonymous.NotRange.Usage;
                            (u, u)
                        };
                        for usage in umin..=umax {
                            if !is_standard_axis_usage(vc.UsagePage, usage) {
                                continue;
                            }
                            let is_hat = vc.UsagePage == 0x01 && usage == 0x39;
                            let id = ((vc.UsagePage as u32) << 16)
                                | (usage as u32)
                                | ((value_mappings.len() as u32) << 24);
                            if is_hat {
                                hat_count += 1;
                                value_mappings.push(ValueMapping {
                                    id: hat_count as u32,
                                    name: format!("POV Hat {hat_count}"),
                                    usage_page: vc.UsagePage,
                                    usage,
                                    logical_min: vc.LogicalMin,
                                    logical_max: vc.LogicalMax,
                                    bit_size: vc.BitSize,
                                    is_hat: true,
                                    bipolar: false,
                                });
                            } else {
                                axis_count += 1;
                                let (name, default_bipolar) =
                                    axis_name_for_usage(vc.UsagePage, usage);
                                let bipolar = default_bipolar || vc.LogicalMin < 0;
                                value_mappings.push(ValueMapping {
                                    id,
                                    name,
                                    usage_page: vc.UsagePage,
                                    usage,
                                    logical_min: vc.LogicalMin,
                                    logical_max: vc.LogicalMax,
                                    bit_size: vc.BitSize,
                                    is_hat: false,
                                    bipolar,
                                });
                            }
                        }
                    }
                }
            }

            Some(Self {
                preparsed,
                caps,
                button_mappings,
                button_count,
                value_mappings,
                axis_count,
                hat_count,
            })
        }
    }

    pub fn parse_report(&self, report: &[u8]) -> ParsedHidReport {
        let mut parsed = ParsedHidReport::default();
        if report.is_empty() {
            return parsed;
        }
        unsafe {
            let pp = PHIDP_PREPARSED_DATA(self.preparsed.as_ptr() as isize);

            // Buttons (supports up to 256 buttons across multiple button caps)
            let mut report_buf = report.to_vec();
            let mut usage_buf = [0u16; MAX_BUTTONS];
            for bm in &self.button_mappings {
                let mut usage_len = usage_buf.len() as u32;
                let status = HidP_GetUsages(
                    HidP_Input,
                    bm.usage_page,
                    0,
                    usage_buf.as_mut_ptr(),
                    &mut usage_len,
                    pp,
                    &mut report_buf,
                );
                if status == HIDP_STATUS_SUCCESS {
                    for &u in usage_buf.iter().take(usage_len as usize) {
                        if u >= bm.usage_min && u <= bm.usage_max {
                            let idx = bm.base_index_1based + (u - bm.usage_min);
                            parsed.buttons.push(idx);
                        }
                    }
                }
            }

            // Axes and POV Hats
            for vm in &self.value_mappings {
                let mut raw_u32: u32 = 0;
                let status = HidP_GetUsageValue(
                    HidP_Input,
                    vm.usage_page,
                    0,
                    vm.usage,
                    &mut raw_u32,
                    pp,
                    &report_buf,
                );
                if status == HIDP_STATUS_SUCCESS {
                    let raw = decode_hid_value(raw_u32, vm.bit_size, vm.logical_min);
                    if vm.is_hat {
                        parsed.hats.push(HatReading {
                            id: vm.id,
                            name: vm.name.clone(),
                            raw,
                            angle_deg: decode_hat_angle(raw, vm.logical_min, vm.logical_max),
                        });
                    } else {
                        parsed.axes.push(AxisReading {
                            id: vm.id,
                            name: vm.name.clone(),
                            usage_page: vm.usage_page,
                            usage: vm.usage,
                            raw,
                            logical_min: vm.logical_min,
                            logical_max: vm.logical_max,
                            bipolar: vm.bipolar,
                        });
                    }
                }
            }
        }
        parsed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_8way_and_4way_pov_hats() {
        assert_eq!(decode_hat_angle(0, 0, 7), Some(0));
        assert_eq!(decode_hat_angle(2, 0, 7), Some(90));
        assert_eq!(decode_hat_angle(7, 0, 7), Some(315));
        assert_eq!(decode_hat_angle(8, 0, 7), None);
        assert_eq!(decode_hat_angle(-1, 0, 7), None);

        assert_eq!(decode_hat_angle(1, 1, 8), Some(0));
        assert_eq!(decode_hat_angle(5, 1, 8), Some(180));
        assert_eq!(decode_hat_angle(0, 1, 8), None);

        assert_eq!(decode_hat_angle(0, 0, 3), Some(0));
        assert_eq!(decode_hat_angle(3, 0, 3), Some(270));
    }

    #[test]
    fn maps_hid_axis_usage_names() {
        assert_eq!(axis_name_for_usage(0x01, 0x30), ("X".into(), true));
        assert_eq!(axis_name_for_usage(0x01, 0x36), ("Slider".into(), false));
        assert_eq!(axis_name_for_usage(0x02, 0xBA), ("Rudder".into(), true));
        assert_eq!(axis_name_for_usage(0x02, 0xBB), ("Throttle".into(), false));
    }

    #[test]
    fn filters_vendor_and_page_00ff_axes() {
        assert!(!is_standard_axis_usage(0x00FF, 0x01));
        assert!(!is_standard_axis_usage(0x00FF, 0x05));
        assert!(!is_standard_axis_usage(0xFF00, 0x01));
        assert!(!is_standard_axis_usage(0x000C, 0x01));
        assert!(is_standard_axis_usage(0x01, 0x30));
        assert!(is_standard_axis_usage(0x01, 0x36));
        assert!(is_standard_axis_usage(0x01, 0x39));
        assert!(is_standard_axis_usage(0x02, 0xBB));
    }
}
