import { describe, expect, it } from "vitest";
import { emptyMediaSnapshot } from "../features/media/logic/media-types";
import { defaultSettings } from "../features/settings/logic/settings-types";
import { createIdleTimer } from "../features/timer/logic/timer-engine";
import { buildActivities } from "./compact-activities";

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
});
