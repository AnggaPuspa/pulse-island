import { useState } from "react";
import type { WeekStart } from "../../settings/logic/settings-types";
import type {
  DeleteScope,
  MonthDayMarker,
  Occurrence,
  PlannerDay,
  PlannerEventInput,
  PlannerTodo,
} from "../types";
import { formatDayHeader, todayIso } from "../viewModel";
import { PlannerCalendar } from "./PlannerCalendar";
import { ClearAllEventsCard, RecurringDeleteCard } from "./PlannerConfirmCard";
import { PlannerDailyNote } from "./PlannerDailyNote";
import { PlannerEventEditor } from "./PlannerEventEditor";
import { PlannerEventTimeline, PlannerQuickAddBar } from "./PlannerEventTimeline";
import { PlannerTodoList } from "./PlannerTodoList";

type SubView = "events" | "todos" | "note";

interface PlannerTabProps {
  year: number;
  month: number;
  selectedDay: string;
  weekStartsOn: WeekStart;
  markers: MonthDayMarker[];
  dayData: PlannerDay;
  onSelectDay: (day: string) => void;
  onChangeMonth: (year: number, month: number) => void;
  onSaveEvent: (event: PlannerEventInput) => void;
  onDeleteEvent: (id: string, occurrence: string | null, scope: DeleteScope) => void;
  onClearEvents: () => void;
  onAddTodo: (text: string, day: string | null) => void;
  onToggleTodo: (todo: PlannerTodo) => void;
  onMoveTodo: (id: string, day: string | null) => void;
  onDeleteTodo: (id: string) => void;
  onTodoToEvent: (todo: PlannerTodo) => void;
  onSaveNote: (day: string, text: string) => void;
}

export function PlannerTab(props: PlannerTabProps) {
  const [sub, setSub] = useState<SubView>("events");
  const [editing, setEditing] = useState(false);
  const [quickTitle, setQuickTitle] = useState("");
  const [confirmDelete, setConfirmDelete] = useState<Occurrence | null>(null);
  const [confirmClearAll, setConfirmClearAll] = useState(false);
  const nowMs = Date.now();
  const isToday = props.selectedDay === todayIso();
  const eventCount = props.dayData.events.length;
  const hasAnyEvent = eventCount > 0 || props.markers.some((m) => m.eventCount > 0);
  const openTodoCount = props.dayData.todos.filter((t) => !t.done).length;

  const submitQuickEvent = () => {
    const clean = quickTitle.trim();
    if (!clean) { setEditing(true); return; }
    props.onSaveEvent({
      title: clean,
      notes: "",
      startLocal: `${props.selectedDay}T09:00`,
      endLocal: `${props.selectedDay}T10:00`,
      allDay: false,
      rrule: null,
      untilLocal: null,
      remindMinutes: 15,
    });
    setQuickTitle("");
  };

  if (editing) {
    return (
      <section className="pi-plan-editor-wrap">
        <PlannerEventEditor
          defaultDay={props.selectedDay}
          initialTitle={quickTitle}
          onSave={(ev) => { props.onSaveEvent(ev); setQuickTitle(""); setEditing(false); }}
          onCancel={() => setEditing(false)}
        />
      </section>
    );
  }

  return (
    <section className="pi-plan-layout">
      <PlannerCalendar
        year={props.year}
        month={props.month}
        selectedDay={props.selectedDay}
        weekStartsOn={props.weekStartsOn}
        markers={props.markers}
        onSelectDay={(d) => { props.onSelectDay(d); setEditing(false); setConfirmDelete(null); setConfirmClearAll(false); }}
        onChangeMonth={props.onChangeMonth}
      />

      <div className="pi-plan-right">
        <div className="pi-plan-head-bar">
          <div className="pi-plan-day-meta">
            <span className="pi-plan-day-title">{formatDayHeader(props.selectedDay)}</span>
            <span className="pi-plan-meta-right">
              {isToday ? <span className="pi-caption pi-text-tertiary">Hari ini</span> : null}
              {sub === "events" && hasAnyEvent ? (
                <button
                  type="button"
                  className="pi-plan-clear-link"
                  onClick={() => { setConfirmDelete(null); setConfirmClearAll(true); }}
                >
                  Hapus semua
                </button>
              ) : null}
            </span>
          </div>
          <div className="pi-plan-seg" role="tablist" aria-label="Bagian planner">
            <button
              type="button"
              role="tab"
              aria-selected={sub === "events"}
              className={sub === "events" ? "pi-plan-seg-btn pi-plan-seg-active" : "pi-plan-seg-btn"}
              onClick={() => { setSub("events"); setConfirmClearAll(false); }}
            >
              <span>Event</span>
              {eventCount > 0 ? <span className="pi-plan-seg-count pi-tabular">{eventCount}</span> : null}
            </button>
            <button
              type="button"
              role="tab"
              aria-selected={sub === "todos"}
              className={sub === "todos" ? "pi-plan-seg-btn pi-plan-seg-active" : "pi-plan-seg-btn"}
              onClick={() => { setSub("todos"); setConfirmClearAll(false); }}
            >
              <span>To-do</span>
              {openTodoCount > 0 ? <span className="pi-plan-seg-count pi-tabular">{openTodoCount}</span> : null}
            </button>
            <button
              type="button"
              role="tab"
              aria-selected={sub === "note"}
              className={sub === "note" ? "pi-plan-seg-btn pi-plan-seg-active" : "pi-plan-seg-btn"}
              onClick={() => { setSub("note"); setConfirmClearAll(false); }}
            >
              <span>Catatan</span>
              {props.dayData.hasNote ? <span className="pi-plan-seg-dot" aria-hidden="true" /> : null}
            </button>
          </div>
        </div>

        <div className="pi-plan-content">
          {sub === "events" ? (
            confirmClearAll ? (
              <ClearAllEventsCard
                onConfirm={() => { props.onClearEvents(); setConfirmClearAll(false); }}
                onCancel={() => setConfirmClearAll(false)}
              />
            ) : confirmDelete ? (
              <RecurringDeleteCard
                occurrence={confirmDelete}
                onPick={(scope) => {
                  props.onDeleteEvent(confirmDelete.eventId, scope === "all" ? null : confirmDelete.start, scope);
                  setConfirmDelete(null);
                }}
                onCancel={() => setConfirmDelete(null)}
              />
            ) : (
              <PlannerEventTimeline
                events={props.dayData.events}
                nowMs={nowMs}
                onDelete={(occ) => {
                  if (occ.recurring) setConfirmDelete(occ);
                  else props.onDeleteEvent(occ.eventId, null, "all");
                }}
              />
            )
          ) : sub === "todos" ? (
            <PlannerTodoList
              day={props.selectedDay}
              todos={props.dayData.todos}
              onAdd={props.onAddTodo}
              onToggle={props.onToggleTodo}
              onMove={props.onMoveTodo}
              onDelete={props.onDeleteTodo}
              onToEvent={props.onTodoToEvent}
            />
          ) : (
            <PlannerDailyNote day={props.selectedDay} initialNote={props.dayData.note ?? ""} onSave={props.onSaveNote} />
          )}
        </div>

        {sub === "events" && !confirmClearAll && !confirmDelete ? (
          <PlannerQuickAddBar
            value={quickTitle}
            onChange={setQuickTitle}
            onSubmit={submitQuickEvent}
            onOpenEditor={() => setEditing(true)}
          />
        ) : null}
      </div>
    </section>
  );
}
