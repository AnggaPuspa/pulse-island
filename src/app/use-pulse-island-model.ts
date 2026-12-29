import { useCallback, useEffect, useMemo, useState, type Dispatch, type SetStateAction } from "react";
import { expireStaleSessions } from "../features/agent-activity/logic/agent-session-store";
import type { AgentSession } from "../features/agent-activity/logic/agent-types";
import type { ClipboardItem } from "../features/clipboard/logic/clipboard-types";
import { emptyMediaSnapshot, type MediaSnapshot } from "../features/media/logic/media-types";
import type { ServiceStatus } from "../features/service-status/logic/service-status";
import { defaultSettings, type AppSettings } from "../features/settings/logic/settings-types";
import { createIdleTimer, tickTimer, type TimerState } from "../features/timer/logic/timer-engine";
import { isTauriRuntime } from "../shared/tauri/is-tauri-runtime";
import { buildActivities } from "./compact-activities";
import { clockTickMs } from "./model-clock";
import { pullLive, pullNative, pullStatus, type NativeSetters } from "./model-refresh";
import type { RoutineItem, ShelfItem } from "./model-types";
import { useLiveEvents } from "./use-live-events";

export type { RoutineItem, RoutineSnapshot, ShelfItem } from "./model-types";

const LIVE_POLL_MS = 15_000;
const SLOW_POLL_MS = 30_000;
const STATUS_POLL_MS = 90_000;

type ClockSetters = {
  setServices: Dispatch<SetStateAction<ServiceStatus[]>>;
  setNowMs: Dispatch<SetStateAction<number>>;
  setTimer: Dispatch<SetStateAction<TimerState>>;
  setClipboardPaused: Dispatch<SetStateAction<boolean>>;
};

export function usePulseIslandModel() {
  const stored = useStoredValues();
  const setters = useStableSetters(stored);
  const refreshNative = useCallback(() => pullNative(setters), [setters]);
  const refreshLive = useCallback(() => pullLive(setters), [setters]);
  const refreshStatus = useCallback(() => pullStatus(setters.setServices), [setters]);
  useModelClock(stored, setters, refreshNative, refreshLive, refreshStatus);
  useLiveEvents(setters);
  const activities = useMemo(() => buildActivities(activityInput(stored)), [stored]);
  return assembleModel(stored, setters, activities, refreshNative);
}

function useModelClock(
  stored: StoredValues,
  setters: NativeSetters & ClockSetters,
  refreshNative: () => Promise<void>,
  refreshLive: () => Promise<void>,
  refreshStatus: () => Promise<void>,
): void {
  const tickMs = clockTickMs(stored.timer, stored.sessions);
  useEffect(() => {
    void refreshNative();
    void refreshStatus();
    const livePoll = window.setInterval(() => void refreshLive(), LIVE_POLL_MS);
    const slowPoll = window.setInterval(() => void refreshNative(), SLOW_POLL_MS);
    const statusPoll = window.setInterval(() => void refreshStatus(), STATUS_POLL_MS);
    return () => clearModelClock(livePoll, slowPoll, statusPoll);
  }, [refreshLive, refreshNative, refreshStatus]);
  useEffect(() => {
    const clock = window.setInterval(() => tickClock(setters), tickMs);
    return () => window.clearInterval(clock);
  }, [setters, tickMs]);
}

function clearModelClock(livePoll: number, slowPoll: number, statusPoll: number): void {
  window.clearInterval(livePoll);
  window.clearInterval(slowPoll);
  window.clearInterval(statusPoll);
}

function tickClock(setters: NativeSetters & ClockSetters): void {
  const stamp = Date.now();
  setters.setNowMs(stamp);
  setters.setTimer((current) => tickTimer(current, stamp));
  setters.setSessions((current) => expireStaleSessions(current, stamp));
}

function activityInput(stored: StoredValues) {
  return {
    modules: stored.settings.modules,
    services: stored.services,
    sessions: stored.sessions,
    nowMs: stored.nowMs,
    timer: stored.timer,
    media: stored.media,
  };
}

