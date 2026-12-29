import { StatusDot } from "../../../../shared/design/components/status-dot/StatusDot";
import { AppIcon } from "../../../../shared/design/icons/AppIcon";
import { BodyText } from "../../../../shared/design/typography/BodyText";
import { Heading } from "../../../../shared/design/typography/Heading";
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
  onOpenDashboard,
}: HomeTabProps) {
  const down = anyServiceDown(services);
  const serviceSummary = formatServiceSummary(services, down);
  return (
    <section className="pi-tab">
      <div className="pi-tab-header">
        <Heading>Beranda</Heading>
        {queueCount > 0 ? (
          <span className="pi-meta-inline pi-tabular">
            <AppIcon name="clock" size={14} />
            <span>{queueCount} menunggu</span>
          </span>
        ) : null}
      </div>
      <div className="pi-home-rows">
        <div className="pi-home-row">
          <span className="pi-home-label">
            <StatusDot status={down ? "error" : "ok"} />
            <span>Status layanan</span>
          </span>
          <span className={down ? "pi-home-value pi-color-error" : "pi-home-value"}>{serviceSummary}</span>
        </div>
        <div className="pi-home-row">
          <span className="pi-home-label">
            <AppIcon name="bot" size={16} />
            <span>Agent aktif</span>
          </span>
          <span className="pi-home-value">{runningAgents}</span>
        </div>
        <div className="pi-home-row">
          <span className="pi-home-label">
            <AppIcon name="music" size={16} />
            <span>Musik</span>
          </span>
          <span className="pi-home-value">{musicLabel}</span>
        </div>
      </div>
      {showRoutines ? (
        <HomeRoutines
          items={routines}
          offline={routinesOffline}
          onComplete={onCompleteRoutine}
          onSnooze={onSnoozeRoutine}
        />
      ) : null}
      <div className="pi-home-footer">
        <button type="button" className="pi-text-btn" onClick={onOpenDashboard}>
          <span>Buka dashboard</span>
          <AppIcon name="external-link" size={14} />
        </button>
      </div>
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
    <div className="pi-home-routines">
      <div className="pi-group-label">Routine dan to-do</div>
      {offline ? <BodyText caption muted>Menampilkan daftar terakhir (offline)</BodyText> : null}
      {items.length === 0 ? (
        <BodyText caption muted>Tidak ada item aktif hari ini</BodyText>
      ) : (
        <ul className="pi-list">
          {items.map((item) => (
            <li key={`${item.kind}-${item.id}`} className="pi-routine-row">
              <button
                type="button"
                className="pi-routine-check"
                aria-label={`Selesaikan ${item.title}`}
                onClick={() => onComplete?.(item)}
              >
                <AppIcon name={item.done ? "check-circle" : "check"} size={14} />
                <span className={item.done ? "pi-ellipsis pi-text-tertiary" : "pi-ellipsis"}>{item.title}</span>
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
