interface MonitorSparklineProps {
  values: number[];
  max?: number;
  accent?: boolean;
  label: string;
}

const WIDTH = 120;
const HEIGHT = 26;

export function MonitorSparkline({ values, max, accent = true, label }: MonitorSparklineProps) {
  const safeMax = Math.max(max ?? Math.max(...values, 1), 1);
  const points = buildPoints(values, safeMax);
  return (
    <svg
      className={accent ? "pi-sparkline pi-sparkline-accent" : "pi-sparkline"}
      viewBox={`0 0 ${WIDTH} ${HEIGHT}`}
      preserveAspectRatio="none"
      role="img"
      aria-label={label}
    >
      {points ? <polyline fill="none" strokeWidth="1.5" strokeLinejoin="round" points={points} /> : null}
    </svg>
  );
}

function buildPoints(values: number[], max: number): string {
  if (values.length < 2) return "";
  const step = WIDTH / (values.length - 1);
  return values
    .map((val, idx) => {
      const clamped = Math.max(0, Math.min(val, max));
      const x = (idx * step).toFixed(1);
      const y = (HEIGHT - 2 - (clamped / max) * (HEIGHT - 4)).toFixed(1);
      return `${x},${y}`;
    })
    .join(" ");
}
