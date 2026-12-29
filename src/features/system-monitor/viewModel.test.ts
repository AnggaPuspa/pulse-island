import { describe, expect, it } from "vitest";
import { defaultSettings } from "../settings/logic/settings-types";
import { emptyMonitorSnapshot } from "./types";
import {
  batteryStatusTone,
  computeMonitorNeeds,
  formatCompactMonitor,
  formatRate,
} from "./viewModel";

describe("system-monitor viewModel", () => {
  it("disables all needs when module is off or view is none", () => {
    const settings = defaultSettings();
    const closed = computeMonitorNeeds("none", settings, true);
    expect(Object.values(closed).every((v) => !v)).toBe(true);

    const disabled = { ...settings, modules: { ...settings.modules, monitor: false } };
    const offPanel = computeMonitorNeeds("panel", disabled, true);
    expect(Object.values(offPanel).every((v) => !v)).toBe(true);
  });

  it("enables processes only when panel is open and drawer expanded", () => {
    const settings = defaultSettings();
    expect(computeMonitorNeeds("panel", settings, false).processes).toBe(false);
    expect(computeMonitorNeeds("panel", settings, true).processes).toBe(true);
    expect(computeMonitorNeeds("panel", settings, true).temps).toBe(false);
  });

  it("applies battery warning and error thresholds only when discharging", () => {
    expect(batteryStatusTone({ percent: 14, charging: false })).toBe("error");
    expect(batteryStatusTone({ percent: 24, charging: false })).toBe("warning");
    expect(batteryStatusTone({ percent: 25, charging: false })).toBe("normal");
    expect(batteryStatusTone({ percent: 10, charging: true })).toBe("normal");
  });

  it("formats compact summary and throughput cleanly", () => {
    expect(formatRate(1258291, true)).toBe("1.2M");
    expect(formatRate(512000, true)).toBe("500K");
    const settings = defaultSettings();
    settings.monitor.collapsed.cpu = true;
    settings.monitor.collapsed.down = true;
    const snap = emptyMonitorSnapshot();
    snap.cpu = { state: "ok", value: { total: 23.4, cores: [20, 27], history: [23] } };
    snap.network = { state: "ok", value: { downBps: 1258291, upBps: 0, downHistory: [], upHistory: [] } };
    expect(formatCompactMonitor(snap, settings)).toEqual({
      label: "CPU 23% · ↓ 1.2M",
      status: "normal",
    });
  });
});
