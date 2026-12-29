import {
  CAPSULE_GAP_PX,
  COMPACT_APPROVAL_HEIGHT_PX,
  COMPACT_APPROVAL_WIDTH_PX,
  COMPACT_CALL_HEIGHT_PX,
  COMPACT_CALL_WIDTH_PX,
  COMPACT_FINISHED_HEIGHT_PX,
  COMPACT_FINISHED_WIDTH_PX,
  COMPACT_HEIGHT_PX,
  COMPACT_TOAST_HEIGHT_PX,
  COMPACT_TOAST_WIDTH_PX,
  COMPACT_WIDE_WIDTH_PX,
  COMPACT_WIDTH_PX,
  IDLE_HEIGHT_PX,
  IDLE_WIDTH_PX,
  NOTE_COMPACT_HEIGHT_PX,
  NOTE_FOOTER_HEIGHT_PX,
  NOTE_LINE_HEIGHT_PX,
  NOTE_MAX_LINES,
  NOTE_WIDTH_PX,
  PANEL_AI_HEIGHT_PX,
  PANEL_CLIPBOARD_HEIGHT_PX,
  PANEL_HOME_HEIGHT_PX,
  PANEL_HOME_ROUTINES_HEIGHT_PX,
  PANEL_MONITOR_HEIGHT_PX,
  PANEL_MUSIC_HEIGHT_PX,
  PANEL_NOTES_HEIGHT_PX,
  PANEL_NOTICES_HEIGHT_PX,
  PANEL_PLANNER_HEIGHT_PX,
  PANEL_SETTINGS_HEIGHT_PX,
  PANEL_SHELF_HEIGHT_PX,
  PANEL_TIMER_HEIGHT_PX,
  PANEL_USAGE_HEIGHT_PX,
  PANEL_WIDTH_PX,
  PEEK_HEIGHT_PX,
  PEEK_WIDTH_PX,
  SECONDARY_CAPSULE_PX,
} from "./pill-constants";
import type { CompactActivityKind, PanelTab, PillPhase } from "./pill-types";

export interface PillSize {
  width: number;
  height: number;
}

export interface PillSizeContext {
  tab?: PanelTab;
  activityCount?: number;
  primaryKind?: CompactActivityKind;
  timerFinished?: boolean;
  noticeToast?: boolean;
  incomingCall?: boolean;
  agentApproval?: boolean;
  plannerReminder?: boolean;
  noteDraft?: string;
  queueCount?: number;
  hasRoutines?: boolean;
}

export function sizeForPhase(phase: PillPhase, context: PillSizeContext = {}): PillSize {
  if (phase === "hidden" || phase === "idle") {
    return { width: IDLE_WIDTH_PX, height: IDLE_HEIGHT_PX };
  }
  if (phase === "compact") {
    return compactSize(context);
  }
  if (phase === "peek") {
    return { width: PEEK_WIDTH_PX, height: PEEK_HEIGHT_PX };
  }
  if (phase === "note") {
    return noteSize(context);
  }
  return {
    width: PANEL_WIDTH_PX,
    height: panelHeightForTab(context.tab ?? "home", Boolean(context.hasRoutines)),
  };
}

function compactSize(context: PillSizeContext): PillSize {
  if (context.agentApproval || context.plannerReminder) {
    return { width: COMPACT_APPROVAL_WIDTH_PX, height: COMPACT_APPROVAL_HEIGHT_PX };
  }
  if (context.incomingCall) {
    return { width: COMPACT_CALL_WIDTH_PX, height: COMPACT_CALL_HEIGHT_PX };
  }
  if (context.noticeToast) {
    return { width: COMPACT_TOAST_WIDTH_PX, height: COMPACT_TOAST_HEIGHT_PX };
  }
  const dual = (context.activityCount ?? 1) >= 2;
  const extra = dual ? SECONDARY_CAPSULE_PX + CAPSULE_GAP_PX : 0;
  if (context.timerFinished) {
    return { width: COMPACT_FINISHED_WIDTH_PX + extra, height: COMPACT_FINISHED_HEIGHT_PX };
  }
  const wide =
    context.primaryKind === "media"
    || context.primaryKind === "agent"
    || context.primaryKind === "call"
    || context.primaryKind === "planner"
    || context.primaryKind === "service";
  const baseWidth = wide ? COMPACT_WIDE_WIDTH_PX : COMPACT_WIDTH_PX;
  return { width: baseWidth + extra, height: COMPACT_HEIGHT_PX };
}

function noteSize(context: PillSizeContext): PillSize {
  const draft = context.noteDraft ?? "";
  const lines = Math.min(NOTE_MAX_LINES, Math.max(1, draft.split("\n").length));
  const needsFooter = lines > 1 || (context.queueCount ?? 0) > 0;
  if (!needsFooter) {
    return { width: NOTE_WIDTH_PX, height: NOTE_COMPACT_HEIGHT_PX };
  }
  const extraLines = (lines - 1) * NOTE_LINE_HEIGHT_PX;
  return {
    width: NOTE_WIDTH_PX,
    height: NOTE_COMPACT_HEIGHT_PX + extraLines + NOTE_FOOTER_HEIGHT_PX,
  };
}

export function panelHeightForTab(tab: PanelTab, hasRoutines = false): number {
  if (tab === "home") {
    return hasRoutines ? PANEL_HOME_ROUTINES_HEIGHT_PX : PANEL_HOME_HEIGHT_PX;
  }
  if (tab === "music") return PANEL_MUSIC_HEIGHT_PX;
  if (tab === "ai") return PANEL_AI_HEIGHT_PX;
  if (tab === "notes") return PANEL_NOTES_HEIGHT_PX;
  if (tab === "timer") return PANEL_TIMER_HEIGHT_PX;
  if (tab === "clipboard") return PANEL_CLIPBOARD_HEIGHT_PX;
  if (tab === "shelf") return PANEL_SHELF_HEIGHT_PX;
  if (tab === "notices") return PANEL_NOTICES_HEIGHT_PX;
  if (tab === "monitor") return PANEL_MONITOR_HEIGHT_PX;
  if (tab === "planner") return PANEL_PLANNER_HEIGHT_PX;
  if (tab === "usage") return PANEL_USAGE_HEIGHT_PX;
  return PANEL_SETTINGS_HEIGHT_PX;
}
