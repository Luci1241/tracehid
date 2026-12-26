use std::ffi::c_void;

use windows::core::PCWSTR;
use windows::Win32::Devices::DeviceAndDriverInstallation::{
    CM_Get_Device_Interface_PropertyW, CM_Get_DevNode_PropertyW, CM_Get_Parent,
    CM_Locate_DevNodeW, CM_LOCATE_DEVNODE_NORMAL, CONFIGRET, CR_SUCCESS,
};

type DevInst = u32;
use windows::Win32::Devices::HumanInterfaceDevice::{
    HidD_GetAttributes, HidD_GetManufacturerString, HidD_GetProductString,
    HidD_GetSerialNumberString, HIDD_ATTRIBUTES,
};
use windows::Win32::Devices::Properties::{
    DEVPKEY_Device_BusReportedDeviceDesc, DEVPKEY_Device_ContainerId, DEVPKEY_Device_InstanceId,
    DEVPKEY_Device_LocationInfo, DEVPKEY_Device_Manufacturer, DEVPROPKEY, DEVPROPTYPE,
};
use windows::Win32::Foundation::{CloseHandle, HANDLE, INVALID_HANDLE_VALUE};
use windows::Win32::Storage::FileSystem::{
    CreateFileW, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING,
};

use crate::model::ConnectionType;
use crate::naming::{is_generic_os_name, sanitize_descriptor};

#[derive(Debug, Default, Clone)]
pub struct HardwareDescriptors {
    pub vid: u16,
    pub pid: u16,
    pub hid_product: Option<String>,
    pub hid_manufacturer: Option<String>,
    pub hid_serial: Option<String>,
    pub bus_reported_desc: Option<String>,
    pub bus_manufacturer: Option<String>,
    pub container_id: Option<String>,
    pub parent_instance_id: Option<String>,
    pub location_info: Option<String>,
    pub connection_type: ConnectionType,
}

