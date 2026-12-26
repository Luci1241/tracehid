export type DeviceCategory =
  | "flightStick"
  | "throttle"
  | "rudderPedals"
  | "racingWheel"
  | "gamepad"
  | "mouse"
  | "keyboard"
  | "genericHid"
  | "composite";

export type ConnectionType = "usb" | "bluetooth" | "wirelessDongle" | "virtual" | "unknown";

export type NameSource =
  | "hidDescriptor"
  | "busReportedDesc"
  | "vidPidDatabase"
  | "vendorFallback"
  | "unknownFallback";

export interface HidInterfaceInfo {
  interfaceId: string;
  devicePath: string;
  usagePage: number;
  usage: number;
  usageLabel: string;
  isPrimaryInput: boolean;
  inputReportBytes: number;
  buttonCount: number;
  axisCount: number;
  hatCount: number;
  rawHidProduct: string | null;
  rawBusDesc: string | null;
}

export interface LogicalDeviceInfo {
  id: string;
  hardwareKey: string;
  displayName: string;
  resolvedName: string;
  customAlias: string | null;
  manufacturer: string;
  nameSource: NameSource;
  category: DeviceCategory;
  connectionType: ConnectionType;
  vid: number;
  pid: number;
  vidHex: string;
  pidHex: string;
  serial: string | null;
  location: string | null;
  disambiguator: string | null;
  isInputDevice: boolean;
  isHidden: boolean;
  hasXinput: boolean;
  isMock: boolean;
  interfaces: HidInterfaceInfo[];
}

export interface AxisState {
  id: number;
  name: string;
  usagePage: number;
  usage: number;
  raw: number;
  logicalMin: number;
  logicalMax: number;
  observedMin: number;
  observedMax: number;
  normalized: number;
  bipolar: boolean;
}

export interface HatState {
  id: number;
  name: string;
  raw: number;
  angleDeg: number | null;
}

export interface PollingSample {
  tMs: number;
  hz: number;
  intervalUs: number;
}

export interface PollingStats {
  rateHz: number;
  intervalMinUs: number;
  intervalAvgUs: number;
  intervalP99Us: number;
  intervalMaxUs: number;
  jitterUs: number;
  totalPackets: number;
  history: PollingSample[];
}

export interface CircularityStats {
  xAxisId: number;
  yAxisId: number;
  x: number;
  y: number;
  avgErrorPct: number;
  centerDriftX: number;
  centerDriftY: number;
  sectorRadii: number[];
  populatedSectors: number;
}

export interface MouseState {
  dx: number;
  dy: number;
  totalDx: number;
  totalDy: number;
  wheelV: number;
  wheelH: number;
  buttonsMask: number;
  velocityPxS: number;
}

export interface KeyEntry {
  vkey: number;
  scancode: number;
  label: string;
  pressedAtUs: number;
}

export interface KeyboardState {
  activeKeys: KeyEntry[];
  rolloverCount: number;
  maxRolloverSeen: number;
  lastKeyLabel: string | null;
  lastIntervalUs: number;
}

export interface RawPacketEntry {
  seq: number;
  timestampUs: number;
  deltaUs: number;
  interfaceLabel: string;
  len: number;
  hex: string;
}

export interface BounceButtonStats {
  button: number;
  pressCount: number;
  doubleClickFaults: number;
  shortestGapUs: number | null;
  shortestHoldUs: number | null;
}

export interface BounceEvent {
  button: number;
  gapUs: number;
  holdUs: number;
  isFault: boolean;
  timestampUs: number;
}

export interface DeadzoneAxisStats {
  axisId: number;
  name: string;
  restingCenter: number;
  noiseBandPct: number;
  returnErrorMaxPct: number;
  deflectionCycles: number;
}

export interface DeviceLabStats {
  bounceThresholdMs: number;
  bounceButtons: BounceButtonStats[];
  bounceEvents: BounceEvent[];
  deadzoneAxes: DeadzoneAxisStats[];
  keyShortestHoldUs: number | null;
  keyEstScanHz: number | null;
  keySeenVkeys: number[];
  keyTotalStrokes: number;
}

export interface DeviceSnapshot {
  deviceId: string;
  timestampUs: number;
  axes: AxisState[];
  buttonCount: number;
  buttonsPressed: number[];
  buttonsLatched: number[];
  buttonPressCounts: number[];
  hats: HatState[];
  polling: PollingStats;
  circularity: CircularityStats | null;
  mouse: MouseState | null;
  keyboard: KeyboardState | null;
  labs: DeviceLabStats;
  rawPackets: RawPacketEntry[];
}

export interface OverviewAxisMini {
  name: string;
  normalized: number;
  bipolar: boolean;
}

export interface OverviewDeviceCard {
  deviceId: string;
  active: boolean;
  pollingHz: number;
  axes: OverviewAxisMini[];
  buttonsPressed: number[];
  hats: HatState[];
  activeKeys: string[];
  mouseVelocityPxS: number | null;
  totalPackets: number;
}

export interface DeviceActivitySummary {
  deviceId: string;
  active: boolean;
  pollingHz: number;
  lastEventAgeMs: number;
}

export interface TelemetryFrame {
  frameSeq: number;
  activities: DeviceActivitySummary[];
  selectedSnapshot: DeviceSnapshot | null;
  overviewCards: OverviewDeviceCard[];
}

export interface CaptureOptions {
  backgroundMouseKeyboard: boolean;
  rawLogEnabled: boolean;
  mockModeEnabled: boolean;
  overviewMode: boolean;
}

export type ResetScope =
  | "all"
  | "circularity"
  | "polling"
  | "latchedButtons"
  | "observedAxes"
  | "labs"
  | "rawLog";

export type ExportFormat = "json" | "csv";

export interface ExportResult {
  path: string;
  bytes: number;
}
