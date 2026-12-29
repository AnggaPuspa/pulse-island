import { useCallback, useEffect, useState } from "react";
import { invokeCommand } from "../../../shared/tauri/invoke-command";
import type { DetectedTool } from "../logic/agent-types";

export function useAgentsAdmin(enabled: boolean) {
  const [tools, setTools] = useState<DetectedTool[]>([]);
  const [error, setError] = useState<string | null>(null);

  const refreshTools = useCallback(async () => {
    if (!enabled) return;
    const data = await invokeCommand<DetectedTool[]>("agents_detect_tools");
    if (data) setTools(data);
  }, [enabled]);

  useEffect(() => {
    void refreshTools();
  }, [refreshTools]);

  const installHooks = useCallback(async (tool: string) => {
    setError(null);
    try {
      const data = await invokeCommand<DetectedTool[]>("agents_install_hooks", { tool });
      if (data) setTools(data);
    } catch (err) {
      setError(String(err));
    }
  }, []);

  const removeHooks = useCallback(async (tool: string) => {
    setError(null);
    try {
      const data = await invokeCommand<DetectedTool[]>("agents_remove_hooks", { tool });
      if (data) setTools(data);
    } catch (err) {
      setError(String(err));
    }
  }, []);

  const setToolMode = useCallback(async (tool: string, mode: "answer" | "notify") => {
    setError(null);
    const data = await invokeCommand<DetectedTool[]>("agents_set_tool_mode", { tool, mode });
    if (data) setTools(data);
  }, []);

  const answerRequest = useCallback(
    (requestId: string, key: string, answers?: unknown) =>
      invokeCommand("agents_answer", { requestId, key, answers: answers ?? null }),
    [],
  );

  const handBackRequest = useCallback(
    (requestId: string) => invokeCommand("agents_hand_back", { requestId }),
    [],
  );

  return {
    tools,
    error,
    refreshTools,
    installHooks,
    removeHooks,
    setToolMode,
    answerRequest,
    handBackRequest,
  };
}
