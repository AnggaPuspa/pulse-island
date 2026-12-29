import { listen } from "@tauri-apps/api/event";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import { useEffect, useRef } from "react";
import { DRAG_LEAVE_DEBOUNCE_MS } from "../features/pill/logic/shelf-drag-state";
import { invokeCommand } from "../shared/tauri/invoke-command";
import { isTauriRuntime } from "../shared/tauri/is-tauri-runtime";

export interface OverlayListenerInput {
  notesEnabled: boolean;
  shelfEnabled: boolean;
  panelOpen: boolean;
  dragActive: boolean;
  onOpenNote: () => void;
  onTogglePanel: () => void;
  onClose: () => void;
  onFullscreen: (hidden: boolean) => void;
  onExternalDrag: (dragging: boolean) => void;
  onShelfDragEnter: () => void;
  onShelfDragLeave: () => void;
  onShelfDrop: () => void;
}

export function useOverlayListeners(input: OverlayListenerInput) {
  const latest = useRef(input);
  latest.current = input;
  useEffect(() => subscribeOverlay(latest), []);
}

function subscribeOverlay(latest: { current: OverlayListenerInput }): () => void {
  if (!isTauriRuntime()) return () => undefined;
  let leaveTimer: number | null = null;
  const clearLeave = () => {
    if (leaveTimer !== null) {
      window.clearTimeout(leaveTimer);
      leaveTimer = null;
    }
  };
  const scheduleLeave = () => {
    clearLeave();
    leaveTimer = window.setTimeout(() => {
      leaveTimer = null;
      latest.current.onShelfDragLeave();
    }, DRAG_LEAVE_DEBOUNCE_MS);
  };
  const unlisteners = bindOverlayEvents(latest, clearLeave, scheduleLeave);
  const onKey = (event: KeyboardEvent) => closeOnEscape(latest, event);
  window.addEventListener("keydown", onKey);
  return () => stopOverlay(unlisteners, onKey, clearLeave);
}

function bindOverlayEvents(
  latest: { current: OverlayListenerInput },
  clearLeave: () => void,
  scheduleLeave: () => void,
) {
  return {
    note: listen("open-note", () => openNoteIfEnabled(latest)),
    panel: listen("toggle-panel-keyboard", () => openPanelFromKeyboard(latest)),
    close: listen("close-overlay", () => closeIfIdle(latest)),
    full: listen<boolean>("fullscreen-changed", (event) => latest.current.onFullscreen(event.payload)),
    extDrag: listen<boolean>("external-drag-changed", (event) => latest.current.onExternalDrag(event.payload)),
    drop: getCurrentWebview().onDragDropEvent((event) =>
      handleShelfEvent(latest, event.payload, clearLeave, scheduleLeave),
    ),
    nativeDrop: listen<{ kind: string; paths?: string[] }>("native-shelf-drag", (event) =>
      handleShelfEvent(
        latest,
        { type: event.payload.kind, paths: event.payload.paths },
        clearLeave,
        scheduleLeave,
      ),
    ),
  };
}

function openNoteIfEnabled(latest: { current: OverlayListenerInput }): void {
  if (latest.current.notesEnabled) latest.current.onOpenNote();
}

function openPanelFromKeyboard(latest: { current: OverlayListenerInput }): void {
  const opening = !latest.current.panelOpen;
  latest.current.onTogglePanel();
  if (opening) void invokeCommand("allow_overlay_focus");
}

function closeIfIdle(latest: { current: OverlayListenerInput }): void {
  if (latest.current.dragActive) return;
  latest.current.onClose();
  void invokeCommand("restore_focus");
}

function closeOnEscape(latest: { current: OverlayListenerInput }, event: KeyboardEvent): void {
  if (event.key !== "Escape") return;
  if (latest.current.dragActive) {
    latest.current.onShelfDragLeave();
    return;
  }
  latest.current.onClose();
  void invokeCommand("restore_focus");
}

function handleShelfEvent(
  latest: { current: OverlayListenerInput },
  payload: { type: string; paths?: string[] },
  clearLeave: () => void,
  scheduleLeave: () => void,
): void {
  if (!latest.current.shelfEnabled) return;
  if (payload.type === "enter" || payload.type === "over") {
    clearLeave();
    latest.current.onShelfDragEnter();
    return;
  }
  if (payload.type === "leave") {
    scheduleLeave();
    return;
  }
  if (payload.type !== "drop" || !payload.paths) return;
  clearLeave();
  void invokeCommand("shelf_add", { paths: payload.paths }).then(() => latest.current.onShelfDrop());
}

function stopOverlay(
  unlisteners: ReturnType<typeof bindOverlayEvents>,
  onKey: (event: KeyboardEvent) => void,
  clearLeave: () => void,
): void {
  clearLeave();
  void unlisteners.note.then((fn) => fn());
  void unlisteners.panel.then((fn) => fn());
  void unlisteners.close.then((fn) => fn());
  void unlisteners.full.then((fn) => fn());
  void unlisteners.extDrag.then((fn) => fn());
  void unlisteners.drop.then((fn) => fn());
  void unlisteners.nativeDrop.then((fn) => fn());
  window.removeEventListener("keydown", onKey);
}