interface StoredValues {
  settings: AppSettings;
  media: MediaSnapshot;
  sessions: AgentSession[];
  services: ServiceStatus[];
  clipboard: ClipboardItem[];
  clipboardPaused: boolean;
  timer: TimerState;
  shelf: ShelfItem[];
  routines: RoutineItem[];
  routinesOffline: boolean;
  queueCount: number;
  banks: string[];
  fullscreen: boolean;
  nowMs: number;
  setSettings: Dispatch<SetStateAction<AppSettings>>;
  setMedia: Dispatch<SetStateAction<MediaSnapshot>>;
  setSessions: Dispatch<SetStateAction<AgentSession[]>>;
  setServices: Dispatch<SetStateAction<ServiceStatus[]>>;
  setClipboard: Dispatch<SetStateAction<ClipboardItem[]>>;
  setClipboardPaused: Dispatch<SetStateAction<boolean>>;
  setTimer: Dispatch<SetStateAction<TimerState>>;
  setShelf: Dispatch<SetStateAction<ShelfItem[]>>;
  setRoutines: Dispatch<SetStateAction<RoutineItem[]>>;
  setRoutinesOffline: Dispatch<SetStateAction<boolean>>;
  setQueueCount: Dispatch<SetStateAction<number>>;
  setBanks: Dispatch<SetStateAction<string[]>>;
  setFullscreen: Dispatch<SetStateAction<boolean>>;
  setNowMs: Dispatch<SetStateAction<number>>;
}

function useStoredValues(): StoredValues {
  const [settings, setSettings] = useState<AppSettings>(defaultSettings);
  const [media, setMedia] = useState<MediaSnapshot>(emptyMediaSnapshot);
  const [sessions, setSessions] = useState<AgentSession[]>([]);
  const [services, setServices] = useState<ServiceStatus[]>([]);
  const [clipboard, setClipboard] = useState<ClipboardItem[]>([]);
  const [clipboardPaused, setClipboardPaused] = useState(false);
  const [timer, setTimer] = useState<TimerState>(createIdleTimer);
  const [shelf, setShelf] = useState<ShelfItem[]>([]);
  const [routines, setRoutines] = useState<RoutineItem[]>([]);
  const [routinesOffline, setRoutinesOffline] = useState(false);
  const [queueCount, setQueueCount] = useState(0);
  const [banks, setBanks] = useState<string[]>(["personal"]);
  const [fullscreen, setFullscreen] = useState(false);
  const [nowMs, setNowMs] = useState(() => Date.now());
  return {
    settings, setSettings, media, setMedia, sessions, setSessions, services, setServices,
    clipboard, setClipboard, clipboardPaused, setClipboardPaused, timer, setTimer,
    shelf, setShelf, routines, setRoutines, routinesOffline, setRoutinesOffline,
    queueCount, setQueueCount, banks, setBanks, fullscreen, setFullscreen, nowMs, setNowMs,
  };
}

function useStableSetters(stored: StoredValues): NativeSetters & ClockSetters {
  return useMemo(() => pickSetters(stored), [
    stored.setSettings, stored.setMedia, stored.setSessions, stored.setServices, stored.setClipboard,
    stored.setShelf, stored.setRoutines, stored.setRoutinesOffline, stored.setQueueCount, stored.setBanks,
    stored.setFullscreen, stored.setNowMs, stored.setTimer,
  ]);
}

function pickSetters(stored: StoredValues): NativeSetters & ClockSetters {
  return {
    setSettings: stored.setSettings,
    setMedia: stored.setMedia,
    setSessions: stored.setSessions,
    setServices: stored.setServices,
    setClipboard: stored.setClipboard,
    setShelf: stored.setShelf,
    setRoutines: stored.setRoutines,
    setRoutinesOffline: stored.setRoutinesOffline,
    setQueueCount: stored.setQueueCount,
    setBanks: stored.setBanks,
    setFullscreen: stored.setFullscreen,
    setNowMs: stored.setNowMs,
    setTimer: stored.setTimer,
    setClipboardPaused: stored.setClipboardPaused,
  };
}

function assembleModel(
  stored: StoredValues,
  setters: NativeSetters & ClockSetters,
  activities: ReturnType<typeof buildActivities>,
  refreshNative: () => Promise<void>,
) {
  return {
    settings: stored.settings,
    setSettings: setters.setSettings,
    media: stored.media,
    sessions: stored.sessions,
    services: stored.services,
    clipboard: stored.clipboard,
    clipboardPaused: stored.clipboardPaused,
    setClipboardPaused: setters.setClipboardPaused,
    timer: stored.timer,
    setTimer: setters.setTimer,
    shelf: stored.shelf,
    routines: stored.routines,
    routinesOffline: stored.routinesOffline,
    queueCount: stored.queueCount,
    banks: stored.banks,
    fullscreen: stored.fullscreen,
    setFullscreen: setters.setFullscreen,
    activities,
    nativeReady: isTauriRuntime(),
    refreshNative,
  };
}
