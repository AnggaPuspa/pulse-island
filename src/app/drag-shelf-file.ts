import { startDrag } from "@crabnebula/tauri-plugin-drag";
import { logAppEvent } from "../shared/logging/app-logger";
import { isTauriRuntime } from "../shared/tauri/is-tauri-runtime";

const DRAG_PREVIEW_PNG =
  "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNkYPhfDwAChwGA60e6kgAAAABJRU5ErkJggg==";

export async function dragShelfFile(path: string): Promise<boolean> {
  if (!isTauriRuntime()) return false;
  let dropped = false;
  try {
    await startDrag(
      { item: [path], icon: DRAG_PREVIEW_PNG, mode: "copy" },
      (payload) => {
        if (payload.result === "Dropped") dropped = true;
      },
    );
    return dropped;
  } catch (error) {
    const message = error instanceof Error ? error.message : String(error);
    logAppEvent("error", "shelf-drag", `gagal menyeret ${path}: ${message}`);
    return false;
  }
}
