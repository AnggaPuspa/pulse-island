import { ToggleSwitch } from "../../../../shared/design/components/switch/ToggleSwitch";
import type { AppSettings, ModuleToggles } from "../../logic/settings-types";

const MODULES: ReadonlyArray<readonly [keyof ModuleToggles, string, string]> = [
  ["media", "Musik", "Kontrol pemutar media Windows (SMTC)"],
  ["agents", "AI Agent", "Pantau sesi & approval Claude, Codex, Cursor, Kiro, Antigravity"],
  ["aiUsage", "Penggunaan AI", "Pemakaian token & estimasi biaya Claude, Codex, Cursor, Antigravity"],
  ["notes", "Catatan", "Catatan cepat ke Second Brain"],
  ["status", "Status", "Indikator layanan di Beranda & pill"],
  ["clipboard", "Clipboard", "Riwayat salinan lokal dengan filter privasi"],
  ["timer", "Timer", "Timer fokus Pomodoro dengan suara & pengingat"],
  ["shelf", "Shelf", "Rak seret-dan-lepas file sementara"],
  ["notices", "Notifikasi", "Toast notifikasi Windows, kode OTP, & aturan aplikasi"],
  ["planner", "Planner", "Kalender, event berulang, to-do, & catatan harian"],
  ["monitor", "Monitor", "Pemakaian CPU, GPU, RAM, jaringan, & drive"],
  ["routines", "Rutin (API)", "Gabungkan rutinitas dari API eksternal ke Planner"],
];

interface SettingsModulesProps {
  settings: AppSettings;
  onChange: (next: AppSettings) => void;
  onToggleInstant?: (next: AppSettings) => void;
}

export function SettingsModules({ settings, onChange, onToggleInstant }: SettingsModulesProps) {
  const handleToggle = (key: keyof ModuleToggles, checked: boolean) => {
    const next: AppSettings = {
      ...settings,
      modules: { ...settings.modules, [key]: checked },
    };
    if (onToggleInstant) {
      onToggleInstant(next);
    } else {
      onChange(next);
    }
  };

  return (
    <div className="pi-settings-section">
      <div className="pi-caption pi-text-tertiary">
        Matikan modul yang tidak dibutuhkan. Perubahan langsung diterapkan & tersimpan otomatis.
      </div>
      <div className="pi-settings-card">
        {MODULES.map(([key, label, desc]) => (
          <div className="pi-setting-row" key={key}>
            <div style={{ display: "flex", flexDirection: "column", gap: 2, minWidth: 0 }}>
              <span className="pi-label-strong">{label}</span>
              <span className="pi-caption pi-text-tertiary">{desc}</span>
            </div>
            <ToggleSwitch
              label={`Modul ${label}`}
              checked={settings.modules[key]}
              onChange={(checked) => handleToggle(key, checked)}
            />
          </div>
        ))}
      </div>
    </div>
  );
}
