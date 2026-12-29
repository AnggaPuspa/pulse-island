import { useEffect, useMemo, useRef, useState } from "react";
import { useAgentsAdmin } from "../features/agent-activity/hooks/use-agents";
import type { ClipboardItem } from "../features/clipboard/logic/clipboard-types";
import { useNotices } from "../features/notices/hooks/use-notices";
import { createIdleShelfDrag, type ShelfDragSession } from "../features/pill/logic/shelf-drag-state";
import { usePillViewModel } from "../features/pill/view_model/use-pill-view-model";
import { usePlanner } from "../features/planner/hooks/use-planner";
import { useSystemMonitor } from "../features/system-monitor/hooks/use-system-monitor";
import type { MonitorView } from "../features/system-monitor/types";
import { formatCompactMonitor } from "../features/system-monitor/viewModel";
import { invokeCommand } from "../shared/tauri/invoke-command";
import { buildExtraActivities } from "./extra-activities";
import { PillShell } from "./pill-shell";
import type { NoteActions } from "./pill-shell-types";
import { usePillEffects } from "./use-pulse-island-effects";
import { usePulseIslandModel } from "./use-pulse-island-model";

const NOTE_SENT_MS = 1000;
const SETTINGS_SAVED_MS = 1500;

export function PulseIslandApp() {
  const model = usePulseIslandModel();
  const [tokenDraft, setTokenDraft] = useState("");
  const [reminderTokenDraft, setReminderTokenDraft] = useState("");
  const [noteDraft, setNoteDraft] = useState("");
  const [noteBank, setNoteBank] = useState("");
  const [noteSent, setNoteSent] = useState(false);
  const [shelfDragging, setShelfDragging] = useState(false);
  const [externalDrag, setExternalDrag] = useState(false);
  const [settingsSaved, setSettingsSaved] = useState(false);
  const [announcement, setAnnouncement] = useState("");
  const [processesOpen, setProcessesOpen] = useState(false);
  const [monitorView, setMonitorView] = useState<MonitorView>("none");
  const dragSession = useRef<ShelfDragSession>(createIdleShelfDrag());

  const sysMonitor = useSystemMonitor(model.settings, monitorView, processesOpen);
  const planner = usePlanner(model.settings.modules.planner);
  const notices = useNotices(model.settings.modules.notices, model.settings.notices.toastDurationSec);
  const agentsAdmin = useAgentsAdmin(model.settings.modules.agents);
  const pendingApproval = model.settings.modules.agents
    ? model.sessions.find((s) => s.pending?.kind === "approval") ?? null
    : null;
  const compactMonitor = formatCompactMonitor(sysMonitor.snapshot, model.settings);
  const mergedActivities = useMemo(
    () => [
      ...model.activities,
      ...buildExtraActivities({
        settings: model.settings,
        noticesSnapshot: notices.snapshot,
        liveCall: notices.liveCall,
        callElapsedSec: notices.callElapsedSec,
        hasActiveToast: Boolean(notices.toast),
        hasPlannerReminder: Boolean(planner.reminder),
        plannerCollapsed: planner.collapsed,
        compactMonitor,
      }),
    ],
    [
      model.activities,
      model.settings,
      notices.snapshot,
      notices.liveCall,
      notices.callElapsedSec,
      notices.toast,
      planner.reminder,
      planner.collapsed,
      compactMonitor,
    ],
  );
  const pill = usePillViewModel({
    trigger: model.settings.panelTrigger,
    fullscreen: model.fullscreen,
    doNotDisturb: model.settings.doNotDisturb,
    activities: mergedActivities,
    noticeToast: Boolean(notices.toast),
    incomingCall: notices.toast?.kind === "call",
    agentApproval: Boolean(pendingApproval),
    plannerReminder: Boolean(planner.reminder),
    noteDraft,
    queueCount: model.queueCount,
    hasRoutines: model.settings.modules.planner || model.settings.modules.routines,
  });

  useEffect(() => {
    const next: MonitorView = !model.settings.modules.monitor
      ? "none"
      : pill.snapshot.phase === "panel" && pill.snapshot.tab === "monitor"
        ? "panel"
        : pill.snapshot.phase === "compact" && hasCollapsedMonitor(model.settings)
          ? "collapsed"
          : "none";
    setMonitorView((prev) => (prev === next ? prev : next));
  }, [model.settings, pill.snapshot.phase, pill.snapshot.tab]);

  usePillEffects(
    model, pill, dragSession, externalDrag, shelfDragging,
    setShelfDragging, setExternalDrag, setAnnouncement,
  );
  const notes = useNoteActions(model, pill, () => setNoteDraft(""), setNoteSent, setAnnouncement);
  const onSaveSettings = () => {
    void invokeCommand("save_settings", {
      settings: model.settings,
      token: tokenDraft || null,
      reminderToken: reminderTokenDraft || null,
    }).then(() => {
      setSettingsSaved(true);
      setAnnouncement("Pengaturan tersimpan");
      void model.refreshNative();
      window.setTimeout(() => setSettingsSaved(false), SETTINGS_SAVED_MS);
    });
  };
  if (pill.snapshot.phase === "hidden") return <div className="pi-hidden" />;
  return (
    <>
      <span className="pi-sr-only" aria-live="polite">{announcement}</span>
      <PillShell
        model={model}
        pill={pill}
        notes={notes}
        monitor={{
          snapshot: sysMonitor.snapshot,
          processSort: sysMonitor.processSort,
          processesOpen,
          onToggleProcesses: () => setProcessesOpen((v) => !v),
          onChangeSort: sysMonitor.changeProcessSort,
          onSelectGpu: sysMonitor.selectGpu,
        }}
        planner={planner}
        notices={notices}
        agentsAdmin={agentsAdmin}
        noteBank={noteBank}
        noteDraft={noteDraft}
        noteSent={noteSent}
        shelfDragging={shelfDragging}
        settingsSaved={settingsSaved}
        onSaveSettings={onSaveSettings}
        onNoteBank={setNoteBank}
        onNoteDraft={setNoteDraft}
        tokenDraft={tokenDraft}
        reminderTokenDraft={reminderTokenDraft}
        onTokenDraft={setTokenDraft}
        onReminderTokenDraft={setReminderTokenDraft}
      />
    </>
  );
}

function hasCollapsedMonitor(settings: ReturnType<typeof usePulseIslandModel>["settings"]): boolean {
  const c = settings.monitor.collapsed;
  return c.cpu || c.memory || c.gpu || c.down || c.up || c.battery;
}

function useNoteActions(
  model: ReturnType<typeof usePulseIslandModel>,
  pill: ReturnType<typeof usePillViewModel>,
  clearDraft: () => void,
  setNoteSent: (sent: boolean) => void,
  setAnnouncement: (message: string) => void,
): NoteActions {
  const sendNote = async (bankId: string, content: string) => {
    const pending = await invokeCommand<number>("submit_note", { bankId, content });
    if (pending === null) return;
    clearDraft();
    setNoteSent(true);
    setAnnouncement(pending > 0 ? `Catatan diantrekan, ${pending} menunggu` : "Catatan terkirim");
    await model.refreshNative();
    window.setTimeout(() => {
      setNoteSent(false);
      pill.onClose();
      void invokeCommand("restore_focus");
    }, NOTE_SENT_MS);
  };
  const saveClip = async (item: ClipboardItem) => {
    await invokeCommand("submit_note", { bankId: model.settings.defaultBank, content: item.payload });
    setAnnouncement("Clipboard disimpan ke Second Brain");
    await model.refreshNative();
  };
  return { sendNote, saveClip };
}
