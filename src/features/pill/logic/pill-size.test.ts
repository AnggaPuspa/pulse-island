import { describe, expect, it } from "vitest";
import { sizeForPhase } from "./pill-size";

describe("pill size", () => {
  it("uses spec idle and peek dimensions", () => {
    expect(sizeForPhase("idle")).toEqual({ width: 108, height: 32 });
    expect(sizeForPhase("peek")).toEqual({ width: 320, height: 44 });
  });

  it("expands compact for dual capsules and finished timer", () => {
    expect(sizeForPhase("compact", { activityCount: 1 })).toEqual({ width: 240, height: 36 });
    expect(sizeForPhase("compact", { activityCount: 2 })).toEqual({ width: 282, height: 36 });
    expect(sizeForPhase("compact", { activityCount: 1, timerFinished: true })).toEqual({
      width: 280,
      height: 36,
    });
    expect(sizeForPhase("compact", { activityCount: 2, timerFinished: true })).toEqual({
      width: 322,
      height: 36,
    });
    expect(sizeForPhase("compact", { activityCount: 1, noticeToast: true })).toEqual({
      width: 320,
      height: 44,
    });
    expect(sizeForPhase("compact", { activityCount: 1, agentApproval: true })).toEqual({
      width: 360,
      height: 56,
    });
    expect(
      sizeForPhase("compact", { activityCount: 1, noticeToast: true, agentApproval: true }),
    ).toEqual({
      width: 360,
      height: 56,
    });
  });

  it("grows quick note height for multi-line drafts or offline queue", () => {
    expect(sizeForPhase("note", { noteDraft: "halo", queueCount: 0 })).toEqual({
      width: 400,
      height: 52,
    });
    expect(sizeForPhase("note", { noteDraft: "baris 1\nbaris 2", queueCount: 0 })).toEqual({
      width: 400,
      height: 102,
    });
    expect(sizeForPhase("note", { noteDraft: "halo", queueCount: 2 })).toEqual({
      width: 400,
      height: 84,
    });
  });

  it("keeps panel width fixed at 400 across all tabs", () => {
    expect(sizeForPhase("panel", { tab: "home" })).toEqual({ width: 400, height: 280 });
    expect(sizeForPhase("panel", { tab: "home", hasRoutines: true })).toEqual({
      width: 400,
      height: 340,
    });
    expect(sizeForPhase("panel", { tab: "music" })).toEqual({ width: 400, height: 232 });
    expect(sizeForPhase("panel", { tab: "clipboard" })).toEqual({ width: 400, height: 356 });
    expect(sizeForPhase("panel", { tab: "settings" })).toEqual({ width: 400, height: 360 });
  });
});
