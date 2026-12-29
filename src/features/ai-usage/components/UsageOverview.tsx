import { AppIcon } from "../../../shared/design/icons/AppIcon";
import { Heading } from "../../../shared/design/typography/Heading";
import type { AiUsageSnapshot, UsageRange } from "../types";
import { activeCards, formatTokens, formatUsd, toolBarColor } from "../viewModel";

interface UsageOverviewProps {
  snapshot: AiUsageSnapshot;
  loading: boolean;
  onRefresh: () => void;
  onOpenDetail: (appId: string | null, range: UsageRange) => void;
}

export function UsageOverview({ snapshot, loading, onRefresh, onOpenDetail }: UsageOverviewProps) {
  const cards = activeCards(snapshot.cards);
  const gridClass = cards.length <= 2 ? "pi-usage-grid pi-usage-grid-wide" : "pi-usage-grid";

  return (
    <div className="pi-usage-shell">
      <div className="pi-tab-header">
        <Heading>Penggunaan AI</Heading>
        <div className="pi-usage-head-actions">
          {cards.length > 0 ? (
            <button
              type="button"
              className="pi-chip-mini"
              onClick={() => onOpenDetail(null, "7d")}
            >
              <AppIcon name="bar-chart-2" size={14} />
              <span>Tabel detail</span>
            </button>
          ) : null}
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

      {cards.length === 0 ? (
        <div className="pi-usage-empty" role="status">
          <span className="pi-label-strong">
            {loading ? "Membaca data penggunaan..." : "Belum ada data penggunaan AI"}
          </span>
          <span className="pi-caption pi-text-tertiary">
            {loading
              ? "Memeriksa sesi lokal dan kuota aktif."
              : "Data muncul otomatis dari sesi lokal atau kuota aktif."}
          </span>
          {!loading ? (
            <button type="button" className="pi-chip-mini" onClick={onRefresh}>
              Segarkan
            </button>
          ) : null}
        </div>
      ) : (
        <div
          className={gridClass}
          style={{ gridTemplateColumns: `repeat(${Math.min(cards.length, 3)}, minmax(0, 1fr))` }}
        >
          {cards.map((card) => {
            const color = toolBarColor(card.id);
            const activeWins = card.windows.filter((w) => w.isLiveQuota || w.tokens > 0);
            const windows = activeWins.length > 0 ? activeWins : card.windows;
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
                  {windows.map((win) => (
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
                            opacity: win.isLiveQuota ? 1 : 0.45,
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
