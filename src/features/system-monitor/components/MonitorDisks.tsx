import { AppIcon } from "../../../shared/design/icons/AppIcon";
import type { DiskReading, Reading } from "../types";
import { formatBytesGb, formatPercent, formatRate } from "../viewModel";

interface MonitorDisksProps {
  disks: Reading<DiskReading[]>;
}

export function MonitorDisks({ disks }: MonitorDisksProps) {
  if (disks.state === "off") return null;
  return (
    <div className="pi-mon-card">
      <div className="pi-mon-head">
        <span className="pi-mon-label">
          <AppIcon name="hard-drive" size={14} />
          <span>Drive internal</span>
        </span>
      </div>
      {disks.state === "unavailable" ? (
        <span className="pi-caption pi-text-tertiary">{disks.reason}</span>
      ) : (
        <ul className="pi-mon-list">
          {disks.value.map((disk) => {
            const usedPct = disk.totalBytes > 0 ? (disk.usedBytes / disk.totalBytes) * 100 : 0;
            return (
              <li key={disk.id} className="pi-mon-disk-row">
                <div className="pi-mon-disk-top">
                  <span className="pi-label-strong">{disk.letters.join(" ")}</span>
                  <span className="pi-caption pi-text-secondary pi-tabular">
                    {formatPercent(disk.activePct)} · R {formatRate(disk.readBps, true)} · W {formatRate(disk.writeBps, true)}
                    {disk.tempC !== undefined ? ` · ${Math.round(disk.tempC)}°C` : ""}
                  </span>
                </div>
                <div className="pi-progress">
                  <span style={{ width: `${Math.min(100, usedPct)}%` }} />
                </div>
                <span className="pi-caption pi-text-tertiary pi-tabular">
                  {formatBytesGb(disk.usedBytes)} / {formatBytesGb(disk.totalBytes)}
                </span>
              </li>
            );
          })}
        </ul>
      )}
    </div>
  );
}
