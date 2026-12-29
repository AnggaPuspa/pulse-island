import type { AiUsageSnapshot, ToolUsageCard, UsageRange, UsageRow } from "./types";

export function activeCards(cards: readonly ToolUsageCard[]): ToolUsageCard[] {
  return cards.filter(
    (card) =>
      card.quotaSource === "Live"
      || card.todayTokens > 0
      || card.weekTokens > 0
      || card.monthTokens > 0
      || card.windows.some((w) => w.isLiveQuota || w.tokens > 0),
  );
}

export interface UsageTotals {
  input: number;
  cacheWrite: number;
  cacheRead: number;
  output: number;
  total: number;
  costUsd: number;
}

export function formatTokens(n: number): string {
  if (!Number.isFinite(n) || n <= 0) return "0";
  if (n >= 1_000_000) {
    const val = n / 1_000_000;
    return val >= 100 ? `${val.toFixed(1)}M` : `${val.toFixed(2).replace(/\.00$/, "")}M`;
  }
  if (n >= 1_000) {
    const val = n / 1_000;
    return val >= 100 ? `${Math.round(val)}K` : `${val.toFixed(1).replace(/\.0$/, "")}K`;
  }
  return String(Math.round(n));
}

export function formatUsd(usd: number): string {
  if (!Number.isFinite(usd) || usd <= 0) return "$0.00";
  return `$${usd.toFixed(2)}`;
}

export function toolBarColor(appId: string): string {
  if (appId === "claude") return "#D98A6C";
  if (appId === "codex") return "#6FCF97";
  if (appId === "cursor") return "#E6C27A";
  if (appId === "grok") return "#7AA2F7";
  return "#B19CF6";
}

export function selectRows(
  snapshot: AiUsageSnapshot,
  range: UsageRange,
  byDate: boolean,
  enabledApps: readonly string[],
): { rows: UsageRow[]; totals: UsageTotals } {
  const source = pickSourceRows(snapshot, range, byDate);
  const allowAll = enabledApps.length === 0;
  const rows = source.filter((r) => allowAll || enabledApps.includes(r.appId));

  const totals = rows.reduce<UsageTotals>(
    (acc, r) => ({
      input: acc.input + r.input,
      cacheWrite: acc.cacheWrite + r.cacheWrite,
      cacheRead: acc.cacheRead + r.cacheRead,
      output: acc.output + r.output,
      total: acc.total + r.total,
      costUsd: Math.round((acc.costUsd + r.costUsd) * 100) / 100,
    }),
    { input: 0, cacheWrite: 0, cacheRead: 0, output: 0, total: 0, costUsd: 0 },
  );
  return { rows, totals };
}

function pickSourceRows(
  snapshot: AiUsageSnapshot,
  range: UsageRange,
  byDate: boolean,
): UsageRow[] {
  if (!byDate) {
    if (range === "today") return snapshot.todayRows;
    if (range === "7d") return snapshot.weekRows;
    return snapshot.monthRows;
  }
  const daysBack = range === "today" ? 1 : range === "7d" ? 7 : 30;
  const cutoff = localDateCutoff(daysBack - 1);
  return snapshot.dailyRows.filter((r) => !r.date || r.date >= cutoff);
}

function localDateCutoff(daysAgo: number): string {
  const d = new Date();
  d.setDate(d.getDate() - daysAgo);
  const y = d.getFullYear();
  const m = String(d.getMonth() + 1).padStart(2, "0");
  const day = String(d.getDate()).padStart(2, "0");
  return `${y}-${m}-${day}`;
}
