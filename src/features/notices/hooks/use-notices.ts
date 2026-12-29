import { useCallback, useEffect, useRef, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { invokeCommand } from "../../../shared/tauri/invoke-command";
import {
  emptyLiveCall,
  emptyNoticesSnapshot,
  type LiveCallSnapshot,
  type NoticeItem,
  type NoticesSnapshot,
} from "../types";

const CALL_MAX_RING_MS = 60_000;
const HOVER_LEAVE_DISMISS_MS = 2_000;

export function useNotices(enabled: boolean, toastDurationSec: number) {
  const [snapshot, setSnapshot] = useState<NoticesSnapshot>(emptyNoticesSnapshot);
  const [toast, setToast] = useState<NoticeItem | null>(null);
  const [liveCall, setLiveCall] = useState<LiveCallSnapshot>(emptyLiveCall);
  const [callElapsedSec, setCallElapsedSec] = useState(0);
  const timerRef = useRef<number | null>(null);
  const hoveredRef = useRef(false);
  const toastRef = useRef<NoticeItem | null>(null);
  toastRef.current = toast;

  const clearToastTimer = useCallback(() => {
    if (timerRef.current !== null) {
      window.clearTimeout(timerRef.current);
      timerRef.current = null;
    }
  }, []);

  const scheduleDismiss = useCallback((ms: number) => {
    clearToastTimer();
    timerRef.current = window.setTimeout(() => {
      timerRef.current = null;
      setToast(null);
    }, ms);
  }, [clearToastTimer]);

  const dismissToast = useCallback(() => {
    clearToastTimer();
    hoveredRef.current = false;
    setToast(null);
  }, [clearToastTimer]);

  const setToastHovered = useCallback((hovered: boolean) => {
    hoveredRef.current = hovered;
    const current = toastRef.current;
    if (!current || current.kind === "call") return;
    if (hovered) {
      clearToastTimer();
    } else {
      scheduleDismiss(HOVER_LEAVE_DISMISS_MS);
    }
  }, [clearToastTimer, scheduleDismiss]);

  const refresh = useCallback(async (forceWindows = false) => {
    if (!enabled) return;
    const data = await invokeCommand<NoticesSnapshot>("notices_list", { refresh: forceWindows });
    if (data) setSnapshot(data);
  }, [enabled]);

  useEffect(() => {
    if (!enabled) {
      dismissToast();
      setLiveCall(emptyLiveCall());
      return;
    }
    void refresh(false);
    void invokeCommand<LiveCallSnapshot>("notices_live_call").then((snap) => {
      if (snap) setLiveCall(snap);
    });
    let active = true;
    const unlistenChanged = listen<NoticesSnapshot>("notices://changed", (ev) => {
      if (active) setSnapshot(ev.payload);
    });
    const unlistenLiveCall = listen<LiveCallSnapshot>("notices://live-call", (ev) => {
      if (active) setLiveCall(ev.payload);
    });
    const unlistenCleared = listen<number>("notices://cleared", (ev) => {
      if (!active) return;
      setToast((current) => {
        if (current?.windowsId === ev.payload) {
          clearToastTimer();
          hoveredRef.current = false;
          return null;
        }
        return current;
      });
    });
    const unlistenArrived = listen<NoticeItem>("notices://arrived", (ev) => {
      if (!active) return;
      hoveredRef.current = false;
      setToast(ev.payload);
      if (ev.payload.kind === "call") {
        scheduleDismiss(CALL_MAX_RING_MS);
      } else {
        const ms = Math.min(10, Math.max(3, toastDurationSec)) * 1000;
        scheduleDismiss(ms);
      }
    });
    return () => {
      active = false;
      clearToastTimer();
      void unlistenChanged.then((fn) => fn());
      void unlistenLiveCall.then((fn) => fn());
      void unlistenCleared.then((fn) => fn());
      void unlistenArrived.then((fn) => fn());
    };
  }, [enabled, refresh, toastDurationSec, clearToastTimer, dismissToast, scheduleDismiss]);

  useEffect(() => {
    if (!liveCall.active) {
      setCallElapsedSec(0);
      return;
    }
    const baseMs = liveCall.startedAtMs > 0 ? liveCall.startedAtMs : Date.now();
    const update = () => setCallElapsedSec(Math.max(0, Math.floor((Date.now() - baseMs) / 1000)));
    update();
    const id = window.setInterval(update, 1000);
    return () => window.clearInterval(id);
  }, [liveCall.active, liveCall.startedAtMs]);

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
    liveCall,
    callElapsedSec,
    dismissToast,
    setToastHovered,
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
