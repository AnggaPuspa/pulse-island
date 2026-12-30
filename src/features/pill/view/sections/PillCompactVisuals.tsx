import { StatusDot } from "../../../../shared/design/components/status-dot/StatusDot";
import { AppIcon } from "../../../../shared/design/icons/AppIcon";
import type { NoticeItem } from "../../../notices/types";
import { appInitial, unreadStack } from "../../../notices/viewModel";
import type { CompactActivity } from "../../logic/pill-types";

export function ActivityVisual({
  activity,
  unreadNotices,
  showNoticeAppIcon,
  compactSlot = "primary",
}: {
  activity: CompactActivity;
  unreadNotices: NoticeItem[];
  showNoticeAppIcon: boolean;
  compactSlot?: "primary" | "secondary";
}) {
  if (activity.kind === "media") {
    return activity.coverDataUrl ? (
      <img src={activity.coverDataUrl} alt="" className="pi-cover-mini" />
    ) : (
      <AppIcon name="music" size={16} />
    );
  }
  if (activity.kind === "call") {
    if (compactSlot === "secondary") {
      return (
        <span className="pi-voice-wave pi-voice-wave-mini" aria-hidden="true">
          <span /><span /><span />
        </span>
      );
    }
    return (
      <span className="pi-live-call-lead">
        <span className="pi-live-call-badge" aria-hidden="true">
          <AppIcon name="phone" size={14} className="pi-color-done" />
        </span>
        <span className="pi-compact-text pi-ellipsis">{activity.leftLabel}</span>
      </span>
    );
  }
  if (activity.kind === "agent") {
    if (activity.status === "warning") return <AppIcon name="alert-triangle" size={16} className="pi-color-warning" />;
    if (activity.status === "done") return <AppIcon name="check-circle" size={16} className="pi-color-done" />;
    if (activity.status === "error") return <AppIcon name="alert-circle" size={16} className="pi-color-error" />;
    return <AppIcon name="bot" size={16} />;
  }
  if (activity.kind === "timer") return <AppIcon name="timer" size={16} className="pi-color-accent" />;
  if (activity.kind === "planner") return <AppIcon name="calendar" size={16} />;
  if (activity.kind === "notice") {
    const stack = unreadStack(unreadNotices, compactSlot === "secondary" ? 1 : 3);
    if (stack.length === 0 || !showNoticeAppIcon) {
      return <AppIcon name="bell" size={16} className="pi-color-accent" />;
    }
    return (
      <span className="pi-notice-stack">
        {stack.map((item) => (
          <span key={item.id} className="pi-notice-stack-chip">
            {item.iconPng ? (
              <img src={item.iconPng} alt="" className="pi-notice-stack-img" />
            ) : (
              <span className="pi-notice-stack-initial">{appInitial(item.appName)}</span>
            )}
          </span>
        ))}
      </span>
    );
  }
  if (activity.kind === "monitor") {
    const cls = activity.status === "error" ? "pi-color-error" : activity.status === "warning" ? "pi-color-warning" : "";
    return <AppIcon name="activity" size={16} className={cls} />;
  }
  return <StatusDot status={activity.status === "warning" ? "warning" : "error"} />;
}

export function ActivityTrailing({ activity }: { activity: CompactActivity }) {
  if (activity.kind === "media") {
    const playing = activity.status === "playing";
    return (
      <span className="pi-compact-media-right">
        <span className="pi-compact-text">{activity.rightLabel}</span>
        <span className={playing ? "pi-eq pi-eq-playing" : "pi-eq"} aria-hidden="true">
          <span /><span /><span /><span />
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
  if (activity.kind === "call") {
    return (
      <span className="pi-live-call-trail">
        <span className="pi-voice-wave" aria-hidden="true">
          <span /><span /><span /><span /><span />
        </span>
        <span className="pi-compact-text pi-tabular pi-color-done">{activity.rightLabel}</span>
      </span>
    );
  }
  const tabular =
    activity.kind === "timer"
    || activity.kind === "monitor"
    || activity.kind === "planner"
    || activity.kind === "notice"
      ? "pi-compact-text pi-tabular"
      : "pi-compact-text";
  return <span className={tabular}>{activity.rightLabel}</span>;
}
