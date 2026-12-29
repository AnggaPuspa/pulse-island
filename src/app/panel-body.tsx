import { useEffect } from "react";
import { invokeCommand } from "../shared/tauri/invoke-command";
import { dragShelfFile } from "./drag-shelf-file";
import { AgentTab } from "../features/agent-activity/view/pages/AgentTab";
import { ClipboardTab } from "../features/clipboard/view/pages/ClipboardTab";
import type { ClipboardItem } from "../features/clipboard/logic/clipboard-types";
import { MusicTab } from "../features/media/view/pages/MusicTab";
import { QuickNoteForm } from "../features/quick-note/view/sections/QuickNoteForm";
import { RoutinesTab } from "../features/routines/view/pages/RoutinesTab";
import { HomeTab } from "../features/service-status/view/pages/HomeTab";
import { SettingsTab } from "../features/settings/view/pages/SettingsTab";
import { ShelfTab } from "../features/shelf/view/pages/ShelfTab";
import { MonitorTab } from "../features/system-monitor/components/MonitorTab";
import { TimerTab } from "../features/timer/view/pages/TimerTab";
import type { PanelTab } from "../features/pill/logic/pill-types";
import type { MonitorControl } from "./pill-shell-types";
import type { usePulseIslandModel } from "./use-pulse-island-model";

type Model = ReturnType<typeof usePulseIslandModel>;

interface PanelBodyProps {
  tab: PanelTab;
  model: Model;
  monitor: MonitorControl;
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
}

export function PanelBody(props: PanelBodyProps) {
  if (props.tab === "home") return <HomePanel model={props.model} />;
  if (props.tab === "ai") return <AgentTab sessions={props.model.sessions} nowMs={Date.now()} />;
  if (props.tab === "music") return <MusicPanel model={props.model} />;
  if (props.tab === "notes") return <NotesPanel {...props} />;
  if (props.tab === "clipboard") return <ClipboardPanel {...props} />;
  if (props.tab === "timer") return <TimerTab timer={props.model.timer} onChange={props.model.setTimer} />;
  if (props.tab === "shelf") return <ShelfPanel model={props.model} dragging={props.shelfDragging} />;
  if (props.tab === "monitor") return <MonitorPanel model={props.model} monitor={props.monitor} />;
  if (props.tab === "routines") return <RoutinesPanel model={props.model} />;
  return <SettingsPanel {...props} />;
}

function HomePanel({ model }: { model: Model }) {
  const running = model.sessions.filter((session) => session.status === "running");
  return (
    <HomeTab
      services={model.services}
      runningAgents={running.length ? running.map((item) => item.agent).join(", ") : "Tidak ada"}
      musicLabel={model.media.hasSession ? `${model.media.title} — ${model.media.artist}` : "Tidak ada pemutar"}
      queueCount={model.queueCount}
      showRoutines={model.settings.modules.routines}
      routines={model.routines}
      routinesOffline={model.routinesOffline}
      onCompleteRoutine={(item) => void refreshAfter(model, invokeCommand("routine_complete", { item }))}
      onSnoozeRoutine={(item) => void refreshAfter(model, invokeCommand("routine_snooze", { item }))}
      onOpenDashboard={() => void invokeCommand("open_dashboard")}
    />
  );
}

function MusicPanel({ model }: { model: Model }) {
  return (
    <MusicTab
      media={model.media}
      onPrev={() => void invokeCommand("media_previous")}
      onToggle={() => void invokeCommand("media_toggle")}
      onNext={() => void invokeCommand("media_next")}
    />
  );
}

function NotesPanel(props: PanelBodyProps) {
  useEffect(() => {
    void props.model.refreshNative();
  }, [props.model.refreshNative]);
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
      onDragOut={(item) => void dragShelfFile(item.storedPath)}
      onRemove={(id) => void refreshAfter(model, invokeCommand("shelf_remove", { id }))}
      onClear={() => void refreshAfter(model, invokeCommand("shelf_clear"))}
    />
  );
}

function RoutinesPanel({ model }: { model: Model }) {
  useEffect(() => {
    void model.refreshNative();
  }, [model.refreshNative]);
  return (
    <RoutinesTab
      items={model.routines}
      offline={model.routinesOffline}
      onComplete={(item) => void refreshAfter(model, invokeCommand("routine_complete", { item }))}
      onSnooze={(item) => void refreshAfter(model, invokeCommand("routine_snooze", { item }))}
    />
  );
}

function MonitorPanel({ model, monitor }: { model: Model; monitor: MonitorControl }) {
  return (
    <MonitorTab
      snapshot={monitor.snapshot}
      panelMetrics={model.settings.monitor.panel}
      processSort={monitor.processSort}
      processesOpen={monitor.processesOpen}
      onToggleProcesses={monitor.onToggleProcesses}
      onChangeSort={monitor.onChangeSort}
      onSelectGpu={(luid) => {
        model.setSettings({
          ...model.settings,
          monitor: { ...model.settings.monitor, selectedGpuLuid: luid },
        });
        monitor.onSelectGpu(luid);
      }}
    />
  );
}

function SettingsPanel(props: PanelBodyProps) {
  const gpuAdapters = props.monitor.snapshot.gpu.state === "ok"
    ? props.monitor.snapshot.gpu.value.adapters
    : [];
  return (
    <SettingsTab
      settings={props.model.settings}
      gpuAdapters={gpuAdapters}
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
