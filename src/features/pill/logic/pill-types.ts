export type PillPhase =
  | "hidden"
  | "idle"
  | "compact"
  | "peek"
  | "panel"
  | "note";

export type PanelTab =
  | "home"
  | "ai"
  | "usage"
  | "music"
  | "notes"
  | "clipboard"
  | "timer"
  | "shelf"
  | "notices"
  | "monitor"
  | "planner"
  | "settings";

export type PillTrigger = "hover" | "click";

export type CompactActivityKind = "service" | "call" | "agent" | "timer" | "notice" | "media" | "planner" | "monitor";

export type CompactActivityStatus =
  | "running"
  | "done"
  | "error"
  | "warning"
  | "finished"
  | "playing"
  | "paused";

export interface CompactActivity {
  kind: CompactActivityKind;
  leftLabel: string;
  rightLabel: string;
  status?: CompactActivityStatus;
  artistLabel?: string;
  coverDataUrl?: string | null;
}

export interface PillSnapshot {
  phase: PillPhase;
  tab: PanelTab;
  doNotDisturb: boolean;
  fullscreen: boolean;
  hoverArmed: boolean;
  resumePhase: PillPhase | null;
}
