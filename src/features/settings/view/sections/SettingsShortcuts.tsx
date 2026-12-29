import type { AppSettings } from "../../logic/settings-types";

interface SettingsShortcutsProps {
  settings: AppSettings;
  onChange: (next: AppSettings) => void;
}

export function SettingsShortcuts({ settings, onChange }: SettingsShortcutsProps) {
  return (
    <div className="pi-settings-card">
      <div className="pi-group-label">Shortcut & Status</div>
      <TextRow
        label="Shortcut catatan"
        value={settings.noteShortcut}
        onCommit={(noteShortcut) => onChange({ ...settings, noteShortcut })}
      />
      <TextRow
        label="Shortcut panel"
        value={settings.panelShortcut}
        onCommit={(panelShortcut) => onChange({ ...settings, panelShortcut })}
      />
      <TextRow
        label="Health Second Brain"
        value={settings.statusSecondBrainUrl}
        onCommit={(statusSecondBrainUrl) => onChange({ ...settings, statusSecondBrainUrl })}
      />
      <TextRow
        label="Health Drive"
        value={settings.statusDriveUrl}
        onCommit={(statusDriveUrl) => onChange({ ...settings, statusDriveUrl })}
      />
      <TextRow
        label="Health pengingat"
        value={settings.statusReminderUrl}
        onCommit={(statusReminderUrl) => onChange({ ...settings, statusReminderUrl })}
      />
    </div>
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
      <input
        className="pi-control-input"
        aria-label={label}
        value={value}
        onChange={(event) => onCommit(event.target.value)}
      />
    </div>
  );
}
