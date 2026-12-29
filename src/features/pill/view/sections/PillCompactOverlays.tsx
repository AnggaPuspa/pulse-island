import type { MouseEvent } from "react";
import { AppIcon } from "../../../../shared/design/icons/AppIcon";
import type { PendingRequest } from "../../../agent-activity/logic/agent-types";
import type { NoticeItem } from "../../../notices/types";
import { appInitial } from "../../../notices/viewModel";
import type { PlannerReminderNotice, ReminderAction } from "../../../planner/types";

interface CompactApprovalBarProps {
  agent: string;
  request: PendingRequest;
  onAnswer?: (id: string, key: string) => void;
  onHandBack?: (id: string) => void;
}

export function CompactApprovalBar({ agent, request, onAnswer, onHandBack }: CompactApprovalBarProps) {
  return (
    <div className="pi-compact-approval pi-capsule" onClick={stopOnly}>
      <div className="pi-compact-approval-head">
        <AppIcon name="alert-triangle" size={14} className="pi-color-warning" />
        <span className="pi-compact-text">{agent} · {request.toolName}</span>
        <span className="pi-caption pi-text-muted pi-ellipsis pi-compact-approval-detail">
          {request.detail}
        </span>
      </div>
      <div className="pi-compact-approval-actions">
        <button
          type="button"
          className="pi-chip-mini pi-chip-mini-accent"
          onClick={stopThen(() => onAnswer?.(request.id, "allow"))}
        >
          Izinkan
        </button>
        <button
          type="button"
          className="pi-chip-mini"
          onClick={stopThen(() => onAnswer?.(request.id, "deny"))}
        >
          Tolak
        </button>
        <button
          type="button"
          className="pi-chip-mini"
          onClick={stopThen(() => onHandBack?.(request.id))}
        >
          Tangani
        </button>
      </div>
    </div>
  );
}

interface CompactReminderBarProps {
  reminder: PlannerReminderNotice;
  onAction?: (action: ReminderAction) => void;
}

export function CompactReminderBar({ reminder, onAction }: CompactReminderBarProps) {
  const timeText = reminder.startLocal.includes("T")
    ? reminder.startLocal.split("T")[1]
    : "Sepanjang hari";
  return (
    <div className="pi-compact-approval pi-capsule" role="status" onClick={stopOnly}>
      <div className="pi-compact-approval-head">
        <AppIcon name="bell" size={14} className="pi-color-accent" />
        <span className="pi-compact-text">{reminder.title}</span>
        <span className="pi-caption pi-text-muted pi-tabular pi-compact-approval-detail">
          {reminder.missed ? "Terlewat" : timeText}
        </span>
      </div>
      <div className="pi-compact-approval-actions">
        <button
          type="button"
          className="pi-chip-mini pi-chip-mini-accent"
          onClick={stopThen(() => onAction?.("view"))}
        >
          Lihat
        </button>
        <button
          type="button"
          className="pi-chip-mini"
          onClick={stopThen(() => onAction?.("snooze"))}
        >
          Tunda
        </button>
        <button
          type="button"
          className="pi-icon-mini"
          aria-label="Tutup pengingat"
          onClick={stopThen(() => onAction?.("dismiss"))}
        >
          <AppIcon name="x" size={14} />
        </button>
      </div>
    </div>
  );
}

interface CompactNoticeToastProps {
  item: NoticeItem;
  showAppIcon: boolean;
  onOpen: () => void;
  onDismiss: () => void;
}

export function CompactNoticeToast({ item, showAppIcon, onOpen, onDismiss }: CompactNoticeToastProps) {
  return (
    <div className="pi-compact-toast pi-capsule" role="status">
      <button type="button" className="pi-compact-toast-main" onClick={stopThen(onOpen)}>
        {showAppIcon && item.iconPng ? (
          <img src={item.iconPng} alt="" className="pi-notice-icon-sm" />
        ) : showAppIcon ? (
          <span className="pi-notice-initial-sm">{appInitial(item.appName)}</span>
        ) : (
          <AppIcon name="bell" size={14} className="pi-color-accent" />
        )}
        <span className="pi-compact-toast-text">
          <span className="pi-compact-text">{item.title || item.appName}</span>
          {item.body ? <span className="pi-caption pi-text-muted pi-ellipsis">{item.body}</span> : null}
        </span>
      </button>
      <button
        type="button"
        className="pi-icon-mini"
        aria-label="Tutup notifikasi"
        onClick={stopThen(onDismiss)}
      >
        <AppIcon name="x" size={14} />
      </button>
    </div>
  );
}

function stopOnly(event: MouseEvent<HTMLElement>) {
  event.stopPropagation();
}

function stopThen(action?: () => void) {
  return (event: MouseEvent<HTMLButtonElement>) => {
    event.stopPropagation();
    action?.();
  };
}
