import { listen } from "@tauri-apps/api/event";
import { useEffect, useMemo, useState } from "react";
import { invokeCommand } from "../../../shared/tauri/invoke-command";
import { isTauriRuntime } from "../../../shared/tauri/is-tauri-runtime";
import type { AppSettings } from "../../settings/logic/settings-types";
import {
  emptyMonitorSnapshot,
  type MonitorSnapshot,
  type MonitorView,
  type ProcessSort,
} from "../types";
import { computeMonitorNeeds } from "../viewModel";

export function useSystemMonitor(
  settings: AppSettings,
  view: MonitorView,
  processesOpen: boolean,
) {
  const [snapshot, setSnapshot] = useState<MonitorSnapshot>(emptyMonitorSnapshot);
  const [processSort, setProcessSort] = useState<ProcessSort>("cpu");
  const needs = useMemo(
    () => computeMonitorNeeds(view, settings, processesOpen),
    [view, settings, processesOpen],
  );
  const needsKey = JSON.stringify(needs);

  useEffect(() => {
    if (!isTauriRuntime()) return;
    void invokeCommand("monitor_set_view", { view, needs });
    if (view !== "none") {
      void invokeCommand<MonitorSnapshot>("monitor_get_snapshot").then((snap) => {
        if (snap) setSnapshot(snap);
      });
    }
  }, [view, needsKey, settings.monitor.collapsedIntervalMs]);

  useEffect(() => {
    if (!isTauriRuntime() || view === "none" || !settings.modules.monitor) return undefined;
    const unlisten = listen<MonitorSnapshot>("monitor://snapshot", (event) => {
      setSnapshot(event.payload);
    });
    return () => {
      void unlisten.then((fn) => fn());
    };
  }, [view, settings.modules.monitor]);

  const selectGpu = (luid: string) => {
    if (!isTauriRuntime()) return;
    void invokeCommand("monitor_set_gpu", { luid });
  };

  const changeProcessSort = (sort: ProcessSort) => {
    setProcessSort(sort);
    if (!isTauriRuntime()) return;
    void invokeCommand("monitor_set_process_sort", { sort });
  };

  return {
    snapshot,
    processSort,
    selectGpu,
    changeProcessSort,
  };
}
