import type { NoticesSnapshot } from "../features/notices/types";
import type { CompactActivity } from "../features/pill/logic/pill-types";
import type { CollapsedPlanner } from "../features/planner/types";
import { formatCollapsedPlannerLabel } from "../features/planner/viewModel";
import type { AppSettings } from "../features/settings/logic/settings-types";

interface ExtraActivitiesInput {
  settings: AppSettings;
  noticesSnapshot: NoticesSnapshot;
  hasActiveToast: boolean;
  hasPlannerReminder: boolean;
  plannerCollapsed: CollapsedPlanner | null;
  compactMonitor: { label: string; status: "normal" | "warning" | "error" } | null;
}

export function buildExtraActivities(input: ExtraActivitiesInput): CompactActivity[] {
  const extra: CompactActivity[] = [];
  if (input.settings.modules.notices && (input.noticesSnapshot.unreadCount > 0 || input.hasActiveToast)) {
    extra.push({
      kind: "notice",
      leftLabel: "",
      rightLabel: `${input.noticesSnapshot.unreadCount}`,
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
