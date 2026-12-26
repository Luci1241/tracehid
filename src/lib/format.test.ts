import { describe, expect, it } from "vitest";
import {
  axisMarkerPercent,
  circularityRating,
  formatAxisPct,
  formatHz,
  formatUs,
  hatCompassLabel,
  nameSourceLabel,
} from "./format";

describe("format helpers", () => {
  it("formats polling rates cleanly", () => {
    expect(formatHz(0)).toBe("0 Hz");
    expect(formatHz(124.8)).toBe("125 Hz");
    expect(formatHz(1000.4)).toBe("1000 Hz");
    expect(formatHz(3998.2)).toBe("3998 Hz");
    expect(formatHz(8000)).toBe("8000 Hz");
  });

  it("formats microsecond intervals", () => {
    expect(formatUs(0)).toBe("—");
    expect(formatUs(125)).toBe("125 µs");
    expect(formatUs(999)).toBe("999 µs");
    expect(formatUs(1250)).toBe("1.25 ms");
  });

  it("formats axis percentages and marker positions", () => {
    expect(formatAxisPct(0.5, true)).toBe("+50.0%");
    expect(formatAxisPct(-0.25, true)).toBe("-25.0%");
    expect(formatAxisPct(0.75, false)).toBe("75.0%");
    expect(axisMarkerPercent(32768, 0, 65536)).toBeCloseTo(50, 2);
    expect(axisMarkerPercent(-10, 0, 100)).toBe(0);
    expect(axisMarkerPercent(150, 0, 100)).toBe(100);
  });

  it("rates circularity error and labels hats/sources", () => {
    expect(circularityRating(1.2)).toBe("good");
    expect(circularityRating(6.5)).toBe("warn");
    expect(circularityRating(14.0)).toBe("bad");
    expect(hatCompassLabel(null)).toBe("C");
    expect(hatCompassLabel(0)).toBe("N");
    expect(hatCompassLabel(90)).toBe("E");
    expect(hatCompassLabel(225)).toBe("SW");
    expect(nameSourceLabel("hidDescriptor")).toBe("HID String Descriptor");
  });
});
