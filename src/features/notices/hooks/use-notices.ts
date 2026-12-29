import { useCallback, useEffect, useRef, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { invokeCommand } from "../../../shared/tauri/invoke-command";
import { emptyNoticesSnapshot, type NoticeItem, type NoticesSnapshot } from "../types";

export function useNotices(enabled: boolean, toastDurationSec: number) {
  const [snapshot, setSnapshot] = useState<NoticesSnapshot>(emptyNoticesSnapshot);
  const [toast, setToast] = useState<NoticeItem | null>(null);
  const timerRef = useRef<number | null>(null);

  const refresh = useCallback(async (forceWindows = false) => {
    if (!enabled) return;
    const data = await invokeCommand<NoticesSnapshot>("notices_list", { refresh: forceWindows });
    if (data) setSnapshot(data);
  }, [enabled]);

  useEffect(() => {
    if (!enabled) {
      setToast(null);
      return;
    }
    void refresh(false);
    let active = true;
    const unlistenChanged = listen<NoticesSnapshot>("notices://changed", (ev) => {
      if (active) setSnapshot(ev.payload);
    });
    const unlistenArrived = listen<NoticeItem>("notices://arrived", (ev) => {
      if (!active) return;
      setToast(ev.payload);
      if (timerRef.current) window.clearTimeout(timerRef.current);
      const ms = Math.min(10, Math.max(1, toastDurationSec)) * 1000;
      timerRef.current = window.setTimeout(() => setToast(null), ms);
    });
    return () => {
      active = false;
      if (timerRef.current) window.clearTimeout(timerRef.current);
      void unlistenChanged.then((fn) => fn());
      void unlistenArrived.then((fn) => fn());
    };
  }, [enabled, refresh, toastDurationSec]);

  const requestAccess = useCallback(async () => {
    await invokeCommand("notices_request_access");
    await refresh(true);
  }, [refresh]);

  const markRead = useCallback((ids: string[]) => invokeCommand("notices_mark_read", { ids }), []);
  const remove = useCallback(
    (id: string): Promise<boolean | null> => invokeCommand<boolean>("notices_remove", { id }),
    [],
  );
  const clear = useCallback(() => invokeCommand("notices_clear"), []);
  const copyOtp = useCallback((id: string) => invokeCommand("notices_copy_otp", { id }), []);
  const openPrivacy = useCallback(() => invokeCommand("notices_open_privacy_settings"), []);
  const openApp = useCallback((appId: string) => invokeCommand("notices_open_app", { appId }), []);
  const addToPlanner = useCallback(
    (id: string, kind: "event" | "todo") => invokeCommand("notices_add_to_planner", { id, kind }),
    [],
  );
  const setAppRule = useCallback(
    (appId: string, rule: "allow" | "silent" | "ignore") =>
      invokeCommand("notices_set_app_rule", { appId, rule }),
    [],
  );

  return {
    snapshot,
    toast,
    dismissToast: () => setToast(null),
    refresh,
    requestAccess,
    markRead,
    remove,
    clear,
    copyOtp,
    openPrivacy,
    openApp,
    addToPlanner,
    setAppRule,
  };
}
