import type { PanelTab, PillPhase } from "./pill-types";

export const DRAG_LEAVE_DEBOUNCE_MS = 120;

export interface ShelfDragSession {
  active: boolean;
  openedFromCollapsed: boolean;
  returnTab: PanelTab | null;
  returnPhase: PillPhase | null;
}

export interface ShelfDragTarget {
  phase: PillPhase;
  tab: PanelTab;
}

export function createIdleShelfDrag(): ShelfDragSession {
  return {
    active: false,
    openedFromCollapsed: false,
    returnTab: null,
    returnPhase: null,
  };
}

export function beginShelfDrag(
  current: ShelfDragSession,
  phase: PillPhase,
  tab: PanelTab,
): ShelfDragSession {
  if (current.active) {
    return current;
  }
  const openedFromCollapsed = phase !== "panel";
  return {
    active: true,
    openedFromCollapsed,
    returnTab: phase === "panel" && tab !== "shelf" ? tab : null,
    returnPhase: phase,
  };
}

export function cancelShelfDrag(
  session: ShelfDragSession,
  hasActivity: boolean,
): ShelfDragTarget {
  if (!session.active) {
    return { phase: hasActivity ? "compact" : "idle", tab: "home" };
  }
  if (session.openedFromCollapsed) {
    return { phase: hasActivity ? "compact" : "idle", tab: "shelf" };
  }
  if (session.returnTab) {
    return { phase: "panel", tab: session.returnTab };
  }
  return { phase: "panel", tab: "shelf" };
}

export function completeShelfDrop(
  _session: ShelfDragSession,
  hasActivity: boolean,
): ShelfDragTarget {
  return { phase: hasActivity ? "compact" : "idle", tab: "shelf" };
}
