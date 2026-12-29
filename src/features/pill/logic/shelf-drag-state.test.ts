import { describe, expect, it } from "vitest";
import {
  beginShelfDrag,
  cancelShelfDrag,
  completeShelfDrop,
  createIdleShelfDrag,
} from "./shelf-drag-state";

describe("shelf drag state", () => {
  it("opens from collapsed, cancels back to idle/compact, and drops to idle", () => {
    const started = beginShelfDrag(createIdleShelfDrag(), "idle", "home");
    expect(started.active).toBe(true);
    expect(started.openedFromCollapsed).toBe(true);
    expect(cancelShelfDrag(started, false)).toEqual({ phase: "idle", tab: "shelf" });
    expect(cancelShelfDrag(started, true)).toEqual({ phase: "compact", tab: "shelf" });
    expect(completeShelfDrop(started, false)).toEqual({ phase: "idle", tab: "shelf" });
    expect(completeShelfDrop(started, true)).toEqual({ phase: "compact", tab: "shelf" });
  });

  it("restores previous panel tab when drag started over another tab is canceled", () => {
    const started = beginShelfDrag(createIdleShelfDrag(), "panel", "music");
    expect(started.openedFromCollapsed).toBe(false);
    expect(started.returnTab).toBe("music");
    expect(cancelShelfDrag(started, false)).toEqual({ phase: "panel", tab: "music" });
  });

  it("keeps shelf open on cancel if user had already opened shelf, and returns idle on drop", () => {
    const started = beginShelfDrag(createIdleShelfDrag(), "panel", "shelf");
    expect(cancelShelfDrag(started, false)).toEqual({ phase: "panel", tab: "shelf" });
    expect(completeShelfDrop(started, false)).toEqual({ phase: "idle", tab: "shelf" });
  });

  it("preserves original session on repeated enter/over events", () => {
    const first = beginShelfDrag(createIdleShelfDrag(), "idle", "home");
    const second = beginShelfDrag(first, "panel", "shelf");
    expect(second).toEqual(first);
  });
});
