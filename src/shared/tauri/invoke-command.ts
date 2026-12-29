import { invoke } from "@tauri-apps/api/core";
import { logAppEvent } from "../logging/app-logger";
import { isTauriRuntime } from "./is-tauri-runtime";

export async function invokeCommand<T>(
  command: string,
  args?: Record<string, unknown>,
): Promise<T | null> {
  if (!isTauriRuntime()) {
    return null;
  }
  try {
    return await invoke<T>(command, args);
  } catch (error) {
    const message = error instanceof Error ? error.message : String(error);
    logAppEvent("error", command, message);
    return null;
  }
}
