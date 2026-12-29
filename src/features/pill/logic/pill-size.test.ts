import { describe, expect, it } from "vitest";
import { sizeForPhase } from "./pill-size";

describe("pill size", () => {
  it("uses upgraded idle and peek dimensions", () => {
    expect(sizeForPhase("idle")).toEqual({ width: 124, height: 34 });
    expect(sizeForPhase("peek")).toEqual({ width: 360, height: 46 });
  });

  it("expands compact for dual capsules, finished timer, toast, and approval", () => {
    expect(sizeForPhase("compact", { activityCount: 1 })).toEqual({ width: 268, height: 38 });
    expect(sizeForPhase("compact", { activityCount: 2 })).toEqual({ width: 312, height: 38 });
    expect(sizeForPhase("compact", { activityCount: 1, timerFinished: true })).toEqual({
      width: 360,
      height: 44,
    });
    expect(sizeForPhase("compact", { activityCount: 2, timerFinished: true })).toEqual({
      width: 404,
      height: 44,
    });
    expect(sizeForPhase("compact", { activityCount: 1, plannerReminder: true })).toEqual({
      width: 400,
      height: 60,
    });
    expect(sizeForPhase("compact", { activityCount: 1, noticeToast: true })).toEqual({
      width: 360,
      height: 48,
    });
    expect(sizeForPhase("compact", { activityCount: 1, agentApproval: true })).toEqual({
      width: 400,
      height: 60,
    });
    expect(
      sizeForPhase("compact", { activityCount: 1, noticeToast: true, agentApproval: true }),
    ).toEqual({
      width: 400,
      height: 60,
    });
  });

  it("grows quick note height for multi-line drafts or offline queue", () => {
    expect(sizeForPhase("note", { noteDraft: "halo", queueCount: 0 })).toEqual({
      width: 480,
      height: 56,
    });
    expect(sizeForPhase("note", { noteDraft: "baris 1\nbaris 2", queueCount: 0 })).toEqual({
      width: 480,
      height: 106,
    });
    expect(sizeForPhase("note", { noteDraft: "halo", queueCount: 2 })).toEqual({
      width: 480,
      height: 88,
    });
  });

  it("keeps panel width fixed at 560 across all tabs", () => {
    expect(sizeForPhase("panel", { tab: "home" })).toEqual({ width: 560, height: 310 });
    expect(sizeForPhase("panel", { tab: "home", hasRoutines: true })).toEqual({
      width: 560,
      height: 380,
    });
    expect(sizeForPhase("panel", { tab: "music" })).toEqual({ width: 560, height: 256 });
    expect(sizeForPhase("panel", { tab: "clipboard" })).toEqual({ width: 560, height: 400 });
    expect(sizeForPhase("panel", { tab: "planner" })).toEqual({ width: 560, height: 420 });
    expect(sizeForPhase("panel", { tab: "monitor" })).toEqual({ width: 560, height: 420 });
    expect(sizeForPhase("panel", { tab: "settings" })).toEqual({ width: 560, height: 420 });
  });
});
