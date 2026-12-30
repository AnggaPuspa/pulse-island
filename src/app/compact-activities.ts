import { runningSessions, visibleDoneBadge, visibleErrorBadge } from "../features/agent-activity/logic/agent-session-store";
import type { AgentSession } from "../features/agent-activity/logic/agent-types";
import type { MediaSnapshot } from "../features/media/logic/media-types";
import type { CompactActivity } from "../features/pill/logic/pill-types";
import { anyServiceDown, type ServiceStatus } from "../features/service-status/logic/service-status";
import type { ModuleToggles } from "../features/settings/logic/settings-types";
import type { TimerState } from "../features/timer/logic/timer-engine";

interface ActivityInput {
  modules: ModuleToggles;
  services: ServiceStatus[];
  sessions: AgentSession[];
  nowMs: number;
  timer: TimerState;
  media: MediaSnapshot;
}

export function buildActivities(input: ActivityInput): CompactActivity[] {
  const items: CompactActivity[] = [];
  pushService(items, input);
  pushAgent(items, input);
  pushTimer(items, input);
  pushMedia(items, input);
  return items;
}

function pushService(items: CompactActivity[], input: ActivityInput): void {
  if (!input.modules.status || !anyServiceDown(input.services)) return;
  const down = input.services.find((service) => service.health === "down");
  const label = down ? `${down.label} bermasalah` : "Layanan bermasalah";
  items.push({ kind: "service", leftLabel: "", rightLabel: label, status: "error" });
}

function pushAgent(items: CompactActivity[], input: ActivityInput): void {
  if (!input.modules.agents) return;
  const approval = input.sessions.find((s) => s.status === "approval");
  if (approval) {
    items.push({ kind: "agent", leftLabel: approval.agent, rightLabel: `${formatAgentDisplayName(approval.agent)} perlu izin`, status: "warning" });
    return;
  }
  const question = input.sessions.find((s) => s.status === "question");
  if (question) {
    items.push({ kind: "agent", leftLabel: question.agent, rightLabel: `${formatAgentDisplayName(question.agent)} tanya`, status: "running" });
    return;
  }
  const running = runningSessions(input.sessions)[0];
  if (running) {
    items.push({
      kind: "agent",
      leftLabel: running.agent,
      rightLabel: formatAgentAction(running.summary),
      status: "running",
    });
    return;
  }
  const err = visibleErrorBadge(input.sessions);
  if (err) {
    items.push({ kind: "agent", leftLabel: err.agent, rightLabel: `${formatAgentDisplayName(err.agent)} error`, status: "error" });
    return;
  }
  const done = visibleDoneBadge(input.sessions, input.nowMs);
  if (done) {
    items.push({ kind: "agent", leftLabel: done.agent, rightLabel: `${formatAgentDisplayName(done.agent)} selesai`, status: "done" });
  }
}

function pushTimer(items: CompactActivity[], input: ActivityInput): void {
  if (!input.modules.timer) return;
  if (input.timer.phase === "finished") {
    items.push({ kind: "timer", leftLabel: "", rightLabel: "Selesai", status: "finished" });
    return;
  }
  if (input.timer.phase === "running" || input.timer.phase === "paused") {
    items.push({
      kind: "timer",
      leftLabel: "",
      rightLabel: formatShort(input.timer.remainingMs),
      status: input.timer.phase,
    });
  }
}

function pushMedia(items: CompactActivity[], input: ActivityInput): void {
  if (!input.modules.media || !input.media.hasSession) return;
  items.push({
    kind: "media",
    leftLabel: "",
    rightLabel: input.media.title || "Media",
    status: input.media.playing ? "playing" : "paused",
    artistLabel: input.media.artist,
    coverDataUrl: input.media.coverDataUrl,
  });
}

const RAW_HOOK_EVENTS = new Set([
  "preinvocation",
  "postinvocation",
  "userpromptsubmit",
  "posttooluse",
  "beforesubmitprompt",
  "afteragentresponse",
  "unknown",
]);

export function formatAgentDisplayName(agent: string): string {
  const key = agent.trim().toLowerCase();
  if (key === "antigravity" || key === "agy") return "Antigravity";
  if (key === "claude-code" || key === "claude") return "Claude Code";
  if (key === "codex") return "Codex";
  if (key === "cursor") return "Cursor";
  if (key === "kiro") return "Kiro";
  if (key === "grok" || key === "grok-build" || key === "grok-cli") return "Grok";
  if (!key) return "AI";
  return key.charAt(0).toUpperCase() + key.slice(1);
}

function formatAgentAction(summary: string): string {
  const clean = summary.trim();
  if (!clean || RAW_HOOK_EVENTS.has(clean.toLowerCase())) {
    return "Berpikir...";
  }
  return clean;
}

function formatShort(remainingMs: number): string {
  const totalSeconds = Math.ceil(remainingMs / 1000);
  const minutes = Math.floor(totalSeconds / 60);
  const seconds = totalSeconds % 60;
  return `${minutes}:${String(seconds).padStart(2, "0")}`;
}
