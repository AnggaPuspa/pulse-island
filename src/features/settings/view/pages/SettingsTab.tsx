import { Heading } from "../../../../shared/design/typography/Heading";
import type { useAgentsAdmin } from "../../../agent-activity/hooks/use-agents";
import { SettingsAgents } from "../../../agent-activity/view/components/SettingsAgents";
import { SettingsNotices } from "../../../notices/components/SettingsNotices";
import type { useNotices } from "../../../notices/hooks/use-notices";
import { SettingsPlanner } from "../../../planner/components/SettingsPlanner";
import { SettingsMonitor } from "../../../system-monitor/components/SettingsMonitor";
import type { GpuAdapterInfo } from "../../../system-monitor/types";
import type { AppSettings } from "../../logic/settings-types";
import { useTaskbarStatus } from "../../view_model/use-taskbar-status";
import { SettingsConnections } from "../sections/SettingsConnections";
import { SettingsModules } from "../sections/SettingsModules";
import { SettingsPlacement } from "../sections/SettingsPlacement";

interface SettingsTabProps {
  settings: AppSettings;
  gpuAdapters?: GpuAdapterInfo[];
  notices?: ReturnType<typeof useNotices>;
  agentsAdmin?: ReturnType<typeof useAgentsAdmin>;
  tokenDraft: string;
  reminderTokenDraft: string;
  saved?: boolean;
  onTokenDraft: (value: string) => void;
  onReminderTokenDraft: (value: string) => void;
  onChange: (next: AppSettings) => void;
  onSave: () => void;
}

export function SettingsTab({
  settings,
  gpuAdapters = [],
  notices,
  agentsAdmin,
  tokenDraft,
  reminderTokenDraft,
  saved = false,
  onTokenDraft,
  onReminderTokenDraft,
  onChange,
  onSave,
}: SettingsTabProps) {
  const taskbarStatus = useTaskbarStatus(settings.transparentTaskbar, saved);
  return (
    <section className="pi-tab pi-settings">
      <div className="pi-tab-header">
        <Heading>Pengaturan</Heading>
        <button type="button" className="pi-btn pi-btn-primary" onClick={onSave}>
          {saved ? "Tersimpan" : "Simpan"}
        </button>
      </div>
      <SettingsPlacement settings={settings} taskbarStatus={taskbarStatus} onChange={onChange} />
      <SettingsConnections
        settings={settings}
        tokenDraft={tokenDraft}
        reminderTokenDraft={reminderTokenDraft}
        onTokenDraft={onTokenDraft}
        onReminderTokenDraft={onReminderTokenDraft}
        onChange={onChange}
      />
      <SettingsMonitor settings={settings} adapters={gpuAdapters} onChange={onChange} />
      <SettingsPlanner settings={settings} onChange={onChange} />
      <SettingsNotices
        settings={settings}
        access={notices?.snapshot.access}
        onChange={onChange}
        onRequestAccess={() => void notices?.requestAccess()}
        onOpenPrivacy={() => void notices?.openPrivacy()}
      />
      {agentsAdmin ? (
        <SettingsAgents
          tools={agentsAdmin.tools}
          error={agentsAdmin.error}
          onInstall={(tool) => void agentsAdmin.installHooks(tool)}
          onRemove={(tool) => void agentsAdmin.removeHooks(tool)}
          onSetMode={(tool, mode) => void agentsAdmin.setToolMode(tool, mode)}
        />
      ) : null}
      <SettingsModules settings={settings} onChange={onChange} />
    </section>
  );
}
