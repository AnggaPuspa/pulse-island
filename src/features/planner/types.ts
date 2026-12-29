export type DeleteScope = "one" | "future" | "all";
export type ReminderAction = "view" | "snooze" | "dismiss";
export type RrulePreset = "none" | "daily" | "weekdays" | "weekly" | "monthly" | "yearly";

export interface PlannerEventInput {
  id?: string;
  title: string;
  notes: string;
  startLocal: string;
  endLocal: string;
  allDay: boolean;
  rrule?: string | null;
  untilLocal?: string | null;
  remindMinutes?: number | null;
  sourceNoticeId?: string | null;
}

export interface Occurrence {
  eventId: string;
  title: string;
  notes: string;
  start: string;
  end: string;
  allDay: boolean;
  recurring: boolean;
  remindMinutes?: number | null;
}

export interface PlannerTodo {
  id: string;
  text: string;
  day?: string | null;
  done: boolean;
  doneAt?: number | null;
  sort: number;
  externalKind?: string | null;
}

export interface PlannerDay {
  day: string;
  events: Occurrence[];
  todos: PlannerTodo[];
  note?: string | null;
  hasNote: boolean;
}

export interface MonthDayMarker {
  day: string;
  eventCount: number;
  hasMultiDay: boolean;
  hasOpenTodo: boolean;
  hasNote: boolean;
}

export interface CollapsedPlanner {
  kind: "running" | "next" | "todos";
  title: string;
  time?: string | null;
  remainingMin?: number | null;
  count?: number | null;
  targetDay?: string | null;
}

export interface PlannerReminderNotice {
  eventId: string;
  occurrenceLocal: string;
  title: string;
  startLocal: string;
  allDay: boolean;
  missed: boolean;
}
