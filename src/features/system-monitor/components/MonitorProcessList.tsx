import { useState } from "react";
import { AppIcon } from "../../../shared/design/icons/AppIcon";
import type { ProcessAppEntry, ProcessSort, Reading } from "../types";
import { formatBytesGb, formatPercent } from "../viewModel";

interface MonitorProcessListProps {
  open: boolean;
  sort: ProcessSort;
  processes: Reading<ProcessAppEntry[]>;
  onToggleOpen: () => void;
  onChangeSort: (sort: ProcessSort) => void;
}

const SORTS: ReadonlyArray<{ id: ProcessSort; label: string }> = [
  { id: "cpu", label: "CPU" },
  { id: "memory", label: "RAM" },
  { id: "gpu", label: "GPU" },
];

export function MonitorProcessList({
  open,
  sort,
  processes,
  onToggleOpen,
  onChangeSort,
}: MonitorProcessListProps) {
  const [expandedApp, setExpandedApp] = useState<string | null>(null);
  return (
    <div className="pi-mon-card">
      <div className="pi-mon-head">
        <button type="button" className="pi-mon-toggle" onClick={onToggleOpen}>
          <AppIcon name={open ? "chevron-down" : "chevron-right"} size={14} />
          <span>Aplikasi terberat</span>
        </button>
        {open ? (
          <div className="pi-mon-sort-group" role="group" aria-label="Urutkan aplikasi">
            {SORTS.map((item) => (
              <button
                key={item.id}
                type="button"
                className={sort === item.id ? "pi-chip-mini pi-chip-mini-accent" : "pi-chip-mini"}
                onClick={() => onChangeSort(item.id)}
              >
                {item.label}
              </button>
            ))}
          </div>
        ) : null}
      </div>
      {open ? (
        processes.state === "unavailable" ? (
          <span className="pi-caption pi-text-tertiary">{processes.reason}</span>
        ) : processes.state === "ok" && processes.value.length > 0 ? (
          <ul className="pi-mon-list">
            {processes.value.map((entry) => {
              const selected = expandedApp === entry.app;
              return (
                <li key={entry.app} className="pi-mon-proc-item">
                  <button
                    type="button"
                    className="pi-mon-proc-row"
                    onClick={() => setExpandedApp(selected ? null : entry.app)}
                  >
                    <span className="pi-ellipsis">{entry.app}</span>
                    <span className="pi-caption pi-text-secondary pi-tabular">
                      {metricLabel(entry, sort)}
                    </span>
                  </button>
                  {selected ? (
                    <div className="pi-mon-proc-detail pi-caption pi-text-tertiary pi-tabular">
                      {entry.pids.length} proses · CPU {formatPercent(entry.cpu)} · RAM {formatBytesGb(entry.memBytes)}
                      {entry.gpu !== undefined ? ` · GPU ${formatPercent(entry.gpu)}` : ""}
                    </div>
                  ) : null}
                </li>
              );
            })}
          </ul>
        ) : (
          <span className="pi-caption pi-text-tertiary">Tidak ada data proses</span>
        )
      ) : null}
    </div>
  );
}

function metricLabel(entry: ProcessAppEntry, sort: ProcessSort): string {
  if (sort === "memory") return formatBytesGb(entry.memBytes);
  if (sort === "gpu") return entry.gpu !== undefined ? formatPercent(entry.gpu) : "—";
  return formatPercent(entry.cpu);
}
