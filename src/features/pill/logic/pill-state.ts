import type { PanelTab, PillPhase, PillSnapshot, PillTrigger } from "./pill-types";

export function createIdleSnapshot(): PillSnapshot {
  return {
    phase: "idle",
    tab: "home",
    doNotDisturb: false,
    fullscreen: false,
    hoverArmed: false,
    resumePhase: null,
  };
}

export function applyEnvironment(
  snapshot: PillSnapshot,
  fullscreen: boolean,
  doNotDisturb: boolean,
): PillSnapshot {
  if (fullscreen || doNotDisturb) {
    return hideForEnvironment(snapshot, fullscreen, doNotDisturb);
  }
  if (snapshot.phase !== "hidden") {
    return { ...snapshot, fullscreen, doNotDisturb };
  }
  const phase = snapshot.resumePhase === "hidden" || snapshot.resumePhase === null ? "idle" : snapshot.resumePhase;
  return { ...snapshot, fullscreen, doNotDisturb, phase, resumePhase: null, hoverArmed: false };
}

function hideForEnvironment(snapshot: PillSnapshot, fullscreen: boolean, doNotDisturb: boolean): PillSnapshot {
  if (snapshot.phase === "hidden") {
    return { ...snapshot, fullscreen, doNotDisturb };
  }
  return {
    ...snapshot,
    fullscreen,
    doNotDisturb,
    phase: "hidden",
    resumePhase: snapshot.phase,
    hoverArmed: false,
  };
}

export function hoverCursorEntered(snapshot: PillSnapshot): PillSnapshot {
  if (snapshot.phase === "hidden" || snapshot.phase === "panel" || snapshot.phase === "note") {
    return snapshot;
  }
  return { ...snapshot, hoverArmed: true };
}

export function hoverDelayElapsed(snapshot: PillSnapshot, _trigger: PillTrigger): PillSnapshot {
  if (!snapshot.hoverArmed) {
    return snapshot;
  }
  if (snapshot.phase === "idle" || snapshot.phase === "compact") {
    return { ...snapshot, phase: "peek" };
  }
  return snapshot;
}

export function hoverPanelElapsed(snapshot: PillSnapshot, trigger: PillTrigger): PillSnapshot {
  if (!snapshot.hoverArmed || trigger !== "hover") {
    return snapshot;
  }
  if (snapshot.phase === "peek" || snapshot.phase === "idle" || snapshot.phase === "compact") {
    return { ...snapshot, phase: "panel", hoverArmed: false };
  }
  return snapshot;
}

export function hoverCursorLeft(snapshot: PillSnapshot): PillSnapshot {
  return { ...snapshot, hoverArmed: false };
}

export function hoverCloseElapsed(snapshot: PillSnapshot, hasActivity: boolean): PillSnapshot {
  if (snapshot.phase !== "peek") {
    return snapshot;
  }
  return { ...snapshot, phase: hasActivity ? "compact" : "idle" };
}

export function clickPill(snapshot: PillSnapshot, hasActivity = false): PillSnapshot {
  if (snapshot.phase === "hidden") {
    return snapshot;
  }
  if (snapshot.phase === "panel") {
    return { ...snapshot, phase: hasActivity ? "compact" : "idle", hoverArmed: false };
  }
  if (snapshot.phase === "peek") {
    return { ...snapshot, phase: "panel", hoverArmed: false };
  }
  return { ...snapshot, phase: "panel", hoverArmed: false };
}

export function openNote(snapshot: PillSnapshot): PillSnapshot {
  if (snapshot.phase === "hidden") {
    return snapshot;
  }
  return { ...snapshot, phase: "note", tab: "notes", hoverArmed: false };
}

export function closeOverlay(snapshot: PillSnapshot, hasActivity: boolean): PillSnapshot {
  if (snapshot.phase === "hidden") {
    return snapshot;
  }
  return {
    ...snapshot,
    phase: hasActivity ? "compact" : "idle",
    hoverArmed: false,
  };
}

export function selectTab(snapshot: PillSnapshot, tab: PanelTab): PillSnapshot {
  return { ...snapshot, tab, phase: "panel" };
}

export function restoreAfterShelfDrag(
  snapshot: PillSnapshot,
  phase: PillPhase,
  tab: PanelTab,
): PillSnapshot {
  if (snapshot.phase === "hidden") {
    return snapshot;
  }
  return { ...snapshot, phase, tab, hoverArmed: false };
}

export function syncActivityPhase(snapshot: PillSnapshot, hasActivity: boolean): PillSnapshot {
  if (snapshot.phase !== "idle" && snapshot.phase !== "compact") {
    return snapshot;
  }
  const nextPhase: PillPhase = hasActivity ? "compact" : "idle";
  return { ...snapshot, phase: nextPhase };
}

export function syncInteractivePhase(snapshot: PillSnapshot, interactive: boolean): PillSnapshot {
  if (interactive && snapshot.phase === "peek") {
    return { ...snapshot, phase: "compact", hoverArmed: false };
  }
  return snapshot;
}
