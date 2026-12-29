import { listen } from "@tauri-apps/api/event";
import { useEffect } from "react";
import { invokeCommand } from "../shared/tauri/invoke-command";
import { isTauriRuntime } from "../shared/tauri/is-tauri-runtime";
import type { AgentSession } from "../features/agent-activity/logic/agent-types";
import type { ClipboardItem } from "../features/clipboard/logic/clipboard-types";
import { mergeMediaSnapshot, type MediaSnapshot } from "../features/media/logic/media-types";
import type { NativeSetters } from "./model-refresh";

export function useLiveEvents(setters: NativeSetters): void {
  useEffect(() => {
    if (!isTauriRuntime()) return undefined;
    const unlistenMedia = listen("media-changed", () => {
      void pullMedia(setters);
    });
    const unlistenClipboard = listen("clipboard-changed", () => {
      void pullClipboard(setters);
    });
    const unlistenAgents = listen("agents-changed", () => {
      void pullAgents(setters);
    });
    return () => {
      void unlistenMedia.then((fn) => fn());
      void unlistenClipboard.then((fn) => fn());
      void unlistenAgents.then((fn) => fn());
    };
  }, [setters]);
}

async function pullMedia(setters: NativeSetters): Promise<void> {
  const nextMedia = await invokeCommand<MediaSnapshot>("media_snapshot");
  if (nextMedia) setters.setMedia((current) => mergeMediaSnapshot(current, nextMedia));
}

async function pullClipboard(setters: NativeSetters): Promise<void> {
  const nextClipboard = await invokeCommand<ClipboardItem[]>("clipboard_items");
  if (nextClipboard) setters.setClipboard(nextClipboard);
}

async function pullAgents(setters: NativeSetters): Promise<void> {
  const nextSessions = await invokeCommand<AgentSession[]>("agent_sessions");
  if (nextSessions) setters.setSessions(nextSessions);
}
