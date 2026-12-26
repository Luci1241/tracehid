import type { DeviceCategory, NameSource } from "./types";

export function formatHz(hz: number): string {
  if (!Number.isFinite(hz) || hz <= 0.1) return "0 Hz";
  if (hz >= 1000) return `${Math.round(hz)} Hz`;
  if (hz >= 100) return `${hz.toFixed(0)} Hz`;
  return `${hz.toFixed(1)} Hz`;
}

export function formatUs(us: number): string {
  if (!Number.isFinite(us) || us <= 0) return "—";
  if (us >= 1000) return `${(us / 1000).toFixed(2)} ms`;
  return `${Math.round(us)} µs`;
}

export function formatAxisPct(normalized: number, bipolar: boolean): string {
  if (bipolar) {
    const pct = normalized * 100;
    const sign = pct > 0.05 ? "+" : "";
    return `${sign}${pct.toFixed(1)}%`;
  }
  return `${(normalized * 100).toFixed(1)}%`;
}

export function axisMarkerPercent(value: number, min: number, max: number): number {
  if (max <= min) return 0;
  return Math.max(0, Math.min(100, ((value - min) / (max - min)) * 100));
}

export function circularityRating(errorPct: number): "good" | "warn" | "bad" {
  if (errorPct <= 3.5) return "good";
  if (errorPct <= 9.0) return "warn";
  return "bad";
}

export function categoryLabel(category: DeviceCategory): string {
  switch (category) {
    case "flightStick":
      return "Flight Stick";
    case "throttle":
      return "Throttle";
    case "rudderPedals":
      return "Rudder Pedals";
    case "racingWheel":
      return "Racing Wheel";
    case "gamepad":
      return "Gamepad";
    case "mouse":
      return "Mouse";
    case "keyboard":
      return "Keyboard";
    case "composite":
      return "Composite";
    default:
      return "HID Device";
  }
}

export function nameSourceLabel(source: NameSource): string {
  switch (source) {
    case "hidDescriptor":
      return "HID String Descriptor";
    case "busReportedDesc":
      return "Bus-Reported Desc";
    case "vidPidDatabase":
      return "VID/PID Database";
    case "vendorFallback":
      return "Vendor Fallback";
    case "unknownFallback":
      return "Unknown Fallback";
  }
}

export function hatCompassLabel(angleDeg: number | null): string {
  if (angleDeg === null) return "C";
  const dirs = ["N", "NE", "E", "SE", "S", "SW", "W", "NW"];
  const idx = Math.round(((angleDeg % 360) + 360) % 360 / 45) % 8;
  return dirs[idx];
}
