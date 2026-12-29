import { StatusDot } from "../../../../shared/design/components/status-dot/StatusDot";

interface PillIdleProps {
  alert: boolean;
  clockLabel: string;
}

export function PillIdle({ alert, clockLabel }: PillIdleProps) {
  return (
    <div className="pi-idle">
      <StatusDot status={alert ? "error" : "ok"} />
      <span className="pi-idle-clock pi-tabular">{clockLabel}</span>
    </div>
  );
}
