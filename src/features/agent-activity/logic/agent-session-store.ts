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

export interface HomeAgentSummary {
  label: string;
  active: boolean;
  tone: "accent" | "warning" | "muted";
}

const RAW_HOME_EVENTS = new Set([
  "preinvocation",
  "postinvocation",
  "userpromptsubmit",
  "posttooluse",
  "beforesubmitprompt",
  "afteragentresponse",
  "unknown",
]);

export function summarizeHomeAgents(sessions: readonly AgentSession[]): HomeAgentSummary {
  const approval = sessions.find((s) => s.status === "approval");
  if (approval) {
    return { label: `${approval.agent} · Perlu izin`, active: true, tone: "warning" };
  }
  const question = sessions.find((s) => s.status === "question");
  if (question) {
    return { label: `${question.agent} · Menunggu jawaban`, active: true, tone: "accent" };
  }
  const active = runningSessions(sessions);
  if (active.length === 1) {
    const s = active[0];
    const clean = (s.summary ?? "").trim();
    const detail = clean && !RAW_HOME_EVENTS.has(clean.toLowerCase()) ? clean : "Berjalan";
    return { label: `${s.agent} · ${detail}`, active: true, tone: "accent" };
  }
  if (active.length >= 2) {
    return { label: `${active.length} aktif · ${active.map((s) => s.agent).join(", ")}`, active: true, tone: "accent" };
  }
  const recent = sessions.find((s) => s.status === "idle" || s.status === "done");
  if (recent) {
    const state = recent.status === "idle" ? "Siap" : "Selesai";
    return { label: `${recent.agent} · ${state}`, active: false, tone: "muted" };
  }
  return { label: "Tidak ada", active: false, tone: "muted" };
}
