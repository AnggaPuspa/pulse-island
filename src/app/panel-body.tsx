import { useState, useEffect } from "react";
import { invokeCommand } from "../shared/tauri/invoke-command";
import { dragShelfFile } from "./drag-shelf-file";
import type { useAgentsAdmin } from "../features/agent-activity/hooks/use-agents";
import { summarizeHomeAgents } from "../features/agent-activity/logic/agent-session-store";
import { AgentTab } from "../features/agent-activity/view/pages/AgentTab";
import { AiUsageTab } from "../features/ai-usage/components/AiUsageTab";
import { ClipboardTab } from "../features/clipboard/view/pages/ClipboardTab";
import type { ClipboardItem } from "../features/clipboard/logic/clipboard-types";
import { MusicTab } from "../features/media/view/pages/MusicTab";
import type { useNotices } from "../features/notices/hooks/use-notices";
import type { usePlanner } from "../features/planner/hooks/use-planner";
import { QuickNoteForm } from "../features/quick-note/view/sections/QuickNoteForm";
import { HomeTab } from "../features/service-status/view/pages/HomeTab";
import { SettingsTab, type SettingsSection } from "../features/settings/view/pages/SettingsTab";
import { ShelfTab } from "../features/shelf/view/pages/ShelfTab";
import { TimerTab } from "../features/timer/view/pages/TimerTab";
import type { PanelTab } from "../features/pill/logic/pill-types";
import { MonitorPanel, NoticesPanel, PlannerPanel } from "./panel-feature-views";
import type { MonitorControl } from "./pill-shell-types";
import type { usePulseIslandModel } from "./use-pulse-island-model";

type Model = ReturnType<typeof usePulseIslandModel>;

interface PanelBodyProps {
  tab: PanelTab;
  model: Model;
  monitor: MonitorControl;
  planner: ReturnType<typeof usePlanner>;
  notices: ReturnType<typeof useNotices>;
  agentsAdmin: ReturnType<typeof useAgentsAdmin>;
  noteBank: string;
  noteDraft: string;
  noteSent: boolean;
  shelfDragging: boolean;
  settingsSaved: boolean;
  onNoteBank: (bankId: string) => void;
  onNoteDraft: (content: string) => void;
  tokenDraft: string;
  reminderTokenDraft: string;
  onTokenDraft: (value: string) => void;
  onReminderTokenDraft: (value: string) => void;
  onSaveSettings: () => void;
  onNote: (bankId: string, content: string) => void;
  onClipboardSave: (item: ClipboardItem) => void;
  onSelectTab?: (tab: PanelTab) => void;
}

export function PanelBody(props: PanelBodyProps) {
  const [settingsSection, setSettingsSection] = useState<SettingsSection>("general");
  if (props.tab === "home") {
    return <HomePanel model={props.model} planner={props.planner} notices={props.notices} onSelectTab={props.onSelectTab} />;
  }
  if (props.tab === "ai") {
    return (
      <AgentTab
        sessions={props.model.sessions}
        tools={props.agentsAdmin.tools}
        nowMs={Date.now()}
        onAnswer={(id, key, answers) => void props.agentsAdmin.answerRequest(id, key, answers)}
        onHandBack={(id) => void props.agentsAdmin.handBackRequest(id)}
        onManageHooks={() => { setSettingsSection("agents"); props.onSelectTab?.("settings"); }}
      />
    );
  }
  if (props.tab === "music") return <MusicPanel model={props.model} />;
  if (props.tab === "usage") return <AiUsageTab />;
  if (props.tab === "notes") return <NotesPanel {...props} />;
  if (props.tab === "clipboard") return <ClipboardPanel {...props} />;
  if (props.tab === "timer") return <TimerTab timer={props.model.timer} onChange={props.model.setTimer} />;
  if (props.tab === "shelf") return <ShelfPanel model={props.model} dragging={props.shelfDragging} />;
  if (props.tab === "notices") return <NoticesPanel model={props.model} notices={props.notices} />;
  if (props.tab === "planner") return <PlannerPanel model={props.model} planner={props.planner} />;
  if (props.tab === "monitor") return <MonitorPanel model={props.model} monitor={props.monitor} />;
  return <SettingsPanel {...props} section={settingsSection} onSectionChange={setSettingsSection} />;
}

