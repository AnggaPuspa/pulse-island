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
});
