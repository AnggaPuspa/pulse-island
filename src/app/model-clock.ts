import type { AgentSession } from "../features/agent-activity/logic/agent-types";
import type { TimerState } from "../features/timer/logic/timer-engine";

export const CLOCK_ACTIVE_MS = 500;
export const CLOCK_IDLE_MS = 15_000;

export function clockTickMs(
  timer: TimerState,
  sessions: readonly AgentSession[],
): number {
  if (timer.phase === "running" || timer.phase === "finished") {
    return CLOCK_ACTIVE_MS;
  }
  if (sessions.some((session) => session.status === "running" || session.status === "done")) {
    return CLOCK_ACTIVE_MS;
  }
  return CLOCK_IDLE_MS;
}
