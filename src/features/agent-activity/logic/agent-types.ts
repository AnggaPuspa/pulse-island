export type AgentName = "kiro" | "claude-code" | "cursor" | "codex" | "grok" | "antigravity";

export type AgentStatus =
  | "idle"
  | "running"
  | "working"
  | "approval"
  | "question"
  | "done"
  | "error"
  | "interrupted"
  | "inactive";

export interface PendingOption {
  key: string;
  label: string;
}

export interface PendingRequest {
  id: string;
  kind: "approval" | "question";
  toolName: string;
  detail: string;
  options: PendingOption[];
  mode: "answer" | "notify";
  expiresAt: number;
  questions?: Array<{
    question: string;
    header?: string;
    options?: Array<{ label: string; description?: string }>;
  }>;
}

export interface DetectedTool {
  tool: string;
  label: string;
  configPath: string;
  detected: boolean;
  hookStatus: "not-installed" | "installed" | "needs-update" | "needs-trust" | "invalid-json";
  mode: "answer" | "notify";
  note: string;
}

export interface AgentEvent {
  agent: AgentName;
  sessionId: string;
  project: string;
  status: AgentStatus;
  summary: string;
  occurredAtMs: number;
}

export interface AgentSession {
  key?: string;
  agent: AgentName;
  sessionId: string;
  project: string;
  status: AgentStatus;
  summary: string;
  startedAtMs: number;
  updatedAtMs: number;
  pending?: PendingRequest;
}
