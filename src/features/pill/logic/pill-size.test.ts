import { describe, expect, it } from "vitest";
import { sizeForPhase } from "./pill-size";

describe("pill size", () => {
  it("uses Apple HIG idle and compact peek dimensions", () => {
    expect(sizeForPhase("idle")).toEqual({ width: 126, height: 37 });
    expect(sizeForPhase("peek")).toEqual({ width: 340, height: 44 });
  });

  it("matches Apple HIG compact and minimal trailing-circle dimensions", () => {
    expect(sizeForPhase("compact", { activityCount: 1 })).toEqual({ width: 196, height: 37 });
    expect(sizeForPhase("compact", { activityCount: 1, primaryKind: "media" })).toEqual({
      width: 224,
      height: 37,
    });
    expect(sizeForPhase("compact", { activityCount: 2, primaryKind: "timer" })).toEqual({
      width: 241,
      height: 37,
    });
    expect(sizeForPhase("compact", { activityCount: 2, primaryKind: "media" })).toEqual({
      width: 269,
      height: 37,
    });
    expect(sizeForPhase("compact", { activityCount: 1, timerFinished: true })).toEqual({
      width: 348,
      height: 42,
    });
    expect(sizeForPhase("compact", { activityCount: 2, timerFinished: true })).toEqual({
      width: 393,
      height: 42,
    });
    expect(sizeForPhase("compact", { activityCount: 1, plannerReminder: true })).toEqual({
      width: 388,
      height: 60,
    });
    expect(sizeForPhase("compact", { activityCount: 1, noticeToast: true })).toEqual({
      width: 348,
      height: 48,
    });
    expect(sizeForPhase("compact", { activityCount: 1, agentApproval: true })).toEqual({
      width: 388,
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
