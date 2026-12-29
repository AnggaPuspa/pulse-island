import { ToggleSwitch } from "../../../../shared/design/components/switch/ToggleSwitch";
import { BodyText } from "../../../../shared/design/typography/BodyText";
import type { AppSettings } from "../../logic/settings-types";
import type { TaskbarTransparencyStatus } from "../../view_model/use-taskbar-status";

interface SettingsPlacementProps {
  settings: AppSettings;
  taskbarStatus?: TaskbarTransparencyStatus | null;
  onChange: (next: AppSettings) => void;
}

export function SettingsPlacement({ settings, taskbarStatus, onChange }: SettingsPlacementProps) {
  return (
    <div className="pi-settings-section">
      <div className="pi-settings-card">
        <div className="pi-group-label">Penempatan</div>
        <div className="pi-setting-row">
          <span>Posisi</span>
          <select
            className="pi-control-input"
            aria-label="Posisi pill"
            value={settings.anchor}
            onChange={(event) => onChange({ ...settings, anchor: event.target.value as AppSettings["anchor"] })}
          >
            <option value="center">Tengah</option>
            <option value="top-right">Kanan atas</option>
          </select>
        </div>
        <div className="pi-setting-row">
          <span>Gaya island</span>
          <select
            className="pi-control-input"
            aria-label="Gaya island"
            value={settings.islandStyle}
            onChange={(event) =>
              onChange({ ...settings, islandStyle: event.target.value as AppSettings["islandStyle"] })
            }
          >
            <option value="notch">Notch menempel atas</option>
            <option value="capsule">Kapsul melayang</option>
          </select>
        </div>
        <div className="pi-setting-row">
          <span>Ruang khusus atas (mode macOS)</span>
          <ToggleSwitch
            label="Ruang khusus atas"
            checked={settings.reserveTopSpace}
            onChange={(reserveTopSpace) => onChange({ ...settings, reserveTopSpace })}
          />
        </div>
        <BodyText caption muted>
          Menyisakan ruang atas agar jendela yang dimaksimalkan tidak tertutup island.
        </BodyText>
        <div className="pi-setting-row">
          <span>Jarak atas (px)</span>
          <input
            type="number"
            className="pi-control-input pi-input-num pi-tabular"
            aria-label="Jarak atas dalam piksel"
            disabled={settings.islandStyle === "notch"}
            value={settings.islandStyle === "notch" ? 0 : settings.topOffsetPx}
            onChange={(event) => onChange({ ...settings, topOffsetPx: Number(event.target.value) })}
          />
        </div>
        {settings.islandStyle === "notch" ? (
          <BodyText caption muted>
            Notch menempel di tepi atas layar.
          </BodyText>
        ) : null}
        <div className="pi-setting-row">
          <span>Pemicu panel</span>
          <select
            className="pi-control-input"
            aria-label="Pemicu panel"
            value={settings.panelTrigger}
            onChange={(event) =>
              onChange({ ...settings, panelTrigger: event.target.value as AppSettings["panelTrigger"] })
            }
          >
            <option value="click">Klik</option>
            <option value="hover">Hover</option>
          </select>
        </div>
      </div>
      <div className="pi-settings-card">
        <div className="pi-group-label">Perilaku</div>
        <div className="pi-setting-row">
          <span>Jalankan saat Windows mulai</span>
          <ToggleSwitch
            label="Jalankan saat Windows mulai"
            checked={settings.launchAtStartup}
            onChange={(launchAtStartup) => onChange({ ...settings, launchAtStartup })}
          />
        </div>
        <div className="pi-setting-row">
          <span>Jangan Ganggu</span>
          <ToggleSwitch
            label="Jangan Ganggu"
            checked={settings.doNotDisturb}
            onChange={(doNotDisturb) => onChange({ ...settings, doNotDisturb })}
          />
        </div>
        <div className="pi-setting-row">
          <span>Suara timer</span>
          <ToggleSwitch
            label="Suara timer"
            checked={settings.timerSound}
            onChange={(timerSound) => onChange({ ...settings, timerSound })}
          />
        </div>
        <div className="pi-setting-row">
          <span>Taskbar transparan</span>
          <ToggleSwitch
            label="Taskbar transparan"
            checked={settings.transparentTaskbar}
            onChange={(transparentTaskbar) => onChange({ ...settings, transparentTaskbar })}
          />
        </div>
        {taskbarStatus ? (
          <BodyText caption muted>
            {taskbarStatus.message}
          </BodyText>
        ) : null}
      </div>
    </div>
  );
}
