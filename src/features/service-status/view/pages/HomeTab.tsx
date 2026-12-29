import { AppIcon } from "../../../../shared/design/icons/AppIcon";
import { BodyText } from "../../../../shared/design/typography/BodyText";
import { Heading } from "../../../../shared/design/typography/Heading";
import type { HomeAgentSummary } from "../../../agent-activity/logic/agent-session-store";
import type { PanelTab } from "../../../pill/logic/pill-types";
import type { Occurrence, PlannerTodo } from "../../../planner/types";
import type { RoutineItem } from "../../../routines/logic/routine-types";

interface HomeTabProps {
  agentSummary: HomeAgentSummary;
  noticeLabel: string;
  unreadNoticeCount: number;
  musicLabel: string;
  queueCount: number;
  showAgenda?: boolean;
  todayEvents?: Occurrence[];
  todayTodos?: PlannerTodo[];
  routines?: RoutineItem[];
  onToggleTodo?: (id: string) => void;
  onCompleteRoutine?: (item: RoutineItem) => void;
  onSnoozeRoutine?: (item: RoutineItem) => void;
  onSelectTab?: (tab: PanelTab) => void;
  onOpenDashboard: () => void;
}

export function HomeTab({
  agentSummary,
  noticeLabel,
  unreadNoticeCount,
  musicLabel,
  queueCount,
  showAgenda = false,
  todayEvents = [],
  todayTodos = [],
  routines = [],
  onToggleTodo,
  onCompleteRoutine,
  onSnoozeRoutine,
  onSelectTab,
  onOpenDashboard,
}: HomeTabProps) {
  const agentValClass = agentSummary.tone === "warning"
    ? "pi-home-value pi-color-warning"
    : agentSummary.active
      ? "pi-home-value"
      : "pi-home-value pi-home-value-muted";
  const noticeValClass = unreadNoticeCount > 0 ? "pi-home-value" : "pi-home-value pi-home-value-muted";
  const musicValClass = musicLabel === "Tidak ada pemutar" ? "pi-home-value pi-home-value-muted" : "pi-home-value";

  return (
    <section className="pi-home-shell">
      <div className="pi-tab-header">
        <div className="pi-home-head-left">
          <Heading>Beranda</Heading>
          {queueCount > 0 ? (
            <span className="pi-meta-inline pi-tabular">
              <AppIcon name="clock" size={14} />
              <span>{queueCount} menunggu</span>
            </span>
          ) : null}
        </div>
        <button type="button" className="pi-chip-mini" onClick={onOpenDashboard}>
          <span>Dashboard</span>
          <AppIcon name="external-link" size={14} />
        </button>
      </div>

      <div className="pi-home-card">
        <button type="button" className="pi-home-row pi-home-row-btn" onClick={() => onSelectTab?.("ai")}>
          <span className="pi-home-label">
            <AppIcon name="bot" size={16} />
            <span>Agent aktif</span>
          </span>
          <span className="pi-home-val-wrap">
            {agentSummary.active ? <span className="pi-spinner" aria-hidden="true" /> : null}
            <span className={agentValClass}>{agentSummary.label}</span>
            <AppIcon name="chevron-right" size={14} className="pi-text-tertiary" />
          </span>
        </button>

        <button type="button" className="pi-home-row pi-home-row-btn" onClick={() => onSelectTab?.("notices")}>
          <span className="pi-home-label">
            <AppIcon name="bell" size={16} />
            <span>Notifikasi</span>
          </span>
          <span className="pi-home-val-wrap">
            {unreadNoticeCount > 0 ? <span className="pi-home-dot" aria-hidden="true" /> : null}
            <span className={noticeValClass}>{noticeLabel}</span>
            <AppIcon name="chevron-right" size={14} className="pi-text-tertiary" />
          </span>
        </button>

        <button type="button" className="pi-home-row pi-home-row-btn" onClick={() => onSelectTab?.("music")}>
          <span className="pi-home-label">
            <AppIcon name="music" size={16} />
            <span>Musik</span>
          </span>
          <span className="pi-home-val-wrap">
            <span className={musicValClass}>{musicLabel}</span>
            <AppIcon name="chevron-right" size={14} className="pi-text-tertiary" />
          </span>
        </button>
      </div>

      {showAgenda ? (
        <HomeAgenda
          events={todayEvents}
          todos={todayTodos}
          routines={routines}
          onToggleTodo={onToggleTodo}
          onCompleteRoutine={onCompleteRoutine}
          onSnoozeRoutine={onSnoozeRoutine}
          onOpenPlanner={() => onSelectTab?.("planner")}
        />
      ) : null}
    </section>
  );
}

function HomeAgenda({
  events,
  todos,
  routines,
  onToggleTodo,
  onCompleteRoutine,
  onSnoozeRoutine,
  onOpenPlanner,
}: {
  events: Occurrence[];
  todos: PlannerTodo[];
  routines: RoutineItem[];
  onToggleTodo?: (id: string) => void;
  onCompleteRoutine?: (item: RoutineItem) => void;
  onSnoozeRoutine?: (item: RoutineItem) => void;
  onOpenPlanner: () => void;
}) {
  const empty = events.length === 0 && todos.length === 0 && routines.length === 0;
  return (
    <div className="pi-home-routines-card">
      <div className="pi-home-routines-head">
        <span className="pi-label-strong">Agenda hari ini</span>
        <button type="button" className="pi-chip-mini" onClick={onOpenPlanner}>
          <span>Planner</span>
          <AppIcon name="chevron-right" size={14} />
        </button>
      </div>
      {empty ? (
        <div className="pi-home-routines-empty">
          <BodyText caption muted>Belum ada agenda atau to-do hari ini.</BodyText>
        </div>
      ) : (
        <ul className="pi-list pi-home-routines-list">
          {events.map((ev) => (
            <li key={`${ev.eventId}-${ev.start}`} className="pi-routine-row">
              <button type="button" className="pi-routine-check" onClick={onOpenPlanner}>
                <AppIcon name="calendar" size={14} className="pi-color-accent" />
                <span className="pi-agenda-time pi-tabular">{formatEventTime(ev)}</span>
                <span className="pi-ellipsis">{ev.title}</span>
              </button>
            </li>
          ))}
          {todos.map((todo) => (
            <li key={todo.id} className="pi-routine-row">
              <button type="button" className="pi-routine-check" onClick={() => onToggleTodo?.(todo.id)}>
                <AppIcon name="check" size={14} />
                <span className="pi-ellipsis">{todo.text}</span>
              </button>
            </li>
          ))}
          {routines.map((item) => (
            <li key={`${item.kind}-${item.id}`} className="pi-routine-row">
              <button type="button" className="pi-routine-check" onClick={() => onCompleteRoutine?.(item)}>
                <AppIcon name={item.done ? "check-circle" : "check"} size={14} />
                <span className={item.done ? "pi-ellipsis pi-text-tertiary" : "pi-ellipsis"}>{item.title}</span>
              </button>
              <button type="button" className="pi-chip-mini" onClick={() => onSnoozeRoutine?.(item)}>
                Snooze
              </button>
            </li>
          ))}
        </ul>
      )}
    </div>
  );
}

function formatEventTime(ev: Occurrence): string {
  if (ev.allDay) return "Seharian";
  const timePart = ev.start.split("T")[1] ?? "";
  return timePart.slice(0, 5) || "—";
}
