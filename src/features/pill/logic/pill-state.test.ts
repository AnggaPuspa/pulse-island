import { describe, expect, it } from "vitest";
import { pickCompactActivities } from "./pill-priority";
import {
  applyEnvironment,
  clickPill,
  closeOverlay,
  createIdleSnapshot,
  hoverCloseElapsed,
  hoverCursorEntered,
  hoverDelayElapsed,
  hoverPanelElapsed,
  openNote,
  syncActivityPhase,
  syncInteractivePhase,
} from "./pill-state";

describe("pill state", () => {
  it("opens peek after hover delay for click and hover triggers", () => {
    const armed = hoverCursorEntered(createIdleSnapshot());
    expect(hoverDelayElapsed(armed, "click").phase).toBe("peek");
    expect(hoverDelayElapsed(armed, "hover").phase).toBe("peek");
  });

  it("opens panel after continued hover only when trigger is hover", () => {
    const peek = hoverDelayElapsed(hoverCursorEntered(createIdleSnapshot()), "hover");
    expect(hoverPanelElapsed(peek, "click").phase).toBe("peek");
    expect(hoverPanelElapsed(peek, "hover").phase).toBe("panel");
  });

  it("does not open panel from a passing hover", () => {
    const armed = hoverCursorEntered(createIdleSnapshot());
    expect(armed.phase).toBe("idle");
  });

  it("hides during fullscreen and restores idle afterwards", () => {
    const hidden = applyEnvironment(createIdleSnapshot(), true, false);
    expect(hidden.phase).toBe("hidden");
    expect(applyEnvironment(hidden, false, false).phase).toBe("idle");
  });

  it("restores an open note and panel after fullscreen", () => {
    const hiddenNote = applyEnvironment(openNote(createIdleSnapshot()), true, false);
    const stillHidden = applyEnvironment(hiddenNote, true, false);
    expect(stillHidden.resumePhase).toBe("note");
    expect(applyEnvironment(stillHidden, false, false).phase).toBe("note");
    const panel = applyEnvironment(clickPill(createIdleSnapshot()), true, false);
    expect(applyEnvironment(panel, false, false).phase).toBe("panel");
  });

  it("toggles panel on click and note overlay", () => {
    const opened = clickPill(createIdleSnapshot());
    expect(opened.phase).toBe("panel");
    expect(clickPill(opened).phase).toBe("idle");
    expect(clickPill(opened, true).phase).toBe("compact");
    expect(clickPill(hoverDelayElapsed(hoverCursorEntered(createIdleSnapshot()), "click")).phase).toBe("panel");
    expect(openNote(createIdleSnapshot()).phase).toBe("note");
    expect(closeOverlay(openNote(createIdleSnapshot()), true).phase).toBe("compact");
  });

  it("returns peek to compact when activity exists", () => {
    const peek = hoverDelayElapsed(hoverCursorEntered(createIdleSnapshot()), "hover");
    expect(hoverCloseElapsed(peek, true).phase).toBe("compact");
    expect(syncActivityPhase(createIdleSnapshot(), true).phase).toBe("compact");
  });

  it("keeps at most two compact activities by priority", () => {
    const picked = pickCompactActivities([
      { kind: "media", leftLabel: "lagu", rightLabel: "judul" },
      { kind: "timer", leftLabel: "timer", rightLabel: "12:00" },
      { kind: "agent", leftLabel: "ai", rightLabel: "jalan" },
    ]);
    expect(picked.map((item) => item.kind)).toEqual(["agent", "timer"]);
  });

  it("keeps interactive toast cards out of peek without disturbing an open panel", () => {
    const peek = hoverDelayElapsed(hoverCursorEntered(createIdleSnapshot()), "hover");
    expect(syncInteractivePhase(peek, true)).toMatchObject({ phase: "compact", hoverArmed: false });
    expect(syncInteractivePhase(peek, false).phase).toBe("peek");
    const panel = clickPill(createIdleSnapshot());
    expect(syncInteractivePhase(panel, true).phase).toBe("panel");
  });
});
