import { useEffect } from "react";
import { NoticePillToast } from "../features/notices/components/NoticePillToast";
import { PillCompact } from "../features/pill/view/sections/PillCompact";
import { PillIdle } from "../features/pill/view/sections/PillIdle";
import { PillPeek } from "../features/pill/view/sections/PillPeek";
import { PillPanel } from "../features/pill/view/pages/PillPanel";
import { PlannerReminderBar } from "../features/planner/components/PlannerReminderBar";
import { QuickNoteForm } from "../features/quick-note/view/sections/QuickNoteForm";
import { runningSessions } from "../features/agent-activity/logic/agent-session-store";
import { anyServiceDown } from "../features/service-status/logic/service-status";
import { resetTimer, startTimer } from "../features/timer/logic/timer-engine";
import { invokeCommand } from "../shared/tauri/invoke-command";
import { PanelBody } from "./panel-body";
import type { PillShellProps } from "./pill-shell-types";

export function PillPhases(props: PillShellProps) {
  const phase = props.pill.snapshot.phase;
  if (phase === "idle") return <IdlePhase {...props} />;
  if (phase === "compact") return <CompactPhase {...props} />;
  if (phase === "peek") return <PeekPhase {...props} />;
  if (phase === "note") return <NotePhase {...props} />;
  if (phase === "panel") return <PanelPhase {...props} />;
  return null;
}

function IdlePhase({ model }: PillShellProps) {
  const clockLabel = new Date().toLocaleTimeString("id-ID", {
    hour: "2-digit",
    minute: "2-digit",
    hour12: false,
  });
  return <PillIdle alert={anyServiceDown(model.services)} clockLabel={clockLabel} />;
}

function CompactPhase({ model, pill, notices, planner, agentsAdmin }: PillShellProps) {
  const approvalSession = model.settings.modules.agents
    ? model.sessions.find((s) => s.pending?.kind === "approval")
    : undefined;
  const pendingApproval = approvalSession?.pending
    ? { agent: approvalSession.agent, request: approvalSession.pending }
    : null;
  return (
    <PillCompact
      activities={pill.activities}
      unreadNotices={notices.snapshot.items}
      showNoticeAppIcon={model.settings.notices.showAppIcon}
      activeToast={notices.toast}
      pendingApproval={pendingApproval}
      plannerReminder={planner.reminder}
      onDismissToast={notices.dismissToast}
      onToastHover={notices.setToastHovered}
      onCopyOtp={(id) => void notices.copyOtp(id)}
      onOpenNoticeApp={(appId) => void notices.openApp(appId)}
      onMarkNoticeRead={(id) => void notices.markRead([id])}
      onRemoveNotice={(id) => void notices.remove(id)}
      onReminderAction={(action) => {
        void planner.handleReminder(action);
        if (action === "view") pill.onSelectTab("planner");
      }}
      onOpenTab={pill.onSelectTab}
      onAgentAnswer={(id, key) => void agentsAdmin.answerRequest(id, key)}
      onAgentHandBack={(id) => void agentsAdmin.handBackRequest(id)}
      onTimerBreak={() =>
        model.setTimer((current) => startTimer(current, Date.now(), current.breakMs, "Istirahat"))
      }
      onTimerContinue={() =>
        model.setTimer((current) => startTimer(current, Date.now(), current.durationMs, current.label))
      }
      onTimerDismiss={() => model.setTimer(resetTimer)}
    />
  );
}

function PeekPhase({ model, pill }: PillShellProps) {
  const agentLabel = runningSessions(model.sessions)[0]?.agent ?? "";
  return (
    <PillPeek
      hasMedia={model.settings.modules.media && model.media.hasSession}
      playing={model.media.playing}
      agentLabel={model.settings.modules.agents ? agentLabel : ""}
      hasNotes={model.settings.modules.notes}
      onPrev={() => void invokeCommand("media_previous")}
      onToggle={() => void invokeCommand("media_toggle")}
      onNext={() => void invokeCommand("media_next")}
      onNote={pill.onOpenNote}
    />
  );
}

function NotePhase(props: PillShellProps) {
  const { model, pill, notes } = props;
  useEffect(() => {
    void model.refreshNative();
  }, [model.refreshNative]);
  return (
    <QuickNoteForm
      banks={model.banks}
      bankId={props.noteBank || model.settings.defaultBank}
      content={props.noteDraft}
      queueCount={model.queueCount}
      autoFocus
      compact
      sent={props.noteSent}
      onBank={props.onNoteBank}
      onContent={props.onNoteDraft}
      onSubmit={(bankId, content) => void notes.sendNote(bankId, content)}
      onCancel={() => {
        props.onNoteDraft("");
        pill.onClose();
        void invokeCommand("restore_focus");
      }}
    />
  );
}

function PanelPhase(props: PillShellProps) {
  return (
    <div onClick={(event) => event.stopPropagation()} style={{ height: "100%" }}>
      <PillPanel tab={props.pill.snapshot.tab} onSelectTab={props.pill.onSelectTab} enabled={panelTabs(props)}>
        {props.planner.reminder ? (
          <PlannerReminderBar
            reminder={props.planner.reminder}
            onAction={(action) => {
              void props.planner.handleReminder(action);
              if (action === "view") props.pill.onSelectTab("planner");
            }}
          />
        ) : null}
        {props.notices.toast ? (
          <NoticePillToast
            item={props.notices.toast}
            showAppIcon={props.model.settings.notices.showAppIcon}
            onClick={() => {
              props.notices.dismissToast();
              props.pill.onSelectTab("notices");
            }}
            onDismiss={props.notices.dismissToast}
          />
        ) : null}
        <PanelBody
          tab={props.pill.snapshot.tab}
          model={props.model}
          monitor={props.monitor}
          planner={props.planner}
          notices={props.notices}
          agentsAdmin={props.agentsAdmin}
          noteBank={props.noteBank}
          noteDraft={props.noteDraft}
          noteSent={props.noteSent}
          shelfDragging={props.shelfDragging}
          settingsSaved={props.settingsSaved}
          onNoteBank={props.onNoteBank}
          onNoteDraft={props.onNoteDraft}
          tokenDraft={props.tokenDraft}
          reminderTokenDraft={props.reminderTokenDraft}
          onTokenDraft={props.onTokenDraft}
          onReminderTokenDraft={props.onReminderTokenDraft}
          onSaveSettings={props.onSaveSettings}
          onNote={(bankId, content) => void props.notes.sendNote(bankId, content)}
          onClipboardSave={(item) => void props.notes.saveClip(item)}
          onSelectTab={props.pill.onSelectTab}
        />
      </PillPanel>
    </div>
  );
}

function panelTabs({ model }: PillShellProps) {
  return {
    home: true,
    settings: true,
    ai: model.settings.modules.agents,
    usage: model.settings.modules.aiUsage,
    music: model.settings.modules.media,
    notes: model.settings.modules.notes,
    clipboard: model.settings.modules.clipboard,
    timer: model.settings.modules.timer,
    shelf: model.settings.modules.shelf,
    notices: model.settings.modules.notices,
    planner: model.settings.modules.planner,
    monitor: model.settings.modules.monitor,
  };
}
