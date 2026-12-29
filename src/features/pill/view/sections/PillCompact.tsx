import type { MouseEvent } from "react";
import { StatusDot } from "../../../../shared/design/components/status-dot/StatusDot";
import { AppIcon } from "../../../../shared/design/icons/AppIcon";
import type { CompactActivity } from "../../logic/pill-types";

interface PillCompactProps {
  activities: CompactActivity[];
  onTimerBreak?: () => void;
  onTimerContinue?: () => void;
}

export function PillCompact({ activities, onTimerBreak, onTimerContinue }: PillCompactProps) {
  const primary = activities[0];
  const secondary = activities[1];
  if (!primary) return null;
  if (!secondary) {
    return (
      <div className="pi-compact pi-capsule">
        <PrimarySlot activity={primary} onTimerBreak={onTimerBreak} onTimerContinue={onTimerContinue} />
      </div>
    );
  }
  return (
    <div className="pi-compact-duo">
      <div className="pi-capsule pi-capsule-secondary" aria-label={secondary.rightLabel}>
        <ActivityVisual activity={secondary} />
      </div>
      <div className="pi-compact pi-capsule pi-capsule-primary">
        <PrimarySlot activity={primary} onTimerBreak={onTimerBreak} onTimerContinue={onTimerContinue} />
      </div>
    </div>
  );
}

function PrimarySlot({
  activity,
  onTimerBreak,
  onTimerContinue,
}: {
  activity: CompactActivity;
  onTimerBreak?: () => void;
  onTimerContinue?: () => void;
}) {
  if (activity.kind === "timer" && activity.status === "finished") {
    return (
      <div className="pi-compact-finished">
        <span className="pi-compact-lead">
          <AppIcon name="timer" size={16} className="pi-color-accent" />
          <span className="pi-compact-text">Selesai</span>
        </span>
        <span className="pi-compact-actions">
          <button type="button" className="pi-chip-mini" onClick={stopThen(onTimerBreak)}>
            Istirahat 5m
          </button>
          <button type="button" className="pi-chip-mini pi-chip-mini-accent" onClick={stopThen(onTimerContinue)}>
            Lanjut
          </button>
        </span>
      </div>
    );
  }
  return (
    <>
      <span className="pi-compact-lead">
        <ActivityVisual activity={activity} />
      </span>
      <ActivityTrailing activity={activity} />
    </>
  );
}

function ActivityVisual({ activity }: { activity: CompactActivity }) {
  if (activity.kind === "media") {
    return activity.coverDataUrl ? (
      <img src={activity.coverDataUrl} alt="" className="pi-cover-mini" />
    ) : (
      <AppIcon name="music" size={16} />
    );
  }
  if (activity.kind === "agent") {
    if (activity.status === "warning") return <AppIcon name="alert-triangle" size={16} className="pi-color-warning" />;
    if (activity.status === "done") return <AppIcon name="check-circle" size={16} className="pi-color-done" />;
    if (activity.status === "error") return <AppIcon name="alert-circle" size={16} className="pi-color-error" />;
    return <AppIcon name="bot" size={16} />;
  }
  if (activity.kind === "timer") {
    return <AppIcon name="timer" size={16} />;
  }
  if (activity.kind === "planner") {
    return <AppIcon name="calendar" size={16} />;
  }
  if (activity.kind === "notice") {
    return <AppIcon name="bell" size={16} className="pi-color-accent" />;
  }
  if (activity.kind === "monitor") {
    const cls = activity.status === "error" ? "pi-color-error" : activity.status === "warning" ? "pi-color-warning" : "";
    return <AppIcon name="activity" size={16} className={cls} />;
  }
  return <StatusDot status={activity.status === "warning" ? "warning" : "error"} />;
}

function ActivityTrailing({ activity }: { activity: CompactActivity }) {
  if (activity.kind === "media") {
    const playing = activity.status === "playing";
    return (
      <span className="pi-compact-media-right">
        <span className="pi-compact-text">{activity.rightLabel}</span>
        <span className={playing ? "pi-eq pi-eq-playing" : "pi-eq"} aria-hidden="true">
          <span />
          <span />
          <span />
          <span />
        </span>
      </span>
    );
  }
  if (activity.kind === "agent" && activity.status === "running") {
    return (
      <span className="pi-compact-trail">
        <span className="pi-spinner" aria-hidden="true" />
        <span className="pi-compact-text">{activity.rightLabel}</span>
      </span>
    );
  }
  const tabular = activity.kind === "timer" || activity.kind === "monitor" || activity.kind === "planner"
    ? "pi-compact-text pi-tabular"
    : "pi-compact-text";
  return <span className={tabular}>{activity.rightLabel}</span>;
}

function stopThen(action?: () => void) {
  return (event: MouseEvent<HTMLButtonElement>) => {
    event.stopPropagation();
    action?.();
  };
}
