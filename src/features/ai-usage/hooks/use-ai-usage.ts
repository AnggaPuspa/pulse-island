import { useCallback, useEffect, useState } from "react";
import { invokeCommand } from "../../../shared/tauri/invoke-command";
import { emptyAiUsageSnapshot, type AiUsageSnapshot } from "../types";

export function useAiUsage() {
  const [snapshot, setSnapshot] = useState<AiUsageSnapshot>(emptyAiUsageSnapshot);
  const [loading, setLoading] = useState(false);

  const refresh = useCallback(async (force = false) => {
    setLoading(true);
    try {
      const next = await invokeCommand<AiUsageSnapshot>("ai_usage_get_snapshot", { force });
      if (next) setSnapshot(next);
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    void refresh(false);
  }, [refresh]);

  return { snapshot, loading, refresh };
}
