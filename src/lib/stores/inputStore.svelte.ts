import {
  exportDiagnosticReport,
  getCaptureOptions,
  getDeviceInventory,
  listenInventoryChanged,
  listenTelemetryFrame,
  resetDeviceDiagnostics,
  selectDevice as apiSelectDevice,
  setBounceThresholdMs as apiSetBounceThresholdMs,
  setCaptureOptions as apiSetCaptureOptions,
  setCircularityAxes as apiSetCircularityAxes,
  setDeviceAlias as apiSetDeviceAlias,
  setDeviceHidden as apiSetDeviceHidden,
  setXInputRumble as apiSetXInputRumble,
} from "../api";
import type {
  CaptureOptions,
  DeviceActivitySummary,
  DeviceSnapshot,
  ExportFormat,
  LogicalDeviceInfo,
  OverviewDeviceCard,
  ResetScope,
} from "../types";

export class InputStore {
  devices = $state.raw<LogicalDeviceInfo[]>([]);
  selectedDeviceId = $state<string | null>(null);
  activities = $state.raw<Map<string, DeviceActivitySummary>>(new Map());
  overviewCards = $state.raw<Map<string, OverviewDeviceCard>>(new Map());
  snapshot = $state.raw<DeviceSnapshot | null>(null);
  options = $state<CaptureOptions>({
    backgroundMouseKeyboard: true,
    rawLogEnabled: false,
    mockModeEnabled: false,
    overviewMode: false,
  });
  initialized = $state(false);
  toast = $state<string | null>(null);

  private toastTimer: ReturnType<typeof setTimeout> | null = null;
  private unlisteners: Array<() => void> = [];

  get selectedDevice(): LogicalDeviceInfo | null {
    if (!this.selectedDeviceId) return null;
    return this.devices.find((d) => d.id === this.selectedDeviceId) ?? null;
  }

  private showToast(msg: string) {
    this.toast = msg;
    if (this.toastTimer) clearTimeout(this.toastTimer);
    this.toastTimer = setTimeout(() => {
      this.toast = null;
    }, 2800);
  }

  private applyInventory(next: LogicalDeviceInfo[], announce = false) {
    const prevIds = new Set(this.devices.map((d) => d.id));
    const nextIds = new Set(next.map((d) => d.id));

    if (announce && this.initialized) {
      const added = next.filter((d) => !prevIds.has(d.id));
      const removed = this.devices.filter((d) => !nextIds.has(d.id));
      if (added.length > 0) {
        this.showToast(`Connected: ${added[0].displayName}`);
      } else if (removed.length > 0) {
        this.showToast(`Disconnected: ${removed[0].displayName}`);
      }
    }

    this.devices = next;
    const current = next.find((d) => d.id === this.selectedDeviceId);
    if (!current || current.isHidden) {
      const fallback =
        next.find((d) => d.isInputDevice && !d.isHidden)?.id ??
        next.find((d) => !d.isHidden)?.id ??
        next[0]?.id ??
        null;
      this.selectedDeviceId = fallback;
      void apiSelectDevice(fallback);
    }
  }

  async init() {
    const [inv, opts] = await Promise.all([getDeviceInventory(), getCaptureOptions()]);
    this.options = opts;
    this.applyInventory(inv, false);
    this.initialized = true;

    const u1 = await listenInventoryChanged((list) => {
      this.applyInventory(list, true);
    });
    const u2 = await listenTelemetryFrame((frame) => {
      const map = new Map<string, DeviceActivitySummary>();
      for (const a of frame.activities) {
        map.set(a.deviceId, a);
      }
      this.activities = map;
      if (frame.overviewCards.length > 0) {
        const ov = new Map<string, OverviewDeviceCard>();
        for (const card of frame.overviewCards) {
          ov.set(card.deviceId, card);
        }
        this.overviewCards = ov;
      }
      if (
        frame.selectedSnapshot &&
        frame.selectedSnapshot.deviceId === this.selectedDeviceId
      ) {
        this.snapshot = frame.selectedSnapshot;
      }
    });
    this.unlisteners.push(u1, u2);
  }

  destroy() {
    for (const u of this.unlisteners) u();
    this.unlisteners = [];
    if (this.toastTimer) clearTimeout(this.toastTimer);
  }

  async selectDevice(id: string) {
    this.selectedDeviceId = id;
    this.snapshot = null;
    await apiSelectDevice(id);
  }

  async updateAlias(hardwareKey: string, alias: string | null) {
    const updated = await apiSetDeviceAlias(hardwareKey, alias);
    this.applyInventory(updated, false);
    this.showToast(alias ? `Alias saved: ${alias}` : "Custom alias cleared");
  }

  async setHidden(hardwareKey: string, hidden: boolean) {
    const updated = await apiSetDeviceHidden(hardwareKey, hidden);
    this.applyInventory(updated, false);
    this.showToast(hidden ? "Device hidden (restore from sidebar footer)" : "Device restored");
  }

  async setBounceThreshold(thresholdMs: number) {
    if (!this.selectedDeviceId) return;
    await apiSetBounceThresholdMs(this.selectedDeviceId, thresholdMs);
  }

  async setRumble(deviceId: string, leftPct: number, rightPct: number) {
    try {
      await apiSetXInputRumble(deviceId, leftPct, rightPct);
    } catch (err) {
      this.showToast(`Rumble error: ${String(err)}`);
    }
  }

  async exportReport(format: ExportFormat) {
    if (!this.selectedDeviceId) return;
    try {
      const res = await exportDiagnosticReport(this.selectedDeviceId, format);
      if (res) {
        this.showToast(`Saved ${format.toUpperCase()} report: ${res.path}`);
      }
    } catch (err) {
      this.showToast(`Export failed: ${String(err)}`);
    }
  }

  async updateOptions(patch: Partial<CaptureOptions>) {
    const next = { ...this.options, ...patch };
    this.options = next;
    await apiSetCaptureOptions(next);
  }

  async reset(scope: ResetScope) {
    if (!this.selectedDeviceId) return;
    await resetDeviceDiagnostics(this.selectedDeviceId, scope);
  }

  async setCircularityAxes(xAxisId: number, yAxisId: number) {
    if (!this.selectedDeviceId) return;
    await apiSetCircularityAxes(this.selectedDeviceId, xAxisId, yAxisId);
  }
}
