import type { WeekStart } from "../settings/logic/settings-types";
import type { CollapsedPlanner, RrulePreset } from "./types";

export interface CalendarCell {
  iso: string;
  dayNumber: number;
  inMonth: boolean;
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
  const startDow = first.getDay(); // 0=Sun..6=Sat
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
  if (allDay) return "Sepanjang hari";
  const s = start.includes("T") ? start.split("T")[1].slice(0, 5) : start;
  const e = end.includes("T") ? end.split("T")[1].slice(0, 5) : end;
  return `${s}–${e}`;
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
