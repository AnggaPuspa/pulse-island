import { useState } from "react";
import { AppIcon, type AppIconName } from "../../../../shared/design/icons/AppIcon";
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
import { SettingsShortcuts } from "../sections/SettingsShortcuts";

export type SettingsSection =
  | "general"
  | "modules"
  | "agents"
  | "notices"
  | "monitor"
  | "planner"
  | "connections";

const NAV_ITEMS: ReadonlyArray<{ id: SettingsSection; label: string; icon: AppIconName }> = [
  { id: "general", label: "Umum", icon: "settings" },
  { id: "modules", label: "Modul", icon: "archive" },
  { id: "agents", label: "AI Agent", icon: "bot" },
  { id: "notices", label: "Notifikasi", icon: "bell" },
  { id: "monitor", label: "Monitor", icon: "activity" },
  { id: "planner", label: "Planner", icon: "calendar" },
  { id: "connections", label: "Koneksi", icon: "external-link" },
];

interface SettingsTabProps {
  settings: AppSettings;
  gpuAdapters?: GpuAdapterInfo[];
  notices?: ReturnType<typeof useNotices>;
  agentsAdmin?: ReturnType<typeof useAgentsAdmin>;
  section?: SettingsSection;
  onSectionChange?: (section: SettingsSection) => void;
  onInstantSave?: (next: AppSettings) => void;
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
  section,
  onSectionChange,
  onInstantSave,
  tokenDraft,
  reminderTokenDraft,
  saved = false,
  onTokenDraft,
  onReminderTokenDraft,
  onChange,
  onSave,
}: SettingsTabProps) {
  const [localSection, setLocalSection] = useState<SettingsSection>("general");
  const active = section ?? localSection;
  const setActive = onSectionChange ?? setLocalSection;
  const taskbarStatus = useTaskbarStatus(settings.transparentTaskbar, saved);
  const activeLabel = NAV_ITEMS.find((i) => i.id === active)?.label ?? "Pengaturan";

  return (
    <section className="pi-settings-shell">
      <nav className="pi-settings-nav" aria-label="Kategori pengaturan">
        {NAV_ITEMS.map((item) => (
          <button
            key={item.id}
            type="button"
            className={active === item.id ? "pi-settings-nav-btn pi-settings-nav-active" : "pi-settings-nav-btn"}
            onClick={() => setActive(item.id)}
          >
            <AppIcon name={item.icon} size={14} />
            <span>{item.label}</span>
          </button>
        ))}
      </nav>
      <div className="pi-settings-pane">
        <div className="pi-settings-head">
          <Heading>{activeLabel}</Heading>
          <button type="button" className="pi-btn pi-btn-primary" onClick={onSave}>
            {saved ? "Tersimpan" : "Simpan"}
          </button>
        </div>
        <div className="pi-settings-body">
          {active === "general" ? (
            <SettingsPlacement settings={settings} taskbarStatus={taskbarStatus} onChange={onChange} />
          ) : active === "modules" ? (
            <SettingsModules settings={settings} onChange={onChange} onToggleInstant={onInstantSave} />
          ) : active === "agents" && agentsAdmin ? (
            <SettingsAgents
              tools={agentsAdmin.tools}
              error={agentsAdmin.error}
              onInstall={(tool) => void agentsAdmin.installHooks(tool)}
              onRemove={(tool) => void agentsAdmin.removeHooks(tool)}
              onSetMode={(tool, mode) => void agentsAdmin.setToolMode(tool, mode)}
            />
          ) : active === "notices" ? (
            <SettingsNotices
              settings={settings}
              access={notices?.snapshot.access}
              onChange={onChange}
              onRequestAccess={() => void notices?.requestAccess()}
              onOpenPrivacy={() => void notices?.openPrivacy()}
            />
          ) : active === "monitor" ? (
            <SettingsMonitor settings={settings} adapters={gpuAdapters} onChange={onChange} />
          ) : active === "planner" ? (
            <SettingsPlanner settings={settings} onChange={onChange} />
          ) : (
            <div className="pi-settings-section">
              <SettingsConnections
                settings={settings}
                tokenDraft={tokenDraft}
                reminderTokenDraft={reminderTokenDraft}
                onTokenDraft={onTokenDraft}
                onReminderTokenDraft={onReminderTokenDraft}
                onChange={onChange}
              />
              <SettingsShortcuts settings={settings} onChange={onChange} />
            </div>
          )}
        </div>
      </div>
    </section>
  );
}
