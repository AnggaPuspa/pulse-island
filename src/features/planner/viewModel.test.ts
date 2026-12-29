import { describe, expect, it } from "vitest";
import {
  buildMonthGrid,
  buildRrule,
  formatCollapsedPlannerLabel,
  isDay31,
  parseRrulePreset,
  shiftMonth,
} from "./viewModel";

describe("planner viewModel", () => {
  it("builds a 6-week 42-cell month grid respecting week start", () => {
    const monGrid = buildMonthGrid(2027, 1, "monday");
    expect(monGrid).toHaveLength(42);
    expect(monGrid.filter((c) => c.inMonth)).toHaveLength(31);
    expect(shiftMonth(2027, 1, -1)).toEqual({ year: 2026, month: 12 });
    expect(shiftMonth(2026, 12, 1)).toEqual({ year: 2027, month: 1 });
  });

  it("maps recurrence presets and flags day 31", () => {
    expect(buildRrule("weekdays")).toBe("FREQ=WEEKLY;BYDAY=MO,TU,WE,TH,FR");
    expect(parseRrulePreset("FREQ=WEEKLY;BYDAY=MO,TU,WE,TH,FR")).toBe("weekdays");
    expect(parseRrulePreset("FREQ=MONTHLY")).toBe("monthly");
    expect(parseRrulePreset(null)).toBe("none");
    expect(isDay31("2027-01-31T09:00")).toBe(true);
    expect(isDay31("2027-01-15T09:00")).toBe(false);
  });

  it("formats collapsed labels for running, next, and todos", () => {
    expect(formatCollapsedPlannerLabel({ kind: "running", title: "Standup", remainingMin: 12 })).toBe("Standup · 12m");
    expect(formatCollapsedPlannerLabel({ kind: "next", title: "Demo", time: "14:00" })).toBe("14:00 Demo");
    expect(formatCollapsedPlannerLabel({ kind: "todos", title: "4 to-do", count: 4 })).toBe("4 to-do");
  });
});
