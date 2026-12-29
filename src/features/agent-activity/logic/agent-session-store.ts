import { AGENT_STALE_MS, DONE_BADGE_MS, MAX_AGENT_SESSIONS } from "./agent-constants";
import type { AgentEvent, AgentSession } from "./agent-types";

export function applyAgentEvent(
  sessions: readonly AgentSession[],
  event: AgentEvent,
): AgentSession[] {
  const existing = sessions.find((session) => session.sessionId === event.sessionId);
  const next: AgentSession = {
    agent: event.agent,
    sessionId: event.sessionId,
    project: event.project,
    status: event.status,
    summary: event.summary,
    startedAtMs: existing?.startedAtMs ?? event.occurredAtMs,
    updatedAtMs: event.occurredAtMs,
  };
  const others = sessions.filter((session) => session.sessionId !== event.sessionId);
  return [next, ...others].slice(0, MAX_AGENT_SESSIONS);
}

export function expireStaleSessions(
  sessions: readonly AgentSession[],
  nowMs: number,
): AgentSession[] {
  return sessions.map((session) => {
    if (session.status !== "running" && session.status !== "working") {
      return session;
    }
    if (nowMs - session.updatedAtMs < AGENT_STALE_MS) {
      return session;
    }
    return { ...session, status: "inactive", summary: "Tidak ada kabar dari agent." };
  });
}

export function visibleDoneBadge(
  sessions: readonly AgentSession[],
  nowMs: number,
): AgentSession | null {
  return (
    sessions.find(
      (session) => session.status === "done" && nowMs - session.updatedAtMs < DONE_BADGE_MS,
    ) ?? null
  );
}

export function visibleErrorBadge(sessions: readonly AgentSession[]): AgentSession | null {
  return sessions.find((session) => session.status === "error") ?? null;
}

export function runningSessions(sessions: readonly AgentSession[]): AgentSession[] {
  return sessions.filter((session) => session.status === "running" || session.status === "working");
}
