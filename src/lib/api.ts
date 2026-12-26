import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type {
  CaptureOptions,
  ExportFormat,
  ExportResult,
  LogicalDeviceInfo,
  ResetScope,
  TelemetryFrame,
} from "./types";

function isTauriRuntime(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

export async function getDeviceInventory(): Promise<LogicalDeviceInfo[]> {
  if (!isTauriRuntime()) return [];
  return invoke<LogicalDeviceInfo[]>("get_device_inventory");
}

export async function selectDevice(deviceId: string | null): Promise<void> {
  if (!isTauriRuntime()) return;
  await invoke("select_device", { deviceId });
}

export async function setDeviceAlias(
  hardwareKey: string,
  alias: string | null,
): Promise<LogicalDeviceInfo[]> {
  if (!isTauriRuntime()) return [];
  return invoke<LogicalDeviceInfo[]>("set_device_alias", {
    hardwareKey,
    alias,
  });
}

export async function setDeviceHidden(
  hardwareKey: string,
  hidden: boolean,
): Promise<LogicalDeviceInfo[]> {
  if (!isTauriRuntime()) return [];
  return invoke<LogicalDeviceInfo[]>("set_device_hidden", {
    hardwareKey,
    hidden,
  });
}

export async function getCaptureOptions(): Promise<CaptureOptions> {
  if (!isTauriRuntime()) {
    return {
      backgroundMouseKeyboard: true,
      rawLogEnabled: false,
      mockModeEnabled: false,
      overviewMode: false,
    };
  }
  return invoke<CaptureOptions>("get_capture_options");
}

export async function setBounceThresholdMs(
  deviceId: string,
  thresholdMs: number,
): Promise<void> {
  if (!isTauriRuntime()) return;
  await invoke("set_bounce_threshold_ms", { deviceId, thresholdMs });
}

export async function setXInputRumble(
  deviceId: string,
  leftPct: number,
  rightPct: number,
): Promise<void> {
  if (!isTauriRuntime()) return;
  await invoke("set_xinput_rumble", { deviceId, leftPct, rightPct });
}

export async function exportDiagnosticReport(
  deviceId: string,
  format: ExportFormat,
): Promise<ExportResult | null> {
  if (!isTauriRuntime()) return null;
  return invoke<ExportResult>("export_diagnostic_report", { deviceId, format });
}

export async function setCaptureOptions(opts: CaptureOptions): Promise<void> {
  if (!isTauriRuntime()) return;
  await invoke("set_capture_options", { opts });
}

export async function resetDeviceDiagnostics(
  deviceId: string,
  scope: ResetScope,
): Promise<void> {
  if (!isTauriRuntime()) return;
  await invoke("reset_device_diagnostics", { deviceId, scope });
}

export async function setCircularityAxes(
  deviceId: string,
  xAxisId: number,
  yAxisId: number,
): Promise<void> {
  if (!isTauriRuntime()) return;
  await invoke("set_circularity_axes", { deviceId, xAxisId, yAxisId });
}

export async function listenInventoryChanged(
  handler: (devices: LogicalDeviceInfo[]) => void,
): Promise<UnlistenFn> {
  if (!isTauriRuntime()) return () => {};
  return listen<LogicalDeviceInfo[]>("device-inventory-changed", (e) => {
    handler(e.payload);
  });
}

export async function listenTelemetryFrame(
  handler: (frame: TelemetryFrame) => void,
): Promise<UnlistenFn> {
  if (!isTauriRuntime()) return () => {};
  return listen<TelemetryFrame>("telemetry-frame", (e) => {
    handler(e.payload);
  });
}
