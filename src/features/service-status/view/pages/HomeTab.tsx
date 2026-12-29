import { StatusDot } from "../../../../shared/design/components/status-dot/StatusDot";
import { AppIcon } from "../../../../shared/design/icons/AppIcon";
import { BodyText } from "../../../../shared/design/typography/BodyText";
import { Heading } from "../../../../shared/design/typography/Heading";
import type { PanelTab } from "../../../pill/logic/pill-types";
import type { RoutineItem } from "../../../routines/logic/routine-types";
import { anyServiceDown, type ServiceStatus } from "../../logic/service-status";

interface HomeTabProps {
  services: ServiceStatus[];
  runningAgents: string;
  musicLabel: string;
  queueCount: number;
  showRoutines?: boolean;
  routines?: RoutineItem[];
  routinesOffline?: boolean;
  onCompleteRoutine?: (item: RoutineItem) => void;
  onSnoozeRoutine?: (item: RoutineItem) => void;
  onSelectTab?: (tab: PanelTab) => void;
  onOpenDashboard: () => void;
}

export function HomeTab({
  services,
  runningAgents,
  musicLabel,
  queueCount,
  showRoutines = false,
  routines = [],
  routinesOffline = false,
  onCompleteRoutine,
  onSnoozeRoutine,
  onSelectTab,
  onOpenDashboard,
}: HomeTabProps) {
  const down = anyServiceDown(services);
  const serviceSummary = formatServiceSummary(services, down);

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
        <div className="pi-home-row">
          <span className="pi-home-label">
            <StatusDot status={down ? "error" : "ok"} />
            <span>Status layanan</span>
          </span>
          <span className={down ? "pi-home-value pi-color-error" : "pi-home-value"}>
            {serviceSummary}
          </span>
        </div>

        <button
          type="button"
          className="pi-home-row pi-home-row-btn"
          onClick={() => onSelectTab?.("ai")}
        >
          <span className="pi-home-label">
            <AppIcon name="bot" size={16} />
            <span>Agent aktif</span>
          </span>
          <span className="pi-home-val-wrap">
            <span className="pi-home-value">{runningAgents}</span>
            <AppIcon name="chevron-right" size={14} className="pi-text-tertiary" />
          </span>
        </button>

        <button
          type="button"
          className="pi-home-row pi-home-row-btn"
          onClick={() => onSelectTab?.("music")}
        >
          <span className="pi-home-label">
            <AppIcon name="music" size={16} />
            <span>Musik</span>
          </span>
          <span className="pi-home-val-wrap">
            <span className="pi-home-value">{musicLabel}</span>
            <AppIcon name="chevron-right" size={14} className="pi-text-tertiary" />
          </span>
        </button>
      </div>

      {showRoutines ? (
        <HomeRoutines
          items={routines}
          offline={routinesOffline}
          onComplete={onCompleteRoutine}
          onSnooze={onSnoozeRoutine}
        />
      ) : null}
    </section>
  );
}

function HomeRoutines({
  items,
  offline,
  onComplete,
  onSnooze,
}: {
  items: RoutineItem[];
  offline: boolean;
  onComplete?: (item: RoutineItem) => void;
  onSnooze?: (item: RoutineItem) => void;
}) {
  return (
    <div className="pi-home-routines-card">
      <div className="pi-home-routines-head">
        <span className="pi-label-strong">Routine &amp; To-do</span>
        {offline ? <span className="pi-home-offline-pill">Offline</span> : null}
      </div>
      {items.length === 0 ? (
        <div className="pi-home-routines-empty">
          <BodyText caption muted>Tidak ada item aktif hari ini.</BodyText>
        </div>
      ) : (
        <ul className="pi-list pi-home-routines-list">
          {items.map((item) => (
            <li key={`${item.kind}-${item.id}`} className="pi-routine-row">
              <button
                type="button"
                className="pi-routine-check"
                aria-label={`Selesaikan ${item.title}`}
                onClick={() => onComplete?.(item)}
              >
                <AppIcon name={item.done ? "check-circle" : "check"} size={14} />
                <span className={item.done ? "pi-ellipsis pi-text-tertiary" : "pi-ellipsis"}>
                  {item.title}
                </span>
              </button>
              <button type="button" className="pi-chip-mini" onClick={() => onSnooze?.(item)}>
                Snooze
              </button>
            </li>
          ))}
        </ul>
      )}
    </div>
  );
}

function formatServiceSummary(services: ServiceStatus[], down: boolean): string {
  if (services.length === 0) return "Belum dicek";
  if (!down) return "Semua sehat";
  const failed = services.filter((service) => service.health === "down");
  return failed.map((service) => service.label).join(", ");
}
