import { listen } from "@tauri-apps/api/event";
import { useCallback, useEffect, useRef, type Dispatch, type MutableRefObject, type SetStateAction } from "react";
import { invokeCommand } from "../../../shared/tauri/invoke-command";
import { isTauriRuntime } from "../../../shared/tauri/is-tauri-runtime";
import { HOVER_CLOSE_DELAY_MS, HOVER_OPEN_DELAY_MS, HOVER_PANEL_DELAY_MS } from "../logic/pill-constants";
import {
  hoverCloseElapsed,
  hoverCursorEntered,
  hoverCursorLeft,
  hoverDelayElapsed,
  hoverPanelElapsed,
} from "../logic/pill-state";
import type { PillSnapshot, PillTrigger } from "../logic/pill-types";

interface HoverBindings {
  onPointerEnter: () => void;
  onPointerLeave: () => void;
}

export function useHoverBindings(
  setSnapshot: Dispatch<SetStateAction<PillSnapshot>>,
  trigger: PillTrigger,
  hasActivity: boolean,
  suspendHover = false,
): HoverBindings {
  const hoverTimer = useRef<number | null>(null);
  const panelTimer = useRef<number | null>(null);
  const closeTimer = useRef<number | null>(null);
  const suspendRef = useRef(suspendHover);
  suspendRef.current = suspendHover;
  const clearTimers = useCallback(() => clearHoverTimers(hoverTimer, panelTimer, closeTimer), []);
  useEffect(() => {
    if (suspendHover) {
      clearTimers();
      setSnapshot((current) => (current.hoverArmed ? { ...current, hoverArmed: false } : current));
    }
  }, [clearTimers, setSnapshot, suspendHover]);
  const onPointerEnter = useCallback(() => {
    if (suspendRef.current) return;
    armHover(setSnapshot, trigger, hoverTimer, panelTimer);
  }, [setSnapshot, trigger]);
  const onPointerLeave = useCallback(() => {
    clearTimers();
    setSnapshot((current) => hoverCursorLeft(current));
    closeTimer.current = window.setTimeout(() => {
      setSnapshot((current) => hoverCloseElapsed(current, hasActivity));
    }, HOVER_CLOSE_DELAY_MS);
  }, [clearTimers, hasActivity, setSnapshot]);
  return { onPointerEnter, onPointerLeave };
}

function clearHoverTimers(...timers: Array<MutableRefObject<number | null>>): void {
  for (const timer of timers) {
    if (timer.current) window.clearTimeout(timer.current);
  }
}

function armHover(
  setSnapshot: Dispatch<SetStateAction<PillSnapshot>>,
  trigger: PillTrigger,
  hoverTimer: MutableRefObject<number | null>,
  panelTimer: MutableRefObject<number | null>,
): void {
  setSnapshot((current) => hoverCursorEntered(current));
  hoverTimer.current = window.setTimeout(() => {
    setSnapshot((current) => hoverDelayElapsed(current, trigger));
  }, HOVER_OPEN_DELAY_MS);
  if (trigger !== "hover") return;
  panelTimer.current = window.setTimeout(() => {
    setSnapshot((current) => hoverPanelElapsed(current, "hover"));
  }, HOVER_PANEL_DELAY_MS);
}

export function useNativePointer(onEnter: () => void, onLeave: () => void, onClick: () => void): void {
  useEffect(() => {
    if (!isTauriRuntime()) return undefined;
    return subscribePointer(onEnter, onLeave, onClick);
  }, [onClick, onEnter, onLeave]);
}

function subscribePointer(onEnter: () => void, onLeave: () => void, onClick: () => void): () => void {
  const enter = listen("pill-pointer-enter", () => onEnter());
  const leave = listen("pill-pointer-leave", () => onLeave());
  const click = listen("pill-click", () => onClick());
  void invokeCommand<boolean>("cursor_over_pill").then((over) => {
    if (over) onEnter();
  });
  return () => {
    void enter.then((fn) => fn());
    void leave.then((fn) => fn());
    void click.then((fn) => fn());
  };
}
