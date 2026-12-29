import { useState } from "react";
import { useAiUsage } from "../hooks/use-ai-usage";
import type { UsageRange } from "../types";
import { UsageDetailTable } from "./UsageDetailTable";
import { UsageOverview } from "./UsageOverview";

export function AiUsageTab() {
  const { snapshot, loading, refresh } = useAiUsage();
  const [mode, setMode] = useState<"overview" | "detail">("overview");
  const [enabledApps, setEnabledApps] = useState<string[]>([]);
  const [range, setRange] = useState<UsageRange>("7d");
  const [byDate, setByDate] = useState(false);

  const openDetail = (appId: string | null, nextRange: UsageRange) => {
    setEnabledApps(appId ? [appId] : []);
    setRange(nextRange);
    setMode("detail");
  };

  const toggleApp = (appId: string) => {
    setEnabledApps((cur) =>
      cur.includes(appId) ? cur.filter((id) => id !== appId) : [...cur, appId],
    );
  };

  return (
    <section className="pi-tab pi-usage-tab">
      {mode === "overview" ? (
        <UsageOverview
          snapshot={snapshot}
          loading={loading}
          onRefresh={() => void refresh(true)}
          onOpenDetail={openDetail}
        />
      ) : (
        <UsageDetailTable
          snapshot={snapshot}
          enabledApps={enabledApps}
          range={range}
          byDate={byDate}
          loading={loading}
          onBack={() => setMode("overview")}
          onToggleApp={toggleApp}
          onRange={setRange}
          onToggleByDate={() => setByDate((v) => !v)}
          onRefresh={() => void refresh(true)}
        />
      )}
    </section>
  );
}
