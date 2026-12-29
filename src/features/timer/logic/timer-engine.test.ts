import { describe, expect, it } from "vitest";
import {
  PRESET_FOCUS_25_MS,
  createIdleTimer,
  formatCountdown,
  pauseTimer,
  remainingAt,
  resetTimer,
  startTimer,
  tickTimer,
} from "./timer-engine";

describe("timer engine", () => {
  it("counts down from wall clock even if the window is idle", () => {
    const started = startTimer(createIdleTimer(), 1_000, PRESET_FOCUS_25_MS, "Fokus 25");
    expect(remainingAt(started, 1_000 + 5_000)).toBe(PRESET_FOCUS_25_MS - 5_000);
    expect(formatCountdown(65_000)).toBe("01:05");
  });

  it("keeps wall-clock time across ticks and holds a pause", () => {
    const started = startTimer(createIdleTimer(), 0, 60_000, "Custom");
    const once = tickTimer(started, 1_000);
    const twice = tickTimer(once, 2_500);
    expect(remainingAt(twice, 2_500)).toBe(57_500);
    const paused = pauseTimer(twice, 3_000);
    const later = tickTimer(paused, 8_000);
    expect(later.phase).toBe("paused");
    expect(later.remainingMs).toBe(57_000);
  });

  it("pauses without losing remaining time and finishes at zero", () => {
    const started = startTimer(createIdleTimer(), 0, 10_000, "Custom");
    const paused = pauseTimer(started, 4_000);
    expect(paused.remainingMs).toBe(6_000);
    const finished = tickTimer(startTimer(paused, 10_000, paused.remainingMs, "Custom"), 16_000);
    expect(finished.phase).toBe("finished");
  });

  it("returns the idle 25 minute timer after reset", () => {
    const started = startTimer(createIdleTimer(), 0, 60_000, "Custom");
    expect(resetTimer(started)).toEqual(createIdleTimer());
  });
});
