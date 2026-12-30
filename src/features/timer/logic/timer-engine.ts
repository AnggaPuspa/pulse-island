export type TimerPhase = "idle" | "running" | "paused" | "finished";

export interface TimerState {
  phase: TimerPhase;
  durationMs: number;
  remainingMs: number;
  startedAtMs: number | null;
  breakMs: number;
  label: string;
}

export const PRESET_FOCUS_15_MS = 15 * 60 * 1000;
export const PRESET_BREAK_3_MS = 3 * 60 * 1000;
export const PRESET_FOCUS_25_MS = 25 * 60 * 1000;
export const PRESET_BREAK_5_MS = 5 * 60 * 1000;
export const PRESET_FOCUS_50_MS = 50 * 60 * 1000;
export const PRESET_BREAK_10_MS = 10 * 60 * 1000;

export function createIdleTimer(): TimerState {
  return {
    phase: "idle",
    durationMs: PRESET_FOCUS_25_MS,
    remainingMs: PRESET_FOCUS_25_MS,
    startedAtMs: null,
    breakMs: PRESET_BREAK_5_MS,
    label: "Fokus 25",
  };
}

export function startTimer(
  state: TimerState,
  nowMs: number,
  durationMs: number,
  label: string,
  breakMs = state.breakMs,
): TimerState {
  return {
    phase: "running",
    durationMs,
    remainingMs: durationMs,
    startedAtMs: nowMs,
    breakMs,
    label,
  };
}

export function pauseTimer(state: TimerState, nowMs: number): TimerState {
  if (state.phase !== "running" || state.startedAtMs === null) {
    return state;
  }
  return {
    ...state,
    phase: "paused",
    remainingMs: remainingAt(state, nowMs),
    startedAtMs: null,
  };
}

export function resumeTimer(state: TimerState, nowMs: number): TimerState {
  if (state.phase !== "paused") {
    return state;
  }
  return { ...state, phase: "running", startedAtMs: nowMs };
}

export function resetTimer(_state: TimerState): TimerState {
  return createIdleTimer();
}

export function tickTimer(state: TimerState, nowMs: number): TimerState {
  if (state.phase !== "running" || state.startedAtMs === null) {
    return state;
  }
  const remainingMs = remainingAt(state, nowMs);
  if (remainingMs <= 0) {
    return { ...state, phase: "finished", remainingMs: 0, startedAtMs: null };
  }
  return { ...state, remainingMs, startedAtMs: nowMs };
}

export function remainingAt(state: TimerState, nowMs: number): number {
  if (state.phase !== "running" || state.startedAtMs === null) {
    return state.remainingMs;
  }
  const elapsed = nowMs - state.startedAtMs;
  return Math.max(0, state.remainingMs - elapsed);
}

export function previewTimer(durationMs: number, label: string, breakMs: number): TimerState {
  const safeMs = Math.max(60 * 1000, durationMs);
  return {
    phase: "idle",
    durationMs: safeMs,
    remainingMs: safeMs,
    startedAtMs: null,
    breakMs,
    label,
  };
}

export function extendTimer(state: TimerState, deltaMs: number): TimerState {
  if (state.phase !== "running" && state.phase !== "paused") {
    return state;
  }
  const remainingMs = Math.max(60 * 1000, state.remainingMs + deltaMs);
  const durationMs = Math.max(remainingMs, state.durationMs + deltaMs);
  return { ...state, remainingMs, durationMs };
}

export function timerProgress(state: TimerState): number {
  if (state.phase === "finished") return 0;
  if (state.durationMs <= 0) return 1;
  return Math.min(1, Math.max(0, state.remainingMs / state.durationMs));
}

export function formatFinishEta(nowMs: number, remainingMs: number): string {
  const d = new Date(nowMs + Math.max(0, remainingMs));
  return `${String(d.getHours()).padStart(2, "0")}:${String(d.getMinutes()).padStart(2, "0")}`;
}

export function formatCountdown(remainingMs: number): string {
  const totalSeconds = Math.ceil(remainingMs / 1000);
  const minutes = Math.floor(totalSeconds / 60);
  const seconds = totalSeconds % 60;
  return `${String(minutes).padStart(2, "0")}:${String(seconds).padStart(2, "0")}`;
}
