import { useCallback, useEffect, useMemo, useState } from "react";
import { pickCompactActivities } from "../logic/pill-priority";
import { sizeForPhase } from "../logic/pill-size";
import {
  applyEnvironment,
  clickPill,
  closeOverlay,
  createIdleSnapshot,
  openNote,
  restoreAfterShelfDrag,
  selectTab,
  syncActivityPhase,
  syncInteractivePhase,
} from "../logic/pill-state";
import type { CompactActivity, PanelTab, PillPhase, PillSnapshot, PillTrigger } from "../logic/pill-types";
import { useHoverBindings, useNativePointer } from "./use-pill-pointer";

interface PillViewModelInput {
  trigger: PillTrigger;
  fullscreen: boolean;
  doNotDisturb: boolean;
  activities: CompactActivity[];
  noticeToast?: boolean;
  incomingCall?: boolean;
  agentApproval?: boolean;
  plannerReminder?: boolean;
  noteDraft?: string;
  queueCount?: number;
  hasRoutines?: boolean;
}

export function usePillViewModel(input: PillViewModelInput) {
  const [snapshot, setSnapshot] = useState<PillSnapshot>(createIdleSnapshot);
  const activities = useMemo(() => pickCompactActivities(input.activities), [input.activities]);
  const hasActivity = activities.length > 0;
  const timerFinished = activities.some(
    (item) => item.kind === "timer" && item.status === "finished",
  );
  const hasInteractiveCompact = Boolean(
    input.noticeToast || input.incomingCall || input.agentApproval || input.plannerReminder || timerFinished,
  );
  useEffect(() => {
    setSnapshot((current) =>
      syncInteractivePhase(
        syncActivityPhase(applyEnvironment(current, input.fullscreen, input.doNotDisturb), hasActivity),
        hasInteractiveCompact,
      ),
    );
  }, [hasActivity, hasInteractiveCompact, input.doNotDisturb, input.fullscreen]);
  const pointer = useHoverBindings(setSnapshot, input.trigger, hasActivity, hasInteractiveCompact);
  const onPillClick = useCallback(() => {
    if (hasInteractiveCompact) return;
    setSnapshot((current) => clickPill(current, hasActivity));
  }, [hasActivity, hasInteractiveCompact]);
  useNativePointer(pointer.onPointerEnter, pointer.onPointerLeave, onPillClick);
  const size = sizeForPhase(snapshot.phase, {
    tab: snapshot.tab,
    activityCount: activities.length,
    primaryKind: activities[0]?.kind,
    timerFinished,
    noticeToast: input.noticeToast,
    incomingCall: input.incomingCall,
    agentApproval: input.agentApproval,
    plannerReminder: input.plannerReminder,
    noteDraft: input.noteDraft,
    queueCount: input.queueCount,
    hasRoutines: input.hasRoutines,
  });
  return {
    snapshot,
    activities,
    hasActivity,
    size,
    ...pointer,
    onPillClick,
    onOpenNote: () => setSnapshot((current) => openNote(current)),
    onClose: () => setSnapshot((current) => closeOverlay(current, hasActivity)),
    onSelectTab: (tab: PanelTab) => setSnapshot((current) => selectTab(current, tab)),
    onRestorePhase: (phase: PillPhase, tab: PanelTab) =>
      setSnapshot((current) => restoreAfterShelfDrag(current, phase, tab)),
  };
}