function HomePanel({ model, planner, notices, onSelectTab }: {
  model: Model; planner: ReturnType<typeof usePlanner>; notices: ReturnType<typeof useNotices>; onSelectTab?: (tab: PanelTab) => void;
}) {
  const agentSummary = summarizeHomeAgents(model.sessions);
  const unread = notices.snapshot.items.filter((item) => !item.read);
  const noticeLabel = unread.length === 0
    ? "Semua terbaca"
    : unread.length === 1
      ? [unread[0].appName, unread[0].title].filter(Boolean).join(" · ")
      : `${unread.length} belum dibaca`;
  const musicLabel = model.media.hasSession
    ? [model.media.title, model.media.artist, model.media.sourceApp].filter(Boolean).join(" · ")
    : "Tidak ada pemutar";
  return (
    <HomeTab
      agentSummary={agentSummary}
      noticeLabel={noticeLabel}
      unreadNoticeCount={unread.length}
      musicLabel={musicLabel}
      queueCount={model.queueCount}
      showAgenda={model.settings.modules.planner || model.settings.modules.routines}
      todayEvents={planner.dayData.events}
      todayTodos={planner.dayData.todos.filter((t) => !t.done)}
      routines={model.routines}
      onToggleTodo={(id) => void planner.toggleTodo(id)}
      onCompleteRoutine={(item) => void refreshAfter(model, invokeCommand("routine_complete", { item }))}
      onSnoozeRoutine={(item) => void refreshAfter(model, invokeCommand("routine_snooze", { item }))}
      onSelectTab={onSelectTab}
      onOpenDashboard={() => void invokeCommand("open_dashboard")}
    />
  );
}

function MusicPanel({ model }: { model: Model }) {
  return <MusicTab media={model.media} onPrev={() => void refreshAfter(model, invokeCommand("media_previous"))} onToggle={() => void refreshAfter(model, invokeCommand("media_toggle"))} onNext={() => void refreshAfter(model, invokeCommand("media_next"))} />;
}

function NotesPanel(props: PanelBodyProps) {
  useEffect(() => { void props.model.refreshNative(); }, [props.model.refreshNative]);
  return (
    <QuickNoteForm
      banks={props.model.banks}
      bankId={props.noteBank || props.model.settings.defaultBank}
      content={props.noteDraft}
      queueCount={props.model.queueCount}
      sent={props.noteSent}
      onBank={props.onNoteBank}
      onContent={props.onNoteDraft}
      onSubmit={props.onNote}
      onCancel={() => props.onNoteDraft("")}
    />
  );
}

function ClipboardPanel({ model, onClipboardSave }: PanelBodyProps) {
  return (
    <ClipboardTab
      items={model.clipboard}
      paused={model.clipboardPaused}
      onPause={(paused) => pauseClipboard(model, paused)}
      onCopy={(item) => void invokeCommand("clipboard_copy", { item })}
      onSave={onClipboardSave}
      onDelete={(id) => void refreshAfter(model, invokeCommand("clipboard_delete", { id }))}
      onClear={() => void refreshAfter(model, invokeCommand("clipboard_clear"))}
    />
  );
}

function pauseClipboard(model: Model, paused: boolean): void {
  model.setClipboardPaused(paused);
  void invokeCommand("clipboard_pause", { paused });
}

function ShelfPanel({ model, dragging }: { model: Model; dragging: boolean }) {
  return (
    <ShelfTab
      items={model.shelf}
      dragging={dragging}
      onDragOut={(item) => {
        void dragShelfFile(item.storedPath).then((dropped) => {
          if (dropped) window.setTimeout(() => refreshAfter(model, invokeCommand("shelf_remove", { id: item.id })), 350);
        });
      }}
      onRemove={(id) => void refreshAfter(model, invokeCommand("shelf_remove", { id }))}
      onClear={() => void refreshAfter(model, invokeCommand("shelf_clear"))}
    />
  );
}

function SettingsPanel(props: PanelBodyProps & { section: SettingsSection; onSectionChange: (s: SettingsSection) => void }) {
  const gpuAdapters = props.monitor.snapshot.gpu.state === "ok" ? props.monitor.snapshot.gpu.value.adapters : [];
  return (
    <SettingsTab
      settings={props.model.settings}
      gpuAdapters={gpuAdapters}
      notices={props.notices}
      agentsAdmin={props.agentsAdmin}
      section={props.section}
      onSectionChange={props.onSectionChange}
      onInstantSave={(next) => {
        props.model.setSettings(next);
        void invokeCommand("save_settings", { settings: next, token: null, reminderToken: null });
      }}
      tokenDraft={props.tokenDraft}
      reminderTokenDraft={props.reminderTokenDraft}
      saved={props.settingsSaved}
      onTokenDraft={props.onTokenDraft}
      onReminderTokenDraft={props.onReminderTokenDraft}
      onChange={props.model.setSettings}
      onSave={props.onSaveSettings}
    />
  );
}

function refreshAfter(model: Model, pending: Promise<unknown>): void {
  void pending.then(() => model.refreshNative());
}