fn to_wide_null(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn wide_buf_to_string(buf: &[u16]) -> Option<String> {
    let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    if end == 0 {
        return None;
    }
    let decoded = String::from_utf16_lossy(&buf[..end]);
    sanitize_descriptor(&decoded)
}

fn parse_hex_after(text: &str, marker: &str) -> Option<u16> {
    let upper = text.to_ascii_uppercase();
    let idx = upper.find(marker)?;
    let start = idx + marker.len();
    let slice = upper.get(start..start + 4)?;
    u16::from_str_radix(slice, 16).ok()
}

pub fn parse_vid_pid_from_path(path: &str) -> (u16, u16) {
    let vid = parse_hex_after(path, "VID_")
        .or_else(|| parse_hex_after(path, "VID&0001"))
        .or_else(|| parse_hex_after(path, "VID&0002"))
        .unwrap_or(0);
    let pid = parse_hex_after(path, "PID_")
        .or_else(|| parse_hex_after(path, "PID&"))
        .unwrap_or(0);
    (vid, pid)
}

fn detect_connection_type(path: &str) -> ConnectionType {
    let upper = path.to_ascii_uppercase();
    if upper.contains("BTHENUM") || upper.contains("BTHLE") || upper.contains("{00001124-") || upper.contains("{00001812-") {
        ConnectionType::Bluetooth
    } else if upper.contains("VID_") || upper.contains("USB#") || upper.contains("HID#VID_") {
        ConnectionType::Usb
    } else {
        ConnectionType::Unknown
    }
}

unsafe fn query_devnode_string_prop(devinst: DevInst, key: &DEVPROPKEY) -> Option<String> {
    let mut prop_type = DEVPROPTYPE(0);
    let mut needed: u32 = 0;
    let _ = CM_Get_DevNode_PropertyW(devinst, key, &mut prop_type, None, &mut needed, 0);
    if needed == 0 || needed > 4096 {
        return None;
    }
    let mut buf = vec![0u8; needed as usize];
    let ret: CONFIGRET = CM_Get_DevNode_PropertyW(
        devinst,
        key,
        &mut prop_type,
        Some(buf.as_mut_ptr()),
        &mut needed,
        0,
    );
    if ret != CR_SUCCESS {
        return None;
    }
    let u16_slice = std::slice::from_raw_parts(buf.as_ptr() as *const u16, buf.len() / 2);
    wide_buf_to_string(u16_slice)
}

unsafe fn query_devnode_guid_prop(devinst: DevInst, key: &DEVPROPKEY) -> Option<String> {
    let mut prop_type = DEVPROPTYPE(0);
    let mut needed: u32 = 16;
    let mut buf = [0u8; 16];
    let ret: CONFIGRET = CM_Get_DevNode_PropertyW(
        devinst,
        key,
        &mut prop_type,
        Some(buf.as_mut_ptr()),
        &mut needed,
        0,
    );
    if ret != CR_SUCCESS || needed < 16 {
        return None;
    }
    let d1 = u32::from_le_bytes([buf[0], buf[1], buf[2], buf[3]]);
    let d2 = u16::from_le_bytes([buf[4], buf[5]]);
    let d3 = u16::from_le_bytes([buf[6], buf[7]]);
    Some(format!(
        "{{{d1:08x}-{d2:04x}-{d3:04x}-{:02x}{:02x}-{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}}}",
        buf[8], buf[9], buf[10], buf[11], buf[12], buf[13], buf[14], buf[15]
    ))
}

unsafe fn query_interface_instance_id(device_path: &str) -> Option<String> {
    let wide_path = to_wide_null(device_path);
    let mut prop_type = DEVPROPTYPE(0);
    let mut needed: u32 = 0;
    let _ = CM_Get_Device_Interface_PropertyW(
        PCWSTR(wide_path.as_ptr()),
        &DEVPKEY_Device_InstanceId,
        &mut prop_type,
        None,
        &mut needed,
        0,
    );
    if needed == 0 || needed > 4096 {
        return None;
    }
    let mut buf = vec![0u8; needed as usize];
    let ret = CM_Get_Device_Interface_PropertyW(
        PCWSTR(wide_path.as_ptr()),
        &DEVPKEY_Device_InstanceId,
        &mut prop_type,
        Some(buf.as_mut_ptr()),
        &mut needed,
        0,
    );
    if ret != CR_SUCCESS {
        return None;
    }
    let u16_slice = std::slice::from_raw_parts(buf.as_ptr() as *const u16, buf.len() / 2);
    wide_buf_to_string(u16_slice)
}

/// Queries hardware descriptors using Layer 1 (`HidD_Get*`) and Layer 2 (`CfgMgr32`).
/// Uses `dwDesiredAccess = 0` so exclusively opened devices (mice/keyboards) still succeed.
pub fn query_hardware_descriptors(device_path: &str) -> HardwareDescriptors {
    let (path_vid, path_pid) = parse_vid_pid_from_path(device_path);
    let mut desc = HardwareDescriptors {
        vid: path_vid,
        pid: path_pid,
        connection_type: detect_connection_type(device_path),
        ..Default::default()
    };

    if device_path.is_empty() {
        return desc;
    }

    unsafe {
        // Layer 1: Direct HID descriptor strings (zero access rights works on exclusively held HIDs)
        let wide_path = to_wide_null(device_path);
        let handle = CreateFileW(
            PCWSTR(wide_path.as_ptr()),
            0,
            FILE_SHARE_READ | FILE_SHARE_WRITE,
            None,
            OPEN_EXISTING,
            Default::default(),
            HANDLE::default(),
        );

        if let Ok(h) = handle {
            if h != INVALID_HANDLE_VALUE && !h.is_invalid() {
                let mut attrs = HIDD_ATTRIBUTES {
                    Size: std::mem::size_of::<HIDD_ATTRIBUTES>() as u32,
                    ..Default::default()
                };
                if HidD_GetAttributes(h, &mut attrs).as_bool() {
                    if attrs.VendorID != 0 {
                        desc.vid = attrs.VendorID;
                    }
                    if attrs.ProductID != 0 {
                        desc.pid = attrs.ProductID;
                    }
                }

                let mut buf = [0u16; 256];
                if HidD_GetProductString(
                    h,
                    buf.as_mut_ptr() as *mut c_void,
                    (buf.len() * 2) as u32,
                )
                .as_bool()
                {
                    desc.hid_product = wide_buf_to_string(&buf);
                }

                buf.fill(0);
                if HidD_GetManufacturerString(
                    h,
                    buf.as_mut_ptr() as *mut c_void,
                    (buf.len() * 2) as u32,
                )
                .as_bool()
                {
                    desc.hid_manufacturer = wide_buf_to_string(&buf);
                }

                buf.fill(0);
                if HidD_GetSerialNumberString(
                    h,
                    buf.as_mut_ptr() as *mut c_void,
                    (buf.len() * 2) as u32,
                )
                .as_bool()
                {
                    desc.hid_serial = wide_buf_to_string(&buf);
                }

                let _ = CloseHandle(h);
            }
        }

        // Layer 2: CfgMgr32 bus-reported description + container/parent USB topology
        if let Some(instance_id) = query_interface_instance_id(device_path) {
            let wide_inst = to_wide_null(&instance_id);
            let mut devinst: DevInst = 0;
            if CM_Locate_DevNodeW(&mut devinst, PCWSTR(wide_inst.as_ptr()), CM_LOCATE_DEVNODE_NORMAL)
                == CR_SUCCESS
            {
                desc.bus_reported_desc =
                    query_devnode_string_prop(devinst, &DEVPKEY_Device_BusReportedDeviceDesc);
                desc.bus_manufacturer =
                    query_devnode_string_prop(devinst, &DEVPKEY_Device_Manufacturer);
                desc.container_id =
                    query_devnode_guid_prop(devinst, &DEVPKEY_Device_ContainerId);
                desc.location_info =
                    query_devnode_string_prop(devinst, &DEVPKEY_Device_LocationInfo);

                // Walk up up to 2 parent devnodes to enrich generic child HID nodes with parent USB names.
                let mut current = devinst;
                for depth in 0..2 {
                    let mut parent: DevInst = 0;
                    if CM_Get_Parent(&mut parent, current, 0) != CR_SUCCESS || parent == 0 {
                        break;
                    }
                    if depth == 0 {
                        desc.parent_instance_id =
                            query_devnode_string_prop(parent, &DEVPKEY_Device_InstanceId);
                    }
                    let need_bus = desc
                        .bus_reported_desc
                        .as_deref()
                        .map(is_generic_os_name)
                        .unwrap_or(true);
                    if need_bus {
                        if let Some(p_bus) =
                            query_devnode_string_prop(parent, &DEVPKEY_Device_BusReportedDeviceDesc)
                        {
                            if !is_generic_os_name(&p_bus) {
                                desc.bus_reported_desc = Some(p_bus);
                            }
                        }
                    }
                    if desc.location_info.is_none() {
                        desc.location_info =
                            query_devnode_string_prop(parent, &DEVPKEY_Device_LocationInfo);
                    }
                    if desc.container_id.is_none() {
                        desc.container_id =
                            query_devnode_guid_prop(parent, &DEVPKEY_Device_ContainerId);
                    }
                    current = parent;
                }
            }
        }
    }

    desc
}
