import type { MouseEvent } from "react";
import { AppIcon } from "../../../../shared/design/icons/AppIcon";
import type { PendingRequest } from "../../../agent-activity/logic/agent-types";
import type { NoticeItem } from "../../../notices/types";
import type { PlannerReminderNotice, ReminderAction } from "../../../planner/types";
import type { CompactActivity, PanelTab } from "../../logic/pill-types";
import { CompactApprovalBar, CompactReminderBar } from "./PillCompactOverlays";
import { ActivityTrailing, ActivityVisual } from "./PillCompactVisuals";
import { CompactIncomingCallCard, CompactRichToast } from "./PillNoticeOverlays";

interface PillCompactProps {
  activities: CompactActivity[];
  unreadNotices?: NoticeItem[];
  showNoticeAppIcon?: boolean;
  activeToast?: NoticeItem | null;
  pendingApproval?: { agent: string; request: PendingRequest } | null;
  plannerReminder?: PlannerReminderNotice | null;
  onDismissToast?: () => void;
  onToastHover?: (hovered: boolean) => void;
  onCopyOtp?: (id: string) => void;
  onOpenNoticeApp?: (appId: string) => void;
  onMarkNoticeRead?: (id: string) => void;
  onRemoveNotice?: (id: string) => void;
  onReminderAction?: (action: ReminderAction) => void;
  onOpenTab?: (tab: PanelTab) => void;
  onAgentAnswer?: (id: string, key: string) => void;
  onAgentHandBack?: (id: string) => void;
  onTimerBreak?: () => void;
  onTimerContinue?: () => void;
  onTimerDismiss?: () => void;
}

export function PillCompact(props: PillCompactProps) {
  if (props.pendingApproval) {
    return (
      <CompactApprovalBar
        agent={props.pendingApproval.agent}
        request={props.pendingApproval.request}
        onAnswer={props.onAgentAnswer}
        onHandBack={props.onAgentHandBack}
      />
    );
  }
  if (props.plannerReminder) {
    return (
      <CompactReminderBar
        reminder={props.plannerReminder}
        onAction={props.onReminderAction}
      />
    );
  }
  if (props.activeToast) {
    const item = props.activeToast;
    const showIcon = props.showNoticeAppIcon ?? true;
    const dismiss = () => props.onDismissToast?.();
    if (item.kind === "call") {
      return (
        <CompactIncomingCallCard
          item={item}
          showAppIcon={showIcon}
          onOpenApp={() => { if (item.appId) props.onOpenNoticeApp?.(item.appId); dismiss(); }}
          onDecline={() => { props.onRemoveNotice?.(item.id); dismiss(); }}
        />
      );
    }
    return (
      <CompactRichToast
        item={item}
        showAppIcon={showIcon}
        onOpen={() => { dismiss(); props.onOpenTab?.("notices"); }}
        onDismiss={dismiss}
        onHoverChange={props.onToastHover}
        onCopyOtp={props.onCopyOtp}
        onOpenApp={props.onOpenNoticeApp}
        onMarkRead={props.onMarkNoticeRead}
      />
    );
  }
  const primary = props.activities[0];
  const secondary = props.activities[1];
  if (!primary) return null;
  const unreadNotices = props.unreadNotices ?? [];
  const showIcon = props.showNoticeAppIcon ?? true;
  const isFinished = primary.kind === "timer" && primary.status === "finished";
  const primaryCls = isFinished
    ? "pi-compact pi-capsule pi-capsule-primary pi-compact-finished-capsule"
    : "pi-compact pi-capsule pi-capsule-primary";
  if (!secondary) {
    return (
      <div className={isFinished ? "pi-compact pi-capsule pi-compact-finished-capsule" : "pi-compact pi-capsule"}>
        <PrimarySlot
          activity={primary}
          unreadNotices={unreadNotices}
          showNoticeAppIcon={showIcon}
          onOpenTab={props.onOpenTab}
          onTimerBreak={props.onTimerBreak}
          onTimerContinue={props.onTimerContinue}
          onTimerDismiss={props.onTimerDismiss}
        />
      </div>
    );
  }
  return (
    <div className="pi-compact-duo">
      <div className={primaryCls} onClick={slotClickHandler(primary.kind, props.onOpenTab)}>
        <PrimarySlot
          activity={primary}
          unreadNotices={unreadNotices}
          showNoticeAppIcon={showIcon}
          onOpenTab={props.onOpenTab}
          onTimerBreak={props.onTimerBreak}
          onTimerContinue={props.onTimerContinue}
          onTimerDismiss={props.onTimerDismiss}
        />
      </div>
      <div
        className="pi-capsule pi-capsule-secondary"
        aria-label={secondary.rightLabel}
        onClick={slotClickHandler(secondary.kind, props.onOpenTab)}
      >
        <ActivityVisual
          activity={secondary}
          unreadNotices={unreadNotices}
          showNoticeAppIcon={showIcon}
        />
      </div>
    </div>
  );
}

function PrimarySlot({
  activity,
  unreadNotices,
  showNoticeAppIcon,
  onOpenTab,
  onTimerBreak,
  onTimerContinue,
  onTimerDismiss,
}: {
  activity: CompactActivity;
  unreadNotices: NoticeItem[];
  showNoticeAppIcon: boolean;
  onOpenTab?: (tab: PanelTab) => void;
  onTimerBreak?: () => void;
  onTimerContinue?: () => void;
  onTimerDismiss?: () => void;
}) {
  if (activity.kind === "timer" && activity.status === "finished") {
    return (
      <div className="pi-compact-finished">
        <span className="pi-compact-lead">
          <AppIcon name="timer" size={16} className="pi-color-accent" />
          <span className="pi-compact-text">Timer selesai</span>
        </span>
        <span className="pi-compact-actions">
          <button type="button" className="pi-chip-mini" onClick={stopThen(onTimerBreak)}>
            Istirahat 5m
          </button>
          <button type="button" className="pi-chip-mini pi-chip-mini-accent" onClick={stopThen(onTimerContinue)}>
            Lanjut
          </button>
          {onTimerDismiss ? (
            <button type="button" className="pi-icon-mini" aria-label="Tutup timer" onClick={stopThen(onTimerDismiss)}>
              <AppIcon name="x" size={14} />
            </button>
          ) : null}
        </span>
      </div>
    );
  }
  return (
    <div className="pi-compact-slot-hit" onClick={slotClickHandler(activity.kind, onOpenTab)}>
      <span className="pi-compact-lead">
        <ActivityVisual
          activity={activity}
          unreadNotices={unreadNotices}
          showNoticeAppIcon={showNoticeAppIcon}
        />
      </span>
      <ActivityTrailing activity={activity} />
    </div>
  );
}

function slotClickHandler(kind: CompactActivity["kind"], onOpenTab?: (tab: PanelTab) => void) {
  if (!onOpenTab) return undefined;
  const target: PanelTab | null = kind === "agent" ? "ai" : kind === "notice" ? "notices" : kind === "planner" ? "planner" : null;
  if (!target) return undefined;
  return (event: MouseEvent<HTMLElement>) => {
    event.stopPropagation();
    onOpenTab(target);
  };
}

function stopThen(action?: () => void) {
  return (event: MouseEvent<HTMLButtonElement>) => {
    event.stopPropagation();
    action?.();
  };
}
