import type { Dispatch, SetStateAction } from "react";
import { invokeCommand } from "../shared/tauri/invoke-command";
import type { AgentSession } from "../features/agent-activity/logic/agent-types";
import type { ClipboardItem } from "../features/clipboard/logic/clipboard-types";
import { mergeMediaSnapshot, type MediaSnapshot } from "../features/media/logic/media-types";
import type { ServiceStatus } from "../features/service-status/logic/service-status";
import type { AppSettings } from "../features/settings/logic/settings-types";
import type { RoutineItem, RoutineSnapshot, ShelfItem } from "./model-types";

export interface NativeSetters {
  setSettings: Dispatch<SetStateAction<AppSettings>>;
  setMedia: Dispatch<SetStateAction<MediaSnapshot>>;
  setSessions: Dispatch<SetStateAction<AgentSession[]>>;
  setClipboard: Dispatch<SetStateAction<ClipboardItem[]>>;
  setShelf: Dispatch<SetStateAction<ShelfItem[]>>;
  setRoutines: Dispatch<SetStateAction<RoutineItem[]>>;
  setRoutinesOffline: Dispatch<SetStateAction<boolean>>;
  setQueueCount: Dispatch<SetStateAction<number>>;
  setBanks: Dispatch<SetStateAction<string[]>>;
  setFullscreen: Dispatch<SetStateAction<boolean>>;
  setServices: Dispatch<SetStateAction<ServiceStatus[]>>;
}

export async function pullNative(setters: NativeSetters): Promise<void> {
  await pullLive(setters);
  await pullSlow(setters);
  const hidden = await invokeCommand<boolean>("is_fullscreen");
  if (hidden !== null) setters.setFullscreen(hidden);
}

export async function pullLive(setters: NativeSetters): Promise<void> {
  await pullCore(setters);
  const pending = await invokeCommand<number>("note_queue_count");
  if (pending !== null) setters.setQueueCount(pending);
  const nextServices = await invokeCommand<ServiceStatus[]>("service_status");
  if (nextServices) setters.setServices(nextServices);
}

async function pullCore(setters: NativeSetters): Promise<void> {
  const nextMedia = await invokeCommand<MediaSnapshot>("media_snapshot");
  if (nextMedia) setters.setMedia((current) => mergeMediaSnapshot(current, nextMedia));
  const nextSessions = await invokeCommand<AgentSession[]>("agent_sessions");
  if (nextSessions) setters.setSessions(nextSessions);
  const nextClipboard = await invokeCommand<ClipboardItem[]>("clipboard_items");
  if (nextClipboard) setters.setClipboard(nextClipboard);
}

async function pullSlow(setters: NativeSetters): Promise<void> {
  const nextSettings = await invokeCommand<AppSettings>("load_settings");
  if (nextSettings) setters.setSettings(nextSettings);
  const nextShelf = await invokeCommand<ShelfItem[]>("shelf_items");
  if (nextShelf) setters.setShelf(nextShelf);
  const nextRoutines = await invokeCommand<RoutineSnapshot>("routine_items");
  if (nextRoutines) {
    setters.setRoutines(nextRoutines.items);
    setters.setRoutinesOffline(nextRoutines.offline);
  }
  const nextBanks = await invokeCommand<string[]>("list_banks");
  if (nextBanks?.length) setters.setBanks(nextBanks);
}

export async function pullStatus(setServices: Dispatch<SetStateAction<ServiceStatus[]>>): Promise<void> {
  const next = await invokeCommand<ServiceStatus[]>("service_status");
  if (next) setServices(next);
}
