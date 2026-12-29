import { describe, expect, it } from "vitest";
import { sizeForPhase } from "./pill-size";

describe("pill size", () => {
  it("uses macOS notch idle and compact peek dimensions", () => {
    expect(sizeForPhase("idle")).toEqual({ width: 185, height: 32 });
    expect(sizeForPhase("peek")).toEqual({ width: 380, height: 44 });
  });

  it("matches macOS notch compact and trailing-circle dimensions", () => {
    expect(sizeForPhase("compact", { activityCount: 1 })).toEqual({ width: 236, height: 36 });
    expect(sizeForPhase("compact", { activityCount: 1, primaryKind: "media" })).toEqual({
      width: 272,
      height: 36,
    });
    expect(sizeForPhase("compact", { activityCount: 2, primaryKind: "timer" })).toEqual({
      width: 280,
      height: 36,
    });
    expect(sizeForPhase("compact", { activityCount: 2, primaryKind: "media" })).toEqual({
      width: 316,
      height: 36,
    });
    expect(sizeForPhase("compact", { activityCount: 1, timerFinished: true })).toEqual({
      width: 372,
      height: 42,
    });
    expect(sizeForPhase("compact", { activityCount: 2, timerFinished: true })).toEqual({
      width: 416,
      height: 42,
    });
    expect(sizeForPhase("compact", { activityCount: 1, plannerReminder: true })).toEqual({
      width: 420,
      height: 60,
    });
    expect(sizeForPhase("compact", { activityCount: 1, noticeToast: true })).toEqual({
      width: 412,
      height: 66,
    });
    expect(sizeForPhase("compact", { activityCount: 1, incomingCall: true })).toEqual({
      width: 420,
      height: 68,
    });
    expect(sizeForPhase("compact", { activityCount: 1, primaryKind: "call" })).toEqual({
      width: 272,
      height: 36,
    });
    expect(sizeForPhase("compact", { activityCount: 1, primaryKind: "agent" })).toEqual({
      width: 272,
      height: 36,
    });
    expect(sizeForPhase("compact", { activityCount: 1, agentApproval: true })).toEqual({
      width: 420,
      height: 60,
    });
  });

  it("grows quick note height for multi-line drafts or offline queue", () => {
    expect(sizeForPhase("note", { noteDraft: "halo", queueCount: 0 })).toEqual({
      width: 520,
      height: 56,
    });
    expect(sizeForPhase("note", { noteDraft: "baris 1\nbaris 2", queueCount: 0 })).toEqual({
      width: 520,
      height: 106,
    });
    expect(sizeForPhase("note", { noteDraft: "halo", queueCount: 2 })).toEqual({
      width: 520,
      height: 88,
    });
  });

  it("keeps expanded panel width at 640 matching macOS open notch", () => {
    expect(sizeForPhase("panel", { tab: "home" })).toEqual({ width: 640, height: 276 });
    expect(sizeForPhase("panel", { tab: "home", hasRoutines: true })).toEqual({
      width: 640,
      height: 368,
    });
    expect(sizeForPhase("panel", { tab: "music" })).toEqual({ width: 640, height: 240 });
    expect(sizeForPhase("panel", { tab: "clipboard" })).toEqual({ width: 640, height: 390 });
    expect(sizeForPhase("panel", { tab: "planner" })).toEqual({ width: 640, height: 420 });
    expect(sizeForPhase("panel", { tab: "monitor" })).toEqual({ width: 640, height: 420 });
    expect(sizeForPhase("panel", { tab: "usage" })).toEqual({ width: 640, height: 420 });
    expect(sizeForPhase("panel", { tab: "settings" })).toEqual({ width: 640, height: 420 });
  });
});
