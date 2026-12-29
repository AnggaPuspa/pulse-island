import { ToggleSwitch } from "../../../../shared/design/components/switch/ToggleSwitch";
import type { AppSettings, ModuleToggles } from "../../logic/settings-types";

const MODULES: ReadonlyArray<readonly [keyof ModuleToggles, string]> = [
  ["media", "Musik"],
  ["agents", "AI"],
  ["notes", "Catatan"],
  ["status", "Status"],
  ["clipboard", "Clipboard"],
  ["timer", "Timer"],
  ["shelf", "Shelf"],
  ["notices", "Notifikasi"],
  ["planner", "Planner"],
  ["monitor", "Monitor"],
  ["routines", "Rutin (API)"],
];

interface SettingsModulesProps {
  settings: AppSettings;
  onChange: (next: AppSettings) => void;
}

export function SettingsModules({ settings, onChange }: SettingsModulesProps) {
  return (
    <>
      <div className="pi-settings-group">
        <div className="pi-group-label">Shortcut & status</div>
        <TextRow label="Shortcut catatan" value={settings.noteShortcut} onCommit={(noteShortcut) => onChange({ ...settings, noteShortcut })} />
        <TextRow label="Shortcut panel" value={settings.panelShortcut} onCommit={(panelShortcut) => onChange({ ...settings, panelShortcut })} />
        <TextRow label="Health Second Brain" value={settings.statusSecondBrainUrl} onCommit={(statusSecondBrainUrl) => onChange({ ...settings, statusSecondBrainUrl })} />
        <TextRow label="Health Drive" value={settings.statusDriveUrl} onCommit={(statusDriveUrl) => onChange({ ...settings, statusDriveUrl })} />
        <TextRow label="Health pengingat" value={settings.statusReminderUrl} onCommit={(statusReminderUrl) => onChange({ ...settings, statusReminderUrl })} />
        <div className="pi-setting-row">
          <span>Suara timer</span>
          <ToggleSwitch
            label="Suara timer"
            checked={settings.timerSound}
            onChange={(timerSound) => onChange({ ...settings, timerSound })}
          />
        </div>
      </div>
      <div className="pi-settings-group">
        <div className="pi-group-label">Modul</div>
        {MODULES.map(([key, label]) => (
          <div className="pi-setting-row" key={key}>
            <span>{label}</span>
            <ToggleSwitch
              label={`Modul ${label}`}
              checked={settings.modules[key]}
              onChange={(checked) => toggleModule(settings, onChange, key, checked)}
            />
          </div>
        ))}
      </div>
    </>
  );
}

function TextRow({
  label,
  value,
  onCommit,
}: {
  label: string;
  value: string;
  onCommit: (value: string) => void;
}) {
  return (
    <div className="pi-setting-row">
      <span>{label}</span>
      <input className="pi-control-input" aria-label={label} value={value} onChange={(event) => onCommit(event.target.value)} />
    </div>
  );
}

function toggleModule(
  settings: AppSettings,
  onChange: (next: AppSettings) => void,
  key: keyof ModuleToggles,
  checked: boolean,
): void {
  onChange({ ...settings, modules: { ...settings.modules, [key]: checked } });
}
