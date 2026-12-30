import { NoticesTab } from "../features/notices/components/NoticesTab";
import type { useNotices } from "../features/notices/hooks/use-notices";
import { PlannerTab } from "../features/planner/components/PlannerTab";
import type { usePlanner } from "../features/planner/hooks/use-planner";
import { MonitorTab } from "../features/system-monitor/components/MonitorTab";
import { invokeCommand } from "../shared/tauri/invoke-command";
import type { MonitorControl } from "./pill-shell-types";
import type { usePulseIslandModel } from "./use-pulse-island-model";

type Model = ReturnType<typeof usePulseIslandModel>;

export function NoticesPanel({ model, notices }: { model: Model; notices: ReturnType<typeof useNotices> }) {
  return (
    <NoticesTab
      snapshot={notices.snapshot}
      appRules={model.settings.notices.appRules}
      onRefresh={() => void notices.refresh(true)}
      onRequestAccess={() => void notices.requestAccess()}
      onOpenPrivacy={() => void notices.openPrivacy()}
      onOpenApp={(appId) => void notices.openApp(appId)}
      onSetAppRule={(appId, rule) => {
        model.setSettings({
          ...model.settings,
          notices: {
            ...model.settings.notices,
            appRules: { ...model.settings.notices.appRules, [appId]: rule },
          },
        });
        void notices.setAppRule(appId, rule);
      }}
      onMarkRead={(ids) => void notices.markRead(ids)}
      onRemove={(id) => notices.remove(id)}
      onClear={() => void notices.clear()}
      onCopyOtp={(id) => void notices.copyOtp(id)}
      onCopyBody={(body) => void invokeCommand("clipboard_copy", {
        item: { id: "notice-copy", kind: "text", payload: body, preview: body, createdAtMs: Date.now() },
      })}
      onAddToPlanner={(id, kind) => void notices.addToPlanner(id, kind)}
    />
  );
}

export function PlannerPanel({ model, planner }: { model: Model; planner: ReturnType<typeof usePlanner> }) {
  return (
    <PlannerTab
      year={planner.viewYear}
      month={planner.viewMonth}
      selectedDay={planner.selectedDay}
      weekStartsOn={model.settings.planner.weekStartsOn}
      markers={planner.markers}
      dayData={planner.dayData}
      onSelectDay={planner.selectDay}
      onChangeMonth={planner.setViewMonthYear}
      onSaveEvent={(ev) => void planner.saveEvent(ev)}
      onDeleteEvent={(id, occ, scope) => void planner.deleteEvent(id, occ, scope)}
      onClearEvents={() => void planner.clearEvents()}
      onAddTodo={(text, day) => void planner.saveTodo(text, day)}
      onToggleTodo={(todo) => {
        if (todo.externalKind) {
          void invokeCommand("routine_complete", {
            item: { id: todo.id, title: todo.text, kind: todo.externalKind, done: todo.done },
          }).then(() => planner.refresh());
        } else {
          void planner.toggleTodo(todo.id);
        }
      }}
      onMoveTodo={(id, day) => void planner.moveTodo(id, day)}
      onDeleteTodo={(id) => void planner.deleteTodo(id)}
      onTodoToEvent={(todo) => {
        const day = planner.selectedDay;
        void planner.todoToEvent(todo.id, `${day}T09:00`, `${day}T10:00`);
      }}
      onSaveNote={(day, text) => void planner.saveNote(day, text)}
    />
  );
}

export function MonitorPanel({ model, monitor }: { model: Model; monitor: MonitorControl }) {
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
