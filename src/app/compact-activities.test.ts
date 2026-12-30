import { describe, expect, it } from "vitest";
import { emptyMediaSnapshot } from "../features/media/logic/media-types";
import { emptyLiveCall, emptyNoticesSnapshot, type NoticeItem } from "../features/notices/types";
import { defaultSettings } from "../features/settings/logic/settings-types";
import { createIdleTimer } from "../features/timer/logic/timer-engine";
import { buildActivities } from "./compact-activities";
import { buildExtraActivities, detectAiNoticeLabel } from "./extra-activities";

describe("compact activities", () => {
  it("hides music when no media session is active", () => {
    const activities = buildActivities({
      modules: defaultSettings().modules,
      services: [],
      sessions: [],
      nowMs: 0,
      timer: createIdleTimer(),
      media: emptyMediaSnapshot(),
    });
    expect(activities.some((item) => item.kind === "media")).toBe(false);
  });

  it("shows live agent action summary and cleans raw hook names", () => {
    const base = {
      modules: defaultSettings().modules,
      services: [],
      nowMs: 1_000,
      timer: createIdleTimer(),
      media: emptyMediaSnapshot(),
    };
    const live = buildActivities({
      ...base,
      sessions: [{
        agent: "antigravity",
        sessionId: "s1",
        project: "pulse-island",
        status: "working",
        summary: "Membaca pill-shell.css",
        startedAtMs: 0,
        updatedAtMs: 900,
      }],
    });
    expect(live.find((a) => a.kind === "agent")?.rightLabel).toBe("Membaca pill-shell.css");

    const raw = buildActivities({
      ...base,
      sessions: [{
        agent: "antigravity",
        sessionId: "s2",
        project: "pulse-island",
        status: "working",
        summary: "PreInvocation",
        startedAtMs: 0,
        updatedAtMs: 900,
      }],
    });
    expect(raw.find((a) => a.kind === "agent")?.rightLabel).toBe("Berpikir...");
  });

  it("shows explicit AI name on done/error badges and AI-only notice labels", () => {
    const base = {
      modules: defaultSettings().modules,
      services: [],
      nowMs: 10_000,
      timer: createIdleTimer(),
      media: emptyMediaSnapshot(),
    };
    const done = buildActivities({
      ...base,
      sessions: [{ agent: "antigravity", sessionId: "a1", project: "p", status: "done", summary: "Selesai", startedAtMs: 0, updatedAtMs: 5_000 }],
    });
    expect(done.find((a) => a.kind === "agent")?.rightLabel).toBe("Antigravity selesai");

    const doneCodex = buildActivities({
      ...base,
      sessions: [{ agent: "codex", sessionId: "c1", project: "p", status: "done", summary: "", startedAtMs: 0, updatedAtMs: 5_000 }],
    });
    expect(doneCodex.find((a) => a.kind === "agent")?.rightLabel).toBe("Codex selesai");

    const doneKiro = buildActivities({
      ...base,
      sessions: [{ agent: "kiro", sessionId: "k1", project: "p", status: "done", summary: "", startedAtMs: 0, updatedAtMs: 5_000 }],
    });
    expect(doneKiro.find((a) => a.kind === "agent")?.rightLabel).toBe("Kiro selesai");

    const err = buildActivities({
      ...base,
      sessions: [{ agent: "claude-code", sessionId: "cc1", project: "p", status: "error", summary: "err", startedAtMs: 0, updatedAtMs: 5_000 }],
    });
    expect(err.find((a) => a.kind === "agent")?.rightLabel).toBe("Claude Code error");

    const notice = (overrides: Partial<NoticeItem>): NoticeItem => ({
      id: "n1", appId: "app", appName: "WhatsApp", title: "Hi", body: "P",
      receivedAt: 1, read: false, source: "windows", kind: "message", ...overrides,
    });
    expect(detectAiNoticeLabel([notice({ appName: "Antigravity", title: "Agent finished" })])).toBe("Antigravity selesai");
    expect(detectAiNoticeLabel([notice({ id: "k", appName: "Kiro", title: "Task done" })])).toBe("Kiro selesai");
    expect(detectAiNoticeLabel([notice({ appName: "WhatsApp" }), notice({ id: "2", appName: "Snipping Tool" })])).toBeNull();

    const nonAiExtra = buildExtraActivities({
      settings: defaultSettings(),
      noticesSnapshot: { ...emptyNoticesSnapshot(), unreadCount: 2, items: [notice({ appName: "WhatsApp" }), notice({ id: "2", appName: "Snipping Tool" })] },
      liveCall: emptyLiveCall(),
      callElapsedSec: 0,
      hasActiveToast: false,
      hasPlannerReminder: false,
      plannerCollapsed: null,
      compactMonitor: null,
    });
    expect(nonAiExtra.find((a) => a.kind === "notice")?.rightLabel).toBe("2");
  });
});
