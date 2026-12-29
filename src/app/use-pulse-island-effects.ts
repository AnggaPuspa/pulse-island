import { useEffect, useRef, type MutableRefObject } from "react";
import {
  beginShelfDrag,
  cancelShelfDrag,
  completeShelfDrop,
  createIdleShelfDrag,
  type ShelfDragSession,
} from "../features/pill/logic/shelf-drag-state";
import type { usePillViewModel } from "../features/pill/view_model/use-pill-view-model";
import { invokeCommand } from "../shared/tauri/invoke-command";
import { playTimerSound } from "./play-timer-sound";
import { useOverlayListeners } from "./use-overlay-listeners";
import type { usePulseIslandModel } from "./use-pulse-island-model";

export function usePillEffects(
  model: ReturnType<typeof usePulseIslandModel>,
  pill: ReturnType<typeof usePillViewModel>,
  dragSession: MutableRefObject<ShelfDragSession>,
  externalDrag: boolean,
  shelfDragging: boolean,
  setShelfDragging: (dragging: boolean) => void,
  setExternalDrag: (dragging: boolean) => void,
  setAnnouncement: (message: string) => void,
): void {
  const previousTimerPhase = useRef(model.timer.phase);
  const previousAgentKey = useRef("");
  useEffect(() => {
    void invokeCommand("resize_pill", {
      width: pill.size.width,
      height: pill.size.height,
      phase: pill.snapshot.phase,
      tab: pill.snapshot.tab,
    });
  }, [pill.size.height, pill.size.width, pill.snapshot.phase, pill.snapshot.tab]);
  useEffect(() => {
    playFinishedCue(
      previousTimerPhase,
      model.timer.phase,
      model.timer.label,
      model.settings.timerSound,
      setAnnouncement,
    );
  }, [model.settings.timerSound, model.timer.label, model.timer.phase, setAnnouncement]);
  useEffect(() => {
    const notice = model.activities.find(
      (item) => item.kind === "agent" && (item.status === "done" || item.status === "error"),
    );
    const key = notice ? `${notice.status}:${notice.rightLabel}` : "";
    if (key && key !== previousAgentKey.current) {
      setAnnouncement(`AI agent ${notice?.rightLabel.toLowerCase()}`);
    }
    previousAgentKey.current = key;
  }, [model.activities, setAnnouncement]);
  useOverlayListeners({
    notesEnabled: model.settings.modules.notes,
    shelfEnabled: model.settings.modules.shelf,
    panelOpen: pill.snapshot.phase === "panel",
    dragActive: externalDrag || shelfDragging,
    onOpenNote: pill.onOpenNote,
    onTogglePanel: pill.onPillClick,
    onClose: pill.onClose,
    onFullscreen: model.setFullscreen,
    onExternalDrag: setExternalDrag,
    onShelfDragEnter: () => {
      dragSession.current = beginShelfDrag(dragSession.current, pill.snapshot.phase, pill.snapshot.tab);
      setShelfDragging(true);
      pill.onSelectTab("shelf");
    },
    onShelfDragLeave: () => {
      const target = cancelShelfDrag(dragSession.current, pill.hasActivity);
      dragSession.current = createIdleShelfDrag();
      setShelfDragging(false);
      pill.onRestorePhase(target.phase, target.tab);
    },
    onShelfDrop: () => {
      const target = completeShelfDrop(dragSession.current, pill.hasActivity);
      dragSession.current = createIdleShelfDrag();
      setShelfDragging(false);
      setAnnouncement("File ditambahkan ke Shelf");
      pill.onRestorePhase(target.phase, target.tab);
      void model.refreshNative();
    },
  });
}

function playFinishedCue(
  previous: MutableRefObject<string>,
  phase: string,
  label: string,
  timerSound: boolean,
  setAnnouncement: (message: string) => void,
): void {
  if (previous.current !== "finished" && phase === "finished") {
    const title = "Timer selesai";
    const body = `${label || "Fokus"} telah selesai.`;
    setAnnouncement(title);
    if (timerSound) playTimerSound();
    void invokeCommand("notices_push_internal", {
      title,
      body,
      source: "timer",
      playSound: timerSound,
    });
  }
  previous.current = phase;
}
