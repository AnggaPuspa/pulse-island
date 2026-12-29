import { AppIcon } from "../../../shared/design/icons/AppIcon";
import type { AiUsageSnapshot, UsageRange } from "../types";
import { formatTokens, formatUsd, selectRows, toolBarColor } from "../viewModel";

const APPS: ReadonlyArray<{ id: string; label: string }> = [
  { id: "claude", label: "Claude" },
  { id: "codex", label: "Codex" },
  { id: "cursor", label: "Cursor" },
  { id: "antigravity", label: "Antigravity" },
];

const RANGES: ReadonlyArray<{ id: UsageRange; label: string }> = [
  { id: "today", label: "Hari ini" },
  { id: "7d", label: "7 hari" },
  { id: "30d", label: "30 hari" },
];

interface UsageDetailTableProps {
  snapshot: AiUsageSnapshot;
  enabledApps: string[];
  range: UsageRange;
  byDate: boolean;
  loading: boolean;
  onBack: () => void;
  onToggleApp: (appId: string) => void;
  onRange: (range: UsageRange) => void;
  onToggleByDate: () => void;
  onRefresh: () => void;
}

export function UsageDetailTable(props: UsageDetailTableProps) {
  const { rows, totals } = selectRows(props.snapshot, props.range, props.byDate, props.enabledApps);
  const rangeLabel = RANGES.find((r) => r.id === props.range)?.label ?? "7 hari";

  return (
    <div className="pi-usage-shell">
      <div className="pi-usage-toolbar">
        <div className="pi-usage-toolbar-left">
          <button
            type="button"
            className="pi-icon-mini"
            aria-label="Kembali ke ringkasan"
            onClick={props.onBack}
          >
            <AppIcon name="chevron-left" size={16} />
          </button>
          <div className="pi-usage-pill-group">
            {APPS.map((app) => {
              const active = props.enabledApps.includes(app.id);
              return (
                <button
                  key={app.id}
                  type="button"
                  className={active ? "pi-usage-pill pi-usage-pill-active" : "pi-usage-pill"}
                  onClick={() => props.onToggleApp(app.id)}
                >
                  {app.label}
                </button>
              );
            })}
          </div>
        </div>

        <div className="pi-usage-toolbar-right">
          <div className="pi-usage-pill-group">
            {RANGES.map((r) => (
              <button
                key={r.id}
                type="button"
                className={props.range === r.id ? "pi-usage-pill pi-usage-pill-active" : "pi-usage-pill"}
                onClick={() => props.onRange(r.id)}
              >
                {r.label}
              </button>
            ))}
          </div>
          <button
            type="button"
            className={props.byDate ? "pi-usage-pill pi-usage-pill-active" : "pi-usage-pill"}
            onClick={props.onToggleByDate}
            title="Kelompokkan per tanggal"
          >
            <AppIcon name="calendar" size={14} />
          </button>
          <button
            type="button"
            className="pi-icon-mini"
            aria-label="Segarkan"
            disabled={props.loading}
            onClick={props.onRefresh}
          >
            <AppIcon name="rotate-ccw" size={14} />
          </button>
        </div>
      </div>

      <div className="pi-usage-table-wrap">
        <table className="pi-usage-table pi-tabular">
          <thead>
            <tr>
              <th>App</th>
              {props.byDate ? <th>Tgl</th> : null}
              <th>Model</th>
              <th className="pi-num">In</th>
              <th className="pi-num">Cache W</th>
              <th className="pi-num">Cache R</th>
              <th className="pi-num">Out</th>
              <th className="pi-num">Total</th>
              <th className="pi-num">USD</th>
            </tr>
          </thead>
          <tbody>
            {rows.length === 0 ? (
              <tr>
                <td colSpan={props.byDate ? 9 : 8} className="pi-usage-table-empty">
                  Tidak ada catatan token pada rentang ini.
                </td>
              </tr>
            ) : (
              rows.map((row) => (
                <tr key={`${row.date ?? "all"}-${row.appId}-${row.model}`}>
                  <td className="pi-usage-app-cell">
                    <span className="pi-usage-dot" style={{ background: toolBarColor(row.appId) }} />
                    <span>{row.app}</span>
                  </td>
                  {props.byDate ? <td className="pi-text-tertiary">{row.date}</td> : null}
                  <td className="pi-usage-model-cell pi-ellipsis" title={row.model}>
                    {row.model}
                  </td>
                  <td className="pi-num pi-text-secondary">{formatTokens(row.input)}</td>
                  <td className="pi-num pi-text-secondary">{formatTokens(row.cacheWrite)}</td>
                  <td className="pi-num pi-text-secondary">{formatTokens(row.cacheRead)}</td>
                  <td className="pi-num pi-text-secondary">{formatTokens(row.output)}</td>
                  <td className="pi-num">{formatTokens(row.total)}</td>
                  <td className="pi-num"><strong>{formatUsd(row.costUsd)}</strong></td>
                </tr>
              ))
            )}
          </tbody>
        </table>
      </div>

      <div className="pi-usage-total-bar pi-tabular">
        <span className="pi-text-tertiary">
          Total · {rangeLabel} · {rows.length} baris
        </span>
        <div className="pi-usage-total-nums">
          <span>In {formatTokens(totals.input)}</span>
          <span>Out {formatTokens(totals.output)}</span>
          <strong>{formatTokens(totals.total)}</strong>
          <strong>{formatUsd(totals.costUsd)}</strong>
        </div>
      </div>
    </div>
  );
}
