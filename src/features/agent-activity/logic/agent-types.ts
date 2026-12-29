export type AgentName = "kiro" | "claude-code" | "cursor" | "codex";

export type AgentStatus = "running" | "done" | "error" | "inactive";

export interface AgentEvent {
  agent: AgentName;
  sessionId: string;
  project: string;
  status: AgentStatus;
  summary: string;
  occurredAtMs: number;
}

export interface AgentSession {
  agent: AgentName;
  sessionId: string;
  project: string;
  status: AgentStatus;
  summary: string;
  startedAtMs: number;
  updatedAtMs: number;
}
