export type UsageRange = "today" | "7d" | "30d";

export interface QuotaWindow {
  label: string;
  usedPct: number;
  tokens: number;
  resetLabel: string;
  isLiveQuota: boolean;
}

export interface ToolUsageCard {
  id: string;
  name: string;
  plan: string;
  detected: boolean;
  quotaSource: string;
  windows: QuotaWindow[];
  todayTokens: number;
  todayCost: number;
  weekTokens: number;
  weekCost: number;
  monthTokens: number;
  monthCost: number;
  note?: string | null;
}

export interface UsageRow {
  appId: string;
  app: string;
  model: string;
  date?: string | null;
  input: number;
  cacheWrite: number;
  cacheRead: number;
  output: number;
  total: number;
  costUsd: number;
}

export interface AiUsageSnapshot {
  updatedAtMs: number;
  cards: ToolUsageCard[];
  todayRows: UsageRow[];
  weekRows: UsageRow[];
  monthRows: UsageRow[];
  dailyRows: UsageRow[];
}

export function emptyAiUsageSnapshot(): AiUsageSnapshot {
  return {
    updatedAtMs: 0,
    cards: [],
    todayRows: [],
    weekRows: [],
    monthRows: [],
    dailyRows: [],
  };
}
