import { describe, expect, it } from "vitest";
import type { AiUsageSnapshot } from "./types";
import { formatTokens, formatUsd, selectRows } from "./viewModel";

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
});
