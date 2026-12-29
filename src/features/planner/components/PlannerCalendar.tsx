import type { WheelEvent } from "react";
import { IconButton } from "../../../shared/design/components/icon-button/IconButton";
import { AppIcon } from "../../../shared/design/icons/AppIcon";
import type { WeekStart } from "../../settings/logic/settings-types";
import type { MonthDayMarker } from "../types";
import { buildMonthGrid, monthTitle, shiftMonth, todayIso, weekdayHeaders } from "../viewModel";

interface PlannerCalendarProps {
  year: number;
  month: number;
  selectedDay: string;
  weekStartsOn: WeekStart;
  markers: MonthDayMarker[];
  onSelectDay: (day: string) => void;
  onChangeMonth: (year: number, month: number) => void;
}

export function PlannerCalendar({
  year,
  month,
  selectedDay,
  weekStartsOn,
  markers,
  onSelectDay,
  onChangeMonth,
}: PlannerCalendarProps) {
  const today = todayIso();
  const cells = buildMonthGrid(year, month, weekStartsOn);
  const markerMap = new Map(markers.map((m) => [m.day, m]));
  const isCurrentMonth =
    year === new Date().getFullYear() && month === new Date().getMonth() + 1;

  const moveMonth = (delta: number) => {
    const next = shiftMonth(year, month, delta);
    onChangeMonth(next.year, next.month);
  };

  const onWheel = (event: WheelEvent<HTMLDivElement>) => {
    if (Math.abs(event.deltaY) < 4) return;
    moveMonth(event.deltaY > 0 ? 1 : -1);
  };

  return (
    <div className="pi-cal" onWheel={onWheel}>
      <div className="pi-cal-head">
        <span className="pi-cal-title">{monthTitle(year, month)}</span>
        <div className="pi-cal-nav">
          {!isCurrentMonth ? (
            <button type="button" className="pi-chip-mini" onClick={() => onSelectDay(today)}>
              Hari ini
            </button>
          ) : null}
          <IconButton label="Bulan sebelumnya" size="peek" onClick={() => moveMonth(-1)}>
            <AppIcon name="chevron-left" size={14} />
          </IconButton>
          <IconButton label="Bulan berikutnya" size="peek" onClick={() => moveMonth(1)}>
            <AppIcon name="chevron-right" size={14} />
          </IconButton>
        </div>
      </div>
      <div className="pi-cal-weekdays">
        {weekdayHeaders(weekStartsOn).map((w) => (
          <span key={w} className="pi-cal-wd">{w}</span>
        ))}
      </div>
      <div className="pi-cal-grid" role="grid" aria-label="Kalender bulan">
        {cells.map((cell) => {
          const mk = markerMap.get(cell.iso);
          const isToday = cell.iso === today;
          const isSelected = cell.iso === selectedDay;
          const cls = [
            "pi-cal-cell",
            "pi-tabular",
            !cell.inMonth ? "pi-cal-cell-muted" : "",
            isToday ? "pi-cal-cell-today" : "",
            isSelected ? "pi-cal-cell-selected" : "",
          ]
            .filter(Boolean)
            .join(" ");
          return (
            <button
              key={cell.iso}
              type="button"
              className={cls}
              onClick={() => onSelectDay(cell.iso)}
              aria-pressed={isSelected}
            >
              <span className="pi-cal-day">{cell.dayNumber}</span>
              <span className="pi-cal-marks" aria-hidden="true">
                {mk && mk.eventCount > 0 ? <span className="pi-cal-dot" /> : null}
                {mk?.hasOpenTodo ? <span className="pi-cal-ring" /> : null}
                {mk?.hasNote ? <span className="pi-cal-dash" /> : null}
              </span>
              {mk?.hasMultiDay ? <span className="pi-cal-span" aria-hidden="true" /> : null}
            </button>
          );
        })}
      </div>
    </div>
  );
}
