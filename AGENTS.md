# TraceHID — Architecture & Engineering Invariants

TraceHID is a universal desktop input testing and HID diagnostics application built with a **Rust native core**, **Tauri v2 desktop shell**, and **Svelte 5 + TypeScript + HTML5 Canvas 2D** frontend.

## Hard Architecture Invariants

1. **Native OS Input Only**: Never use the browser Gamepad API or WebHID as the primary input backend. All live device enumeration and input capture runs in Rust on dedicated OS threads behind the cross-platform `InputBackend` trait.
2. **Zero Per-Packet IPC**: High-frequency OS packets (1000–8000 Hz) are processed strictly inside Rust. Never emit individual raw packets over JSON IPC. The backend publishes a single coalesced `TelemetryFrame` snapshot at ~60 Hz (containing sidebar activity summaries + detailed snapshot only for the currently selected device).
3. **No Fake Live Readings**: Simulated devices are strictly isolated to `src-tauri/src/backends/mock.rs` for automated tests and an explicit, clearly badged **Demo Devices (Mock)** UI toggle (default `OFF`).
4. **No Heavy UI Component Libraries**: Use Svelte 5 runes (`$state.raw` for high-frequency snapshots), bespoke dark-first CSS design tokens, and HTML5 Canvas 2D HiDPI visualisers.
5. **Smart Focus-Aware Capture**: Controllers, HOTAS, throttles, rudder pedals, racing wheels, and generic HID input devices capture in the background (`RIDEV_INPUTSINK`). Mouse and Keyboard default to **focused-only** (gated by foreground HWND check against the main window) unless the user explicitly toggles background capture.

## Device Name Resolution Pipeline (4 Layers)

Generic OS class strings (`USB Input Device`, `USB Composite Device`, `HID-compliant game controller`, `HID-compliant mouse`, `HID Keyboard Device`, `USB Device 1`, `Generic USB Joystick`, etc.) are explicitly rejected by `is_generic_os_name()` at every layer and must never appear as a primary device name.

Resolution order (recorded in `name_source` provenance):
1. **`HidDescriptor`**: Hardware USB/HID string descriptors (`HidD_GetProductString` / `HidD_GetManufacturerString`, opened with `dwDesiredAccess = 0` and `FILE_SHARE_READ | FILE_SHARE_WRITE` so exclusively held mice/keyboards succeed). Sibling interfaces enrich each other inside a composite group.
2. **`BusReportedDesc`**: Bus-reported description via Windows `CfgMgr32` (`DEVPKEY_Device_BusReportedDeviceDesc` / `DEVPKEY_Device_Manufacturer`), walking up `CM_Get_Parent` to the parent USB device node when needed.
3. **`VidPidDatabase` / `VendorFallback`**: Curated compiled-in VID/PID database (VKB, Virpil, WinWing, Thrustmaster, MFG, Fanatec, Moza, Heusinkveld, Logitech G, Razer, Corsair, SteelSeries, Wooting, Sony, Microsoft, Nintendo, 8BitDo, etc.). Exact `(vid, pid)` yields product + manufacturer; VID-only match yields `<Vendor> <Category> (PID:YYYY)`.
4. **`UnknownFallback`**: Last-resort clean fallback: `Unknown HID Device (VID:XXXX PID:YYYY)`.

**Composite Grouping & Disambiguation**:
- Interfaces sharing a non-null `container_id` or parent USB instance ID are merged into a single `LogicalDeviceInfo`.
- Secondary/vendor/RGB interfaces remain accessible in the **Interfaces & Naming Provenance** drawer.
- Duplicate physical devices sharing `(vid, pid, resolved_name)` receive a secondary `disambiguator` badge derived from serial number or USB location info.
- Persistent user-defined custom aliases live in `<AppConfigDir>/TraceHID/aliases.json`, keyed by stable `hardware_key`.

## Tauri v2 IPC Contract

### Commands (`invoke`)
- `get_device_inventory() -> Vec<LogicalDeviceInfo>`
- `select_device(device_id: Option<String>)`
- `set_device_alias(hardware_key: String, alias: Option<String>) -> Vec<LogicalDeviceInfo>`
- `set_device_hidden(hardware_key: String, hidden: bool) -> Vec<LogicalDeviceInfo>`
- `get_capture_options() -> CaptureOptions`
- `set_capture_options(opts: CaptureOptions)`
- `reset_device_diagnostics(device_id: String, scope: ResetScope)`
- `set_circularity_axes(device_id: String, x_axis_id: u32, y_axis_id: u32)`
- `set_bounce_threshold_ms(device_id: String, threshold_ms: u32)`
- `set_xinput_rumble(device_id: String, left_pct: u8, right_pct: u8) -> Result<(), String>`
- `export_diagnostic_report(device_id: String, format: ExportFormat) -> Result<ExportResult, String>`

### Events (`listen`)
- `device-inventory-changed` (`Vec<LogicalDeviceInfo>`): emitted on hot-plug, alias change, or mock toggle.
- `telemetry-frame` (`TelemetryFrame`): emitted at ~60 Hz when dirty (or every 250 ms heartbeat for idle Hz decay).

## Build, Lint & Test Commands

```powershell
# Rust tests, clippy, and release build
cargo test --manifest-path src-tauri/Cargo.toml
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
cargo build --manifest-path src-tauri/Cargo.toml --release

# Frontend typecheck, tests, and production bundle
npm run check
npm run test
npm run build

# Run desktop app in development
npm run tauri dev
```
