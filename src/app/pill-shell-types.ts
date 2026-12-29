import type { useAgentsAdmin } from "../features/agent-activity/hooks/use-agents";
import type { ClipboardItem } from "../features/clipboard/logic/clipboard-types";
import type { useNotices } from "../features/notices/hooks/use-notices";
import type { usePillViewModel } from "../features/pill/view_model/use-pill-view-model";
import type { usePlanner } from "../features/planner/hooks/use-planner";
import type { MonitorSnapshot, ProcessSort } from "../features/system-monitor/types";
import type { usePulseIslandModel } from "./use-pulse-island-model";

export interface MonitorControl {
  snapshot: MonitorSnapshot;
  processSort: ProcessSort;
  processesOpen: boolean;
  onToggleProcesses: () => void;
  onChangeSort: (sort: ProcessSort) => void;
  onSelectGpu: (luid: string) => void;
}

export interface NoteActions {
  sendNote: (bankId: string, content: string) => Promise<void>;
  saveClip: (item: ClipboardItem) => Promise<void>;
}

export interface PillShellProps {
  model: ReturnType<typeof usePulseIslandModel>;
  pill: ReturnType<typeof usePillViewModel>;
  notes: NoteActions;
  monitor: MonitorControl;
  planner: ReturnType<typeof usePlanner>;
  notices: ReturnType<typeof useNotices>;
  agentsAdmin: ReturnType<typeof useAgentsAdmin>;
  noteBank: string;
  noteDraft: string;
  noteSent: boolean;
  shelfDragging: boolean;
  settingsSaved: boolean;
  onSaveSettings: () => void;
  onNoteBank: (bankId: string) => void;
  onNoteDraft: (content: string) => void;
  tokenDraft: string;
  reminderTokenDraft: string;
  onTokenDraft: (value: string) => void;
  onReminderTokenDraft: (value: string) => void;
}
