import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type {
  CaptureOptions,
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

export async function getCaptureOptions(): Promise<CaptureOptions> {
  if (!isTauriRuntime()) {
    return {
      backgroundMouseKeyboard: false,
      rawLogEnabled: false,
      mockModeEnabled: false,
    };
  }
  return invoke<CaptureOptions>("get_capture_options");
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
