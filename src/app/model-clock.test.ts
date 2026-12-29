import { describe, expect, it } from "vitest";
import { createIdleTimer, startTimer } from "../features/timer/logic/timer-engine";
import { CLOCK_ACTIVE_MS, CLOCK_IDLE_MS, clockTickMs } from "./model-clock";

describe("clockTickMs", () => {
  it("uses the slow idle tick when nothing needs a live countdown", () => {
    expect(clockTickMs(createIdleTimer(), [])).toBe(CLOCK_IDLE_MS);
  });

  it("uses the fast tick while the timer is running", () => {
    const running = startTimer(createIdleTimer(), 1_000, 60_000, "Custom");
    expect(clockTickMs(running, [])).toBe(CLOCK_ACTIVE_MS);
  });
});
