import type { LiveCallSnapshot, NoticeItem, NoticesSnapshot } from "../features/notices/types";
import type { CompactActivity } from "../features/pill/logic/pill-types";
import type { CollapsedPlanner } from "../features/planner/types";
import { formatCollapsedPlannerLabel } from "../features/planner/viewModel";
import type { AppSettings } from "../features/settings/logic/settings-types";

interface ExtraActivitiesInput {
  settings: AppSettings;
  noticesSnapshot: NoticesSnapshot;
  liveCall: LiveCallSnapshot;
  callElapsedSec: number;
  hasActiveToast: boolean;
  hasPlannerReminder: boolean;
  plannerCollapsed: CollapsedPlanner | null;
  compactMonitor: { label: string; status: "normal" | "warning" | "error" } | null;
}

export function buildExtraActivities(input: ExtraActivitiesInput): CompactActivity[] {
  const extra: CompactActivity[] = [];
  if (input.settings.modules.notices && input.liveCall.active) {
    extra.push({
      kind: "call",
      leftLabel: input.liveCall.appName || "Panggilan",
      rightLabel: formatCallDuration(input.callElapsedSec),
      status: "running",
    });
  }
  if (input.settings.modules.notices && (input.noticesSnapshot.unreadCount > 0 || input.hasActiveToast)) {
    const aiLabel = detectAiNoticeLabel(input.noticesSnapshot.items);
    extra.push({
      kind: "notice",
      leftLabel: "",
      rightLabel: aiLabel ?? `${input.noticesSnapshot.unreadCount}`,
      status: "running",
    });
  }
  if (input.settings.modules.planner && input.hasPlannerReminder) {
    extra.push({
      kind: "planner",
      leftLabel: "",
      rightLabel: "Pengingat",
      status: "warning",
    });
  } else if (
    input.settings.modules.planner
    && input.plannerCollapsed
    && input.settings.planner.showInCollapsed
  ) {
    extra.push({
      kind: "planner",
      leftLabel: "",
      rightLabel: formatCollapsedPlannerLabel(input.plannerCollapsed),
      status: "running",
    });
  }
  if (input.compactMonitor) {
    extra.push({
      kind: "monitor",
      leftLabel: "",
      rightLabel: input.compactMonitor.label,
      status:
        input.compactMonitor.status === "error"
          ? "error"
          : input.compactMonitor.status === "warning"
            ? "warning"
            : "running",
    });
  }
  return extra;
}

const AI_NOTICE_MATCHERS: ReadonlyArray<{ needle: string; label: string }> = [
  { needle: "antigravity", label: "Antigravity" },
  { needle: "codex", label: "Codex" },
  { needle: "kiro", label: "Kiro" },
  { needle: "claude", label: "Claude Code" },
  { needle: "cursor", label: "Cursor" },
  { needle: "grok", label: "Grok" },
];

export function detectAiNoticeLabel(items: readonly NoticeItem[]): string | null {
  for (const item of items) {
    if (item.read) continue;
    const origin = `${item.appName} ${item.appId}`.toLowerCase();
    const matched = AI_NOTICE_MATCHERS.find((m) => origin.includes(m.needle));
    if (!matched && item.source !== "agent") continue;
    const aiName = matched?.label ?? (item.appName.trim() || "AI");
    const text = `${item.title} ${item.body}`.toLowerCase();
    if (text.includes("error") || text.includes("fail") || text.includes("gagal")) {
      return `${aiName} error`;
    }
    if (text.includes("approval") || text.includes("permission") || text.includes("izin")) {
      return `${aiName} perlu izin`;
    }
    return `${aiName} selesai`;
  }
  return null;
}

function formatCallDuration(totalSec: number): string {
  const safe = Math.max(0, Math.floor(totalSec));
  const hours = Math.floor(safe / 3600);
  const minutes = Math.floor((safe % 3600) / 60);
  const seconds = safe % 60;
  const pad = (n: number) => String(n).padStart(2, "0");
  return hours > 0 ? `${hours}:${pad(minutes)}:${pad(seconds)}` : `${pad(minutes)}:${pad(seconds)}`;
}
