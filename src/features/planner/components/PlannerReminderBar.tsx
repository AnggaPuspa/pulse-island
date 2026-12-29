import { AppIcon } from "../../../shared/design/icons/AppIcon";
import type { PlannerReminderNotice, ReminderAction } from "../types";

interface PlannerReminderBarProps {
  reminder: PlannerReminderNotice;
  onAction: (action: ReminderAction) => void;
}

export function PlannerReminderBar({ reminder, onAction }: PlannerReminderBarProps) {
  return (
    <div className="pi-plan-reminder" role="alert">
      <div className="pi-plan-reminder-meta">
        <AppIcon name="bell" size={14} className="pi-color-accent" />
        <span className="pi-ellipsis">
          {reminder.title}
          {reminder.missed ? " (terlewat)" : ""}
        </span>
      </div>
      <div className="pi-plan-actions">
        <button type="button" className="pi-chip-mini pi-chip-mini-accent" onClick={() => onAction("view")}>
          Lihat
        </button>
        <button type="button" className="pi-chip-mini" onClick={() => onAction("snooze")}>
          Tunda
        </button>
        <button type="button" className="pi-chip-mini" onClick={() => onAction("dismiss")}>
          Tutup
        </button>
      </div>
    </div>
  );
}
