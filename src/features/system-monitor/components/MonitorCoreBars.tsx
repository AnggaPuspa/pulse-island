interface MonitorCoreBarsProps {
  cores: number[];
}

export function MonitorCoreBars({ cores }: MonitorCoreBarsProps) {
  if (cores.length === 0) return null;
  return (
    <div className="pi-core-bars" role="list" aria-label="Pemakaian per core CPU">
      {cores.map((pct, index) => {
        const clamped = Math.max(0, Math.min(100, Math.round(pct)));
        return (
          <div
            key={index}
            role="listitem"
            className="pi-core-bar"
            title={`Core ${index}: ${clamped}%`}
          >
            <span className="pi-core-fill" style={{ height: `${Math.max(4, clamped)}%` }} />
          </div>
        );
      })}
    </div>
  );
}
