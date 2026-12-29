import { AppIcon } from "../../../shared/design/icons/AppIcon";
import { Heading } from "../../../shared/design/typography/Heading";
import type { AiUsageSnapshot, UsageRange } from "../types";
import { formatTokens, formatUsd, toolBarColor } from "../viewModel";

interface UsageOverviewProps {
  snapshot: AiUsageSnapshot;
  loading: boolean;
  onRefresh: () => void;
  onOpenDetail: (appId: string | null, range: UsageRange) => void;
}

export function UsageOverview({ snapshot, loading, onRefresh, onOpenDetail }: UsageOverviewProps) {
  return (
    <div className="pi-usage-shell">
      <div className="pi-tab-header">
        <Heading>Penggunaan AI</Heading>
        <div className="pi-usage-head-actions">
          <button
            type="button"
            className="pi-chip-mini"
            onClick={() => onOpenDetail(null, "7d")}
          >
            <AppIcon name="bar-chart-2" size={14} />
            <span>Tabel detail</span>
          </button>
          <button
            type="button"
            className="pi-icon-mini"
            title="Segarkan data lokal"
            aria-label="Segarkan data lokal"
            disabled={loading}
            onClick={onRefresh}
          >
            <AppIcon name="rotate-ccw" size={14} />
          </button>
        </div>
      </div>

      {snapshot.cards.length === 0 ? (
        <div className="pi-usage-empty">
          <span className="pi-caption pi-text-tertiary">
            {loading ? "Membaca log lokal..." : "Belum ada data penggunaan lokal."}
          </span>
        </div>
      ) : (
        <div className="pi-usage-grid">
          {snapshot.cards.map((card) => {
            const color = toolBarColor(card.id);
            return (
              <div key={card.id} className="pi-usage-col">
                <div className="pi-usage-col-head">
                  <span className="pi-usage-tool-wrap">
                    {card.quotaSource === "Live" ? (
                      <span className="pi-usage-live-dot" title="Terhubung ke kuota live" />
                    ) : null}
                    <span className="pi-usage-tool pi-ellipsis">{card.name}</span>
                  </span>
                  <span className="pi-usage-plan" title={card.note ?? undefined}>
                    {card.plan}
                  </span>
                </div>

                <div className="pi-usage-windows">
                  {card.windows.map((win) => (
                    <div key={win.label} className="pi-usage-win">
                      <span className="pi-caption pi-text-tertiary pi-ellipsis">{win.label}</span>
                      <div className="pi-usage-win-stats pi-tabular">
                        {win.isLiveQuota ? (
                          <span className="pi-usage-pct">
                            <strong>{Math.round(win.usedPct)}%</strong>
                            <span className="pi-caption pi-text-tertiary"> terpakai</span>
                          </span>
                        ) : (
                          <span className="pi-usage-pct">
                            <strong>{formatTokens(win.tokens)}</strong>
                            <span className="pi-caption pi-text-tertiary"> tok</span>
                          </span>
                        )}
                        <span className="pi-usage-reset">{win.resetLabel}</span>
                      </div>
                      <div className="pi-usage-track">
                        <span
                          className="pi-usage-fill"
                          style={{
                            width: win.isLiveQuota
                              ? `${Math.min(100, Math.max(0, win.usedPct))}%`
                              : win.tokens > 0
                                ? "100%"
                                : "0%",
                            opacity: win.isLiveQuota ? 1 : 0.35,
                            background: color,
                          }}
                        />
                      </div>
                    </div>
                  ))}
                </div>

                <div className="pi-usage-foot">
                  <button
                    type="button"
                    className="pi-usage-foot-row pi-tabular"
                    onClick={() => onOpenDetail(card.id, "today")}
                  >
                    <span className="pi-usage-foot-top">
                      <span className="pi-text-tertiary">Hari ini</span>
                      <span className="pi-usage-foot-cost">
                        <strong>{formatUsd(card.todayCost)}</strong>
                        <AppIcon name="chevron-right" size={14} className="pi-text-tertiary" />
                      </span>
                    </span>
                    <span className="pi-usage-foot-val">{formatTokens(card.todayTokens)} token</span>
                  </button>
                  <button
                    type="button"
                    className="pi-usage-foot-row pi-tabular"
                    onClick={() => onOpenDetail(card.id, "7d")}
                  >
                    <span className="pi-usage-foot-top">
                      <span className="pi-text-tertiary">7 hari</span>
                      <span className="pi-usage-foot-cost">
                        <strong>{formatUsd(card.weekCost)}</strong>
                        <AppIcon name="chevron-right" size={14} className="pi-text-tertiary" />
                      </span>
                    </span>
                    <span className="pi-usage-foot-val">{formatTokens(card.weekTokens)} token</span>
                  </button>
                </div>
              </div>
            );
          })}
        </div>
      )}
    </div>
  );
}
