import type { WeekStart } from "../settings/logic/settings-types";
import type { CollapsedPlanner, Occurrence, RrulePreset } from "./types";

export interface CalendarCell {
  iso: string;
  dayNumber: number;
  inMonth: boolean;
}

export interface EventTiming {
  state: "allday" | "ended" | "live" | "upcoming";
  startHm: string;
  endHm: string;
  subtitle: string | null;
}

export function formatIsoDay(date: Date): string {
  const y = date.getFullYear();
  const m = String(date.getMonth() + 1).padStart(2, "0");
  const d = String(date.getDate()).padStart(2, "0");
  return `${y}-${m}-${d}`;
}

export function todayIso(): string {
  return formatIsoDay(new Date());
}

export function buildMonthGrid(year: number, month: number, weekStartsOn: WeekStart): CalendarCell[] {
  const first = new Date(year, month - 1, 1);
  const startDow = first.getDay();
  const offset = weekStartsOn === "monday" ? (startDow + 6) % 7 : startDow;
  const start = new Date(year, month - 1, 1 - offset);
  const cells: CalendarCell[] = [];
  for (let i = 0; i < 42; i++) {
    const d = new Date(start.getFullYear(), start.getMonth(), start.getDate() + i);
    cells.push({
      iso: formatIsoDay(d),
      dayNumber: d.getDate(),
      inMonth: d.getMonth() === month - 1 && d.getFullYear() === year,
    });
  }
  return cells;
}

export function shiftMonth(year: number, month: number, delta: number): { year: number; month: number } {
  const d = new Date(year, month - 1 + delta, 1);
  return { year: d.getFullYear(), month: d.getMonth() + 1 };
}

export function weekdayHeaders(weekStartsOn: WeekStart): string[] {
  return weekStartsOn === "monday"
    ? ["Sn", "Sl", "Rb", "Km", "Jm", "Sb", "Mg"]
    : ["Mg", "Sn", "Sl", "Rb", "Km", "Jm", "Sb"];
}

export function monthTitle(year: number, month: number): string {
  return new Date(year, month - 1, 1).toLocaleDateString("id-ID", {
    month: "long",
    year: "numeric",
  });
}

export function formatDayHeader(isoDay: string): string {
  const [y, m, d] = isoDay.split("-").map(Number);
  if (!y || !m || !d) return isoDay;
  return new Date(y, m - 1, d).toLocaleDateString("id-ID", {
    weekday: "short",
    day: "numeric",
    month: "short",
  });
}

export function buildRrule(preset: RrulePreset): string | null {
  if (preset === "daily") return "FREQ=DAILY";
  if (preset === "weekdays") return "FREQ=WEEKLY;BYDAY=MO,TU,WE,TH,FR";
  if (preset === "weekly") return "FREQ=WEEKLY";
  if (preset === "monthly") return "FREQ=MONTHLY";
  if (preset === "yearly") return "FREQ=YEARLY";
  return null;
}

export function parseRrulePreset(rrule?: string | null): RrulePreset {
  if (!rrule) return "none";
  const upper = rrule.toUpperCase();
  if (upper.includes("BYDAY=MO,TU,WE,TH,FR")) return "weekdays";
  if (upper.includes("FREQ=DAILY")) return "daily";
  if (upper.includes("FREQ=WEEKLY")) return "weekly";
  if (upper.includes("FREQ=MONTHLY")) return "monthly";
  if (upper.includes("FREQ=YEARLY")) return "yearly";
  return "none";
}

export function formatTimeRange(start: string, end: string, allDay: boolean): string {
  if (allDay) return "Seharian";
  const s = start.includes("T") ? start.split("T")[1].slice(0, 5) : start;
  const e = end.includes("T") ? end.split("T")[1].slice(0, 5) : end;
  return `${s}–${e}`;
}

export function formatRemindLabel(minutes?: number | null): string | null {
  if (minutes === null || minutes === undefined) return null;
  if (minutes === 0) return "Saat mulai";
  if (minutes < 60) return `${minutes} mnt sebelum`;
  if (minutes === 60) return "1 jam sebelum";
  if (minutes === 1440) return "1 hari sebelum";
  return `${Math.round(minutes / 60)} jam sebelum`;
}

export function describeEventTiming(occ: Occurrence, nowMs: number): EventTiming {
  if (occ.allDay) {
    return { state: "allday", startHm: "Seharian", endHm: "", subtitle: null };
  }
  const startHm = occ.start.includes("T") ? occ.start.split("T")[1].slice(0, 5) : occ.start;
  const endHm = occ.end.includes("T") ? occ.end.split("T")[1].slice(0, 5) : occ.end;
  const startMs = parseLocalIsoMs(occ.start);
  const endMs = parseLocalIsoMs(occ.end);
  if (startMs === null || endMs === null) {
    return { state: "upcoming", startHm, endHm, subtitle: null };
  }
  if (nowMs >= endMs) {
    return { state: "ended", startHm, endHm, subtitle: "Selesai" };
  }
  if (nowMs >= startMs) {
    const leftMin = Math.max(1, Math.ceil((endMs - nowMs) / 60_000));
    return {
      state: "live",
      startHm,
      endHm,
      subtitle: `Berlangsung · sisa ${formatDuration(leftMin)}`,
    };
  }
  const untilMin = Math.ceil((startMs - nowMs) / 60_000);
  const subtitle = untilMin <= 18 * 60 ? `Dalam ${formatDuration(untilMin)}` : null;
  return { state: "upcoming", startHm, endHm, subtitle };
}

function parseLocalIsoMs(iso: string): number | null {
  const [datePart, timePart] = iso.split("T");
  if (!datePart || !timePart) return null;
  const [y, m, d] = datePart.split("-").map(Number);
  const [hh, mm] = timePart.split(":").map(Number);
  if (!y || !m || !d || Number.isNaN(hh) || Number.isNaN(mm)) return null;
  return new Date(y, m - 1, d, hh, mm).getTime();
}

function formatDuration(mins: number): string {
  if (mins < 60) return `${mins} mnt`;
  const h = Math.floor(mins / 60);
  const rem = mins % 60;
  return rem === 0 ? `${h} jam` : `${h} jam ${rem} mnt`;
}

export function formatCollapsedPlannerLabel(item: CollapsedPlanner): string {
  if (item.kind === "running") {
    return item.remainingMin ? `${item.title} · ${item.remainingMin}m` : item.title;
  }
  if (item.kind === "next") {
    return item.time ? `${item.time} ${item.title}` : item.title;
  }
  return `${item.count ?? 0} to-do`;
}

export function isDay31(isoLocal: string): boolean {
  const datePart = isoLocal.split("T")[0] ?? "";
  return datePart.endsWith("-31");
}
