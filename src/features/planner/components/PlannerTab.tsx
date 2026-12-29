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
  const nowMs = Date.now();
  const isToday = props.selectedDay === todayIso();
  const eventCount = props.dayData.events.length;
  const openTodoCount = props.dayData.todos.filter((t) => !t.done).length;

  const submitQuickEvent = () => {
    const clean = quickTitle.trim();
    if (!clean) {
      setEditing(true);
      return;
    }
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

  return (
    <section className="pi-plan-layout">
      <PlannerCalendar
        year={props.year}
        month={props.month}
        selectedDay={props.selectedDay}
        weekStartsOn={props.weekStartsOn}
        markers={props.markers}
        onSelectDay={(d) => {
          props.onSelectDay(d);
          setEditing(false);
          setConfirmDelete(null);
        }}
        onChangeMonth={props.onChangeMonth}
      />

      <div className="pi-plan-right">
        <div className="pi-plan-head-bar">
          <div className="pi-plan-day-meta">
            <span className="pi-plan-day-title">{formatDayHeader(props.selectedDay)}</span>
            {isToday ? <span className="pi-caption pi-text-tertiary">Hari ini</span> : null}
          </div>
          <div className="pi-plan-seg" role="tablist" aria-label="Bagian planner">
            <button
              type="button"
              role="tab"
              aria-selected={sub === "events"}
              className={sub === "events" ? "pi-plan-seg-btn pi-plan-seg-active" : "pi-plan-seg-btn"}
              onClick={() => { setSub("events"); setEditing(false); }}
            >
              <span>Event</span>
              {eventCount > 0 ? <span className="pi-plan-seg-count pi-tabular">{eventCount}</span> : null}
            </button>
            <button
              type="button"
              role="tab"
              aria-selected={sub === "todos"}
              className={sub === "todos" ? "pi-plan-seg-btn pi-plan-seg-active" : "pi-plan-seg-btn"}
              onClick={() => { setSub("todos"); setEditing(false); }}
            >
              <span>To-do</span>
              {openTodoCount > 0 ? <span className="pi-plan-seg-count pi-tabular">{openTodoCount}</span> : null}
            </button>
            <button
              type="button"
              role="tab"
              aria-selected={sub === "note"}
              className={sub === "note" ? "pi-plan-seg-btn pi-plan-seg-active" : "pi-plan-seg-btn"}
              onClick={() => { setSub("note"); setEditing(false); }}
            >
              <span>Catatan</span>
              {props.dayData.hasNote ? <span className="pi-plan-seg-dot" aria-hidden="true" /> : null}
            </button>
          </div>
        </div>

        <div className="pi-plan-content">
          {sub === "events" ? (
            editing ? (
              <PlannerEventEditor
                defaultDay={props.selectedDay}
                initialTitle={quickTitle}
                onSave={(ev) => {
                  props.onSaveEvent(ev);
                  setQuickTitle("");
                  setEditing(false);
                }}
                onCancel={() => setEditing(false)}
              />
            ) : confirmDelete ? (
              <div className="pi-plan-confirm">
                <span className="pi-caption">Hapus "{confirmDelete.title}"?</span>
                <div className="pi-plan-actions">
                  <button type="button" className="pi-chip-mini" onClick={() => { props.onDeleteEvent(confirmDelete.eventId, confirmDelete.start, "one"); setConfirmDelete(null); }}>Hanya ini</button>
                  <button type="button" className="pi-chip-mini" onClick={() => { props.onDeleteEvent(confirmDelete.eventId, confirmDelete.start, "future"); setConfirmDelete(null); }}>Berikutnya</button>
                  <button type="button" className="pi-chip-mini" onClick={() => { props.onDeleteEvent(confirmDelete.eventId, null, "all"); setConfirmDelete(null); }}>Semua</button>
                </div>
              </div>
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
            <PlannerDailyNote
              day={props.selectedDay}
              initialNote={props.dayData.note ?? ""}
              onSave={props.onSaveNote}
            />
          )}
        </div>

        {sub === "events" && !editing ? (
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
