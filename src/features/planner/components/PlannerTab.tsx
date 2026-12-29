import { useState } from "react";
import { IconButton } from "../../../shared/design/components/icon-button/IconButton";
import { AppIcon } from "../../../shared/design/icons/AppIcon";
import type { WeekStart } from "../../settings/logic/settings-types";
import type {
  DeleteScope,
  MonthDayMarker,
  Occurrence,
  PlannerDay,
  PlannerEventInput,
  PlannerTodo,
} from "../types";
import { formatTimeRange } from "../viewModel";
import { PlannerCalendar } from "./PlannerCalendar";
import { PlannerDailyNote } from "./PlannerDailyNote";
import { PlannerEventEditor } from "./PlannerEventEditor";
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
  const [confirmDelete, setConfirmDelete] = useState<Occurrence | null>(null);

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
        <div className="pi-plan-right-head">
          <span className="pi-label-strong pi-tabular">{props.selectedDay}</span>
          {sub === "events" && !editing ? (
            <IconButton label="Tambah event" size="peek" onClick={() => setEditing(true)}>
              <AppIcon name="plus" size={14} />
            </IconButton>
          ) : null}
        </div>
        <div className="pi-plan-tabs" role="tablist" aria-label="Bagian planner">
          {(["events", "todos", "note"] as SubView[]).map((id) => (
            <button
              key={id}
              type="button"
              role="tab"
              aria-selected={sub === id}
              className={sub === id ? "pi-seg-btn pi-seg-active" : "pi-seg-btn"}
              onClick={() => {
                setSub(id);
                setEditing(false);
              }}
            >
              {id === "events" ? "Event" : id === "todos" ? "To-do" : "Catatan"}
            </button>
          ))}
        </div>
        <div className="pi-plan-content">
          {sub === "events" ? (
            editing ? (
              <PlannerEventEditor
                defaultDay={props.selectedDay}
                onSave={(ev) => {
                  props.onSaveEvent(ev);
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
              <EventList
                events={props.dayData.events}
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
      </div>
    </section>
  );
}

function EventList({ events, onDelete }: { events: Occurrence[]; onDelete: (occ: Occurrence) => void }) {
  if (events.length === 0) {
    return <span className="pi-caption pi-text-tertiary">Tidak ada event hari ini</span>;
  }
  return (
    <ul className="pi-list">
      {events.map((occ) => (
        <li key={`${occ.eventId}-${occ.start}`} className="pi-plan-event-row">
          <div className="pi-plan-event-meta">
            <span className="pi-ellipsis pi-label-strong">{occ.title}</span>
            <span className="pi-caption pi-text-tertiary pi-tabular">
              {formatTimeRange(occ.start, occ.end, occ.allDay)}
              {occ.recurring ? " · berulang" : ""}
            </span>
          </div>
          <IconButton label={`Hapus ${occ.title}`} size="peek" onClick={() => onDelete(occ)}>
            <AppIcon name="trash" size={14} />
          </IconButton>
        </li>
      ))}
    </ul>
  );
}
