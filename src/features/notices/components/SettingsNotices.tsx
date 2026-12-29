import { ToggleSwitch } from "../../../shared/design/components/switch/ToggleSwitch";
import type { AppSettings } from "../../settings/logic/settings-types";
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

  return (
    <div className="pi-settings-group">
      <div className="pi-group-label">Notifikasi Windows</div>
      <div className="pi-setting-row">
        <span>Status izin</span>
        <span className="pi-caption pi-text-secondary">
          {access ? accessStatusLabel(access.status) : "—"}
        </span>
      </div>
      <div className="pi-setting-row">
        <span>Akses notifikasi</span>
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
        </div>
      </div>
      <div className="pi-setting-row">
        <span>Jeda notifikasi</span>
        <ToggleSwitch label="Jeda notifikasi" checked={n.paused} onChange={(paused) => update({ paused })} />
      </div>
      <div className="pi-setting-row">
        <span>Ikon aplikasi</span>
        <ToggleSwitch label="Ikon aplikasi" checked={n.showAppIcon} onChange={(showAppIcon) => update({ showAppIcon })} />
      </div>
      <div className="pi-setting-row">
        <span>Durasi tampil (detik)</span>
        <input
          type="number"
          min={1}
          max={10}
          className="pi-control-input pi-tabular"
          aria-label="Durasi tampil notifikasi"
          value={n.toastDurationSec}
          onChange={(ev) => update({ toastDurationSec: Math.min(10, Math.max(1, Number(ev.target.value) || 3)) })}
        />
      </div>
      <div className="pi-setting-row">
        <span>Simpan riwayat (DPAPI)</span>
        <ToggleSwitch label="Simpan riwayat notifikasi" checked={n.saveHistory} onChange={(saveHistory) => update({ saveHistory })} />
      </div>
    </div>
  );
}
