import type { AgentEvent, AgentName, AgentStatus } from "./agent-types";

const AGENT_NAMES: readonly AgentName[] = ["kiro", "claude-code", "cursor", "codex", "antigravity"];
const STATUSES: readonly AgentStatus[] = [
  "idle", "running", "working", "approval", "question", "done", "error", "interrupted", "inactive",
];
const BLOCKED_KEYS = ["prompt", "response", "transcript", "message", "content", "text"];

export function readAgentEvent(raw: unknown, nowMs: number): AgentEvent {
  if (!isRecord(raw)) {
    throw new Error("Event agent harus berupa objek JSON.");
  }
  rejectSensitiveFields(raw);
  const agent = readAgentName(raw.agent);
  const sessionId = readRequiredText(raw.sessionId, "sessionId");
  const project = readOptionalText(raw.project) || "proyek tidak diketahui";
  const status = readStatus(raw.status);
  const summary = sanitizeSummary(readOptionalText(raw.summary));
  return { agent, sessionId, project, status, summary, occurredAtMs: nowMs };
}

function rejectSensitiveFields(raw: Record<string, unknown>): void {
  for (const key of BLOCKED_KEYS) {
    if (key in raw) {
      throw new Error(`Event agent tidak boleh memuat field ${key}.`);
    }
  }
}

function readAgentName(value: unknown): AgentName {
  if (typeof value === "string" && AGENT_NAMES.includes(value as AgentName)) {
    return value as AgentName;
  }
  throw new Error(`Nama agent tidak dikenali: ${String(value)}.`);
}

function readStatus(value: unknown): AgentStatus {
  if (typeof value === "string" && STATUSES.includes(value as AgentStatus)) {
    return value as AgentStatus;
  }
  throw new Error(`Status agent tidak dikenali: ${String(value)}.`);
}

function readRequiredText(value: unknown, field: string): string {
  if (typeof value === "string" && value.trim()) {
    return value.trim();
  }
  throw new Error(`Field ${field} wajib berupa teks.`);
}

function readOptionalText(value: unknown): string {
  return typeof value === "string" ? value.trim() : "";
}

function sanitizeSummary(summary: string): string {
  return summary.slice(0, 140);
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null;
}
