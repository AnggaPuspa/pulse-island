import type { AppSettings } from "../../logic/settings-types";

interface SettingsConnectionsProps {
  settings: AppSettings;
  tokenDraft: string;
  reminderTokenDraft: string;
  onTokenDraft: (value: string) => void;
  onReminderTokenDraft: (value: string) => void;
  onChange: (next: AppSettings) => void;
}

export function SettingsConnections({
  settings,
  tokenDraft,
  reminderTokenDraft,
  onTokenDraft,
  onReminderTokenDraft,
  onChange,
}: SettingsConnectionsProps) {
  return (
    <div className="pi-settings-group">
      <div className="pi-group-label">Koneksi</div>
      <SettingsTextRow label="URL Second Brain" value={settings.secondBrainUrl} onValue={(secondBrainUrl) => onChange({ ...settings, secondBrainUrl })} />
      <SettingsPasswordRow label="Token Second Brain" value={tokenDraft} onValue={onTokenDraft} />
      <SettingsTextRow label="Bank default" value={settings.defaultBank} onValue={(defaultBank) => onChange({ ...settings, defaultBank })} />
      <SettingsTextRow label="Dashboard" value={settings.dashboardUrl} onValue={(dashboardUrl) => onChange({ ...settings, dashboardUrl })} />
      <SettingsTextRow label="API pengingat" value={settings.reminderApiUrl} onValue={(reminderApiUrl) => onChange({ ...settings, reminderApiUrl })} />
      <SettingsPasswordRow label="Token pengingat" value={reminderTokenDraft} onValue={onReminderTokenDraft} />
    </div>
  );
}

function SettingsTextRow({
  label,
  value,
  onValue,
}: {
  label: string;
  value: string;
  onValue: (value: string) => void;
}) {
  return (
    <div className="pi-setting-row">
      <span>{label}</span>
      <input className="pi-control-input" aria-label={label} value={value} onChange={(event) => onValue(event.target.value)} />
    </div>
  );
}

function SettingsPasswordRow({
  label,
  value,
  onValue,
}: {
  label: string;
  value: string;
  onValue: (value: string) => void;
}) {
  return (
    <div className="pi-setting-row">
      <span>{label}</span>
      <input
        type="password"
        className="pi-control-input"
        aria-label={label}
        placeholder="Tersimpan aman"
        value={value}
        onChange={(event) => onValue(event.target.value)}
      />
    </div>
  );
}
