export type DotStatus = "ok" | "done" | "warning" | "error";

interface StatusDotProps {
  status?: DotStatus;
  alert?: boolean;
  className?: string;
}

export function StatusDot({ status, alert = false, className }: StatusDotProps) {
  const resolved: DotStatus = status ?? (alert ? "error" : "ok");
  const classes = className ? `pi-dot pi-dot-${resolved} ${className}` : `pi-dot pi-dot-${resolved}`;
  return <span className={classes} aria-hidden="true" />;
}
