import { ToggleSwitch } from "../../../shared/design/components/switch/ToggleSwitch";
import { invokeCommand } from "../../../shared/tauri/invoke-command";
import type { AppSettings, NoticeAppRule } from "../../settings/logic/settings-types";
import type { NoticeAccessInfo } from "../types";
import { accessStatusLabel } from "../viewModel";

interface SettingsNoticesProps {
  settings: AppSettings;
  access?: NoticeAccessInfo;
  onChange: (next: AppSettings) => void;
  onRequestAccess?: () => void;
  onOpenPrivacy?: () => void;
}

export function SettingsNotices({
  settings,
  access,
  onChange,
  onRequestAccess,
  onOpenPrivacy,
}: SettingsNoticesProps) {
  const n = settings.notices;
  const update = (patch: Partial<AppSettings["notices"]>) =>
    onChange({ ...settings, notices: { ...n, ...patch } });
  const ruleEntries = Object.entries(n.appRules);

  return (
    <div className="pi-settings-section">
      <div className="pi-settings-card">
        <div className="pi-group-label">Izin & Tampilan</div>
        <div className="pi-setting-row">
          <span>Status izin</span>
          <span className="pi-caption pi-text-secondary">
            {access ? accessStatusLabel(access.status) : "—"}
          </span>
        </div>
        <div className="pi-setting-row">
          <span>Akses Windows</span>
          <div className="pi-notice-header-actions">
            {access?.status !== "allowed" && onRequestAccess ? (
              <button type="button" className="pi-chip-mini pi-chip-mini-accent" onClick={onRequestAccess}>
                Izinkan
              </button>
            ) : null}
            {onOpenPrivacy ? (
              <button type="button" className="pi-chip-mini" onClick={onOpenPrivacy}>
                Privasi Windows
              </button>
            ) : null}
            <button
              type="button"
              className="pi-chip-mini"
              onClick={() => void invokeCommand("notices_open_windows_settings")}
            >
              Banner Windows
            </button>
          </div>
        </div>
        <span className="pi-caption pi-text-tertiary">
          Agar hanya notif PulseIsland yang tampil: nyalakan Do not disturb di Windows, atau matikan Show notification banners per aplikasi sambil membiarkan Notification center tetap aktif.
        </span>
        <div className="pi-setting-row">
          <span>Jeda notifikasi</span>
          <ToggleSwitch label="Jeda notifikasi" checked={n.paused} onChange={(paused) => update({ paused })} />
        </div>
        <div className="pi-setting-row">
          <span>Ikon aplikasi</span>
          <ToggleSwitch label="Ikon aplikasi" checked={n.showAppIcon} onChange={(showAppIcon) => update({ showAppIcon })} />
        </div>
        <div className="pi-setting-row">
          <span>Durasi toast (detik)</span>
          <input
            type="number"
            min={1}
            max={10}
            className="pi-control-input pi-input-num pi-tabular"
            aria-label="Durasi tampil notifikasi"
            value={n.toastDurationSec}
            onChange={(ev) => update({ toastDurationSec: Math.min(10, Math.max(1, Number(ev.target.value) || 3)) })}
          />
        </div>
      </div>
      <div className="pi-settings-card">
        <div className="pi-group-label">Riwayat</div>
        <div className="pi-setting-row">
          <span>Simpan terenkripsi (DPAPI)</span>
          <ToggleSwitch label="Simpan riwayat notifikasi" checked={n.saveHistory} onChange={(saveHistory) => update({ saveHistory })} />
        </div>
        <div className="pi-setting-row">
          <span>Batas riwayat</span>
          <input
            type="number"
            min={20}
            max={500}
            className="pi-control-input pi-input-num pi-tabular"
            aria-label="Batas riwayat notifikasi"
            value={n.historyLimit}
            onChange={(ev) => update({ historyLimit: Math.min(500, Math.max(20, Number(ev.target.value) || 200)) })}
          />
        </div>
      </div>
      {ruleEntries.length > 0 ? (
        <div className="pi-settings-card">
          <div className="pi-group-label">Aturan per aplikasi</div>
          {ruleEntries.map(([appId, rule]) => (
            <div className="pi-setting-row" key={appId}>
              <span className="pi-caption pi-ellipsis">{appId}</span>
              <select
                className="pi-control-input"
                aria-label={`Aturan ${appId}`}
                value={rule}
                onChange={(ev) =>
                  update({ appRules: { ...n.appRules, [appId]: ev.target.value as NoticeAppRule } })
                }
              >
                <option value="allow">Tampilkan</option>
                <option value="silent">Senyap</option>
                <option value="ignore">Abaikan</option>
              </select>
            </div>
          ))}
        </div>
      ) : null}
    </div>
  );
}
