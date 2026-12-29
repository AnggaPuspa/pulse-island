import { describe, expect, it } from "vitest";
import type { AiUsageSnapshot, ToolUsageCard } from "./types";
import { activeCards, formatTokens, formatUsd, selectRows } from "./viewModel";

describe("ai-usage viewModel", () => {
  it("formats compact token counts and USD costs", () => {
    expect(formatTokens(0)).toBe("0");
    expect(formatTokens(420)).toBe("420");
    expect(formatTokens(956_500)).toBe("957K");
    expect(formatTokens(12_500)).toBe("12.5K");
    expect(formatTokens(26_400_000)).toBe("26.40M");
    expect(formatTokens(163_890_000)).toBe("163.9M");
    expect(formatUsd(0)).toBe("$0.00");
    expect(formatUsd(17.84)).toBe("$17.84");
  });

  it("filters rows by selected apps and sums totals accurately", () => {
    const snap: AiUsageSnapshot = {
      updatedAtMs: 0,
      cards: [],
      todayRows: [],
      weekRows: [
        {
          appId: "claude",
          app: "Claude",
          model: "claude-sonnet-5",
          input: 1000,
          cacheWrite: 200,
          cacheRead: 300,
          output: 500,
          total: 2000,
          costUsd: 1.25,
        },
        {
          appId: "antigravity",
          app: "Antigravity",
          model: "gemini-4-neon-high",
          input: 2000,
          cacheWrite: 0,
          cacheRead: 1000,
          output: 500,
          total: 3500,
          costUsd: 0.75,
        },
      ],
      monthRows: [],
      dailyRows: [],
    };

    const all = selectRows(snap, "7d", false, []);
    expect(all.rows).toHaveLength(2);
    expect(all.totals).toEqual({
      input: 3000,
      cacheWrite: 200,
      cacheRead: 1300,
      output: 1000,
      total: 5500,
      costUsd: 2,
    });

    const onlyClaude = selectRows(snap, "7d", false, ["claude"]);
    expect(onlyClaude.rows).toHaveLength(1);
    expect(onlyClaude.totals.total).toBe(2000);
    expect(onlyClaude.totals.costUsd).toBe(1.25);
  });

  it("keeps only cards with live quota or non-zero usage tokens", () => {
    const base = { plan: "Pro", detected: true, todayCost: 0, weekCost: 0, monthCost: 0 };
    const cards: ToolUsageCard[] = [
      {
        ...base, id: "claude", name: "Claude", quotaSource: "Lokal",
        todayTokens: 0, weekTokens: 0, monthTokens: 0,
        windows: [{ label: "5 jam", usedPct: 0, tokens: 0, resetLabel: "—", isLiveQuota: false }],
      },
      {
        ...base, id: "codex", name: "Codex", quotaSource: "Live",
        todayTokens: 0, weekTokens: 0, monthTokens: 0,
        windows: [{ label: "5 jam", usedPct: 22, tokens: 0, resetLabel: "dlm 3j", isLiveQuota: true }],
      },
      {
        ...base, id: "antigravity", name: "Antigravity", quotaSource: "Lokal",
        todayTokens: 283_000, weekTokens: 283_000, monthTokens: 283_000,
        windows: [{ label: "Gemini mingguan", usedPct: 0, tokens: 283_000, resetLabel: "dlm 6h", isLiveQuota: false }],
      },
    ];
    expect(activeCards(cards).map((c) => c.id)).toEqual(["codex", "antigravity"]);
  });
});
