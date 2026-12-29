import type { KeyboardEvent } from "react";
import { AppIcon } from "../../../shared/design/icons/AppIcon";
import type { Occurrence } from "../types";
import { describeEventTiming, formatRemindLabel } from "../viewModel";

interface PlannerEventTimelineProps {
  events: Occurrence[];
  nowMs: number;
  onDelete: (occ: Occurrence) => void;
}

export function PlannerEventTimeline({ events, nowMs, onDelete }: PlannerEventTimelineProps) {
  if (events.length === 0) {
    return (
      <div className="pi-tl-empty">
        <span className="pi-caption pi-text-tertiary">Tidak ada event hari ini.</span>
      </div>
    );
  }

  return (
    <ul className="pi-list pi-tl-list">
      {events.map((occ) => {
        const timing = describeEventTiming(occ, nowMs);
        const remind = timing.state === "upcoming" ? formatRemindLabel(occ.remindMinutes) : null;
        const ended = timing.state === "ended";
        const live = timing.state === "live";

        return (
          <li
            key={`${occ.eventId}-${occ.start}`}
            className={ended ? "pi-tl-row pi-tl-row-ended" : "pi-tl-row"}
          >
            <div className="pi-tl-time pi-tabular">
              <span className={ended || timing.state === "allday" ? "pi-tl-time-muted" : "pi-tl-time-main"}>
                {timing.startHm}
              </span>
              {timing.endHm ? <span className="pi-tl-time-end">{timing.endHm}</span> : null}
            </div>

            <span className={ended ? "pi-tl-bar pi-tl-bar-ended" : "pi-tl-bar"} aria-hidden="true" />

            <div className="pi-tl-body">
              <span className={ended ? "pi-tl-title pi-tl-title-ended pi-ellipsis" : "pi-tl-title pi-ellipsis"}>
                {occ.title}
              </span>
              {timing.subtitle || remind || occ.recurring ? (
                <div className={live ? "pi-tl-sub pi-tl-sub-live" : "pi-tl-sub"}>
                  {timing.subtitle ? <span>{timing.subtitle}</span> : null}
                  {remind ? (
                    <span className="pi-tl-remind">
                      {timing.subtitle ? "· " : ""}
                      <AppIcon name="bell" size={14} className="pi-tl-bell" />
                      <span>{remind}</span>
                    </span>
                  ) : null}
                  {occ.recurring ? (
                    <span>{timing.subtitle || remind ? "· berulang" : "Berulang"}</span>
                  ) : null}
                </div>
              ) : null}
            </div>

            <button
              type="button"
              className="pi-icon-mini pi-tl-del"
              title={`Hapus ${occ.title}`}
              aria-label={`Hapus ${occ.title}`}
              onClick={() => onDelete(occ)}
            >
              <AppIcon name="trash" size={14} />
            </button>
          </li>
        );
      })}
    </ul>
  );
}

export function PlannerQuickAddBar({
  value,
  onChange,
  onSubmit,
  onOpenEditor,
}: {
  value: string;
  onChange: (value: string) => void;
  onSubmit: () => void;
  onOpenEditor: () => void;
}) {
  const onKeyDown = (e: KeyboardEvent<HTMLInputElement>) => {
    if (e.key === "Enter") {
      e.preventDefault();
      onSubmit();
    }
  };
  return (
    <div className="pi-plan-quickbar">
      <button
        type="button"
        className="pi-icon-mini"
        title="Buka editor event lengkap"
        aria-label="Buka editor event lengkap"
        onClick={onOpenEditor}
      >
        <AppIcon name="plus" size={14} />
      </button>
      <input
        className="pi-plan-quick-input"
        placeholder="Tambah event..."
        aria-label="Tambah event cepat"
        value={value}
        onChange={(e) => onChange(e.target.value)}
        onKeyDown={onKeyDown}
      />
      <button
        type="button"
        className="pi-plan-quick-detail"
        title="Atur jam, pengulangan, dan pengingat"
        onClick={onOpenEditor}
      >
        Detail
      </button>
    </div>
  );
}
