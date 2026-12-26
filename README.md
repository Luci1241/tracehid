# TraceHID

Universal high-frequency desktop input testing and HID diagnostics application built with **Rust**, **Tauri v2**, and **Svelte 5 + TypeScript + Canvas 2D**.

Supports mice (1000–8000 Hz), keyboards, gamepads, HOTAS flight sticks, dual throttles, rudder pedals, racing wheels, button boxes (64–128+ buttons), and generic USB HID devices.

## Key Features

- **Native OS Capture (Windows Raw Input + HID + CfgMgr32 + XInput)** on a dedicated high-priority thread with monotonic microsecond (`QueryPerformanceCounter`) timestamps and live hot-plugging.
- **Zero Per-Packet IPC**: All high-frequency packets stay inside Rust; the UI receives a single coalesced snapshot frame at ~60 Hz.
- **4-Layer Hardware Device Naming**: Hardware HID string descriptors → Bus-reported descriptions (`DEVPKEY_Device_BusReportedDeviceDesc`) → Curated VID/PID database (VKB, Virpil, WinWing, Thrustmaster, Fanatec, Moza, Logitech G, Razer, Wooting, Sony, Microsoft, etc.) → `Unknown HID Device (VID:XXXX PID:YYYY)`. Generic OS strings are never shown as primary names.
- **Composite USB Grouping & Persistent Aliases**: Multi-interface devices collapse into one sidebar entry with a collapsible **Interfaces & Naming Provenance** drawer, plus serial/location disambiguation for identical dual devices.
- **Smart Focus-Aware Capture**: Controllers/HOTAS/wheels capture in the background; Mouse & Keyboard default to focused-only with an explicit background capture toggle.
- **Precision Diagnostics UI**: Axes/sliders with raw + normalised values and observed min/max markers, 2D XY circularity & drift plot (72 sectors), live polling rate (Hz) & µs jitter oscilloscope, live pressed buttons + session history, 8-way POV hat compass, mouse/keyboard telemetry, and collapsible raw HID packet log.
- **Phase 2 Labs & Overview**: Simultaneous **Multi-Device Overview Grid**, **Switch Debounce & Double-Click Fault Lab**, **Interactive Keyboard NKRO & Scan-Rate Lab**, **Axis Deadzone & Center-Return Repeatability Lab**, **XInput Rumble Tester** (with 5 s auto-stop safety), persistent **Hide/Unhide** devices, and one-click **JSON/CSV report export**.
- **Strict Mock Isolation**: Includes an explicit **Demo Devices** toggle (default `OFF`) for inspecting high-frequency diagnostics without hardware attached.

## Development & Verification

```powershell
npm install

# Rust backend
cargo test --manifest-path src-tauri/Cargo.toml
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
cargo build --manifest-path src-tauri/Cargo.toml --release

# Frontend
npm run check
npm run test
npm run build

# Run desktop app
npm run tauri dev
```

See [AGENTS.md](AGENTS.md) for architecture invariants and the IPC contract.
