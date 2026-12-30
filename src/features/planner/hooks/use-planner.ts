import { listen } from "@tauri-apps/api/event";
import { useCallback, useEffect, useState } from "react";
import { invokeCommand } from "../../../shared/tauri/invoke-command";
import { isTauriRuntime } from "../../../shared/tauri/is-tauri-runtime";
import type {
  CollapsedPlanner,
  DeleteScope,
  MonthDayMarker,
  PlannerDay,
  PlannerEventInput,
  PlannerReminderNotice,
  ReminderAction,
} from "../types";
import { todayIso } from "../viewModel";

const EMPTY_DAY: PlannerDay = { day: todayIso(), events: [], todos: [], note: null, hasNote: false };

export function usePlanner(enabled: boolean) {
  const today = todayIso();
  const [selectedDay, setSelectedDay] = useState<string>(today);
  const [viewYear, setViewYear] = useState<number>(() => new Date().getFullYear());
  const [viewMonth, setViewMonth] = useState<number>(() => new Date().getMonth() + 1);
  const [markers, setMarkers] = useState<MonthDayMarker[]>([]);
  const [dayData, setDayData] = useState<PlannerDay>(EMPTY_DAY);
  const [collapsed, setCollapsed] = useState<CollapsedPlanner | null>(null);
  const [reminder, setReminder] = useState<PlannerReminderNotice | null>(null);

  const refresh = useCallback(async () => {
    if (!isTauriRuntime() || !enabled) {
      setCollapsed(null);
      return;
    }
    const [m, d, c] = await Promise.all([
      invokeCommand<MonthDayMarker[]>("planner_month", { year: viewYear, month: viewMonth }),
      invokeCommand<PlannerDay>("planner_day", { day: selectedDay }),
      invokeCommand<CollapsedPlanner | null>("planner_collapsed"),
    ]);
    if (m) setMarkers(m);
    if (d) setDayData(d);
    setCollapsed(c ?? null);
  }, [enabled, viewYear, viewMonth, selectedDay]);

  useEffect(() => {
    void refresh();
  }, [refresh]);

  useEffect(() => {
    if (!isTauriRuntime() || !enabled) return undefined;
    const uChanged = listen("planner://changed", () => void refresh());
    const uReminder = listen<PlannerReminderNotice>("planner://reminder", (event) => {
      setReminder(event.payload);
    });
    return () => {
      void uChanged.then((fn) => fn());
      void uReminder.then((fn) => fn());
    };
  }, [enabled, refresh]);

  const selectDay = (day: string) => {
    setSelectedDay(day);
    const [y, m] = day.split("-").map(Number);
    if (y && m) {
      setViewYear(y);
      setViewMonth(m);
    }
  };

  return {
    selectedDay,
    viewYear,
    viewMonth,
    markers,
    dayData,
    collapsed,
    reminder,
    selectDay,
    setViewMonthYear: (year: number, month: number) => {
      setViewYear(year);
      setViewMonth(month);
    },
    refresh,
    saveEvent: (event: PlannerEventInput) =>
      invokeCommand<string>("planner_save_event", { event }).then(() => refresh()),
    deleteEvent: (id: string, occurrence: string | null, scope: DeleteScope) =>
      invokeCommand("planner_delete_event", { id, occurrence, scope }).then(() => refresh()),
    clearEvents: () =>
      invokeCommand("planner_clear_events").then(() => refresh()),
    saveTodo: (text: string, day: string | null) =>
      invokeCommand("planner_save_todo", { text, day }).then(() => refresh()),
    toggleTodo: (id: string) =>
      invokeCommand("planner_toggle_todo", { id }).then(() => refresh()),
    moveTodo: (id: string, day: string | null) =>
      invokeCommand("planner_move_todo", { id, day }).then(() => refresh()),
    deleteTodo: (id: string) =>
      invokeCommand("planner_delete_todo", { id }).then(() => refresh()),
    todoToEvent: (id: string, startLocal: string, endLocal: string) =>
      invokeCommand("planner_todo_to_event", { id, startLocal, endLocal }).then(() => refresh()),
    saveNote: (day: string, text: string) =>
      invokeCommand("planner_save_note", { day, text }),
    handleReminder: async (action: ReminderAction) => {
      if (!reminder) return;
      const targetDay = reminder.startLocal.split("T")[0];
      await invokeCommand("planner_reminder_action", {
        eventId: reminder.eventId,
        occurrenceLocal: reminder.occurrenceLocal,
        action,
      });
      setReminder(null);
      if (action === "view" && targetDay) selectDay(targetDay);
    },
  };
}
