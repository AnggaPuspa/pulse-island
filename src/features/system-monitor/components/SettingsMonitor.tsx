import { ToggleSwitch } from "../../../shared/design/components/switch/ToggleSwitch";
import type {
  AppSettings,
  MonitorCollapsedMetrics,
  MonitorPanelMetrics,
} from "../../settings/logic/settings-types";
import type { GpuAdapterInfo } from "../types";

const PANEL_ITEMS: ReadonlyArray<readonly [keyof MonitorPanelMetrics, string]> = [
  ["cpu", "CPU"],
  ["gpu", "GPU"],
  ["memory", "RAM"],
  ["network", "Jaringan"],
  ["disks", "Drive"],
  ["battery", "Baterai"],
  ["processes", "Proses"],
  ["temps", "Suhu"],
];

const COLLAPSED_ITEMS: ReadonlyArray<readonly [keyof MonitorCollapsedMetrics, string]> = [
  ["cpu", "CPU"],
  ["memory", "RAM"],
  ["gpu", "GPU"],
  ["down", "Download"],
  ["up", "Upload"],
  ["battery", "Baterai"],
];

interface SettingsMonitorProps {
  settings: AppSettings;
  adapters: GpuAdapterInfo[];
  onChange: (next: AppSettings) => void;
}

export function SettingsMonitor({ settings, adapters, onChange }: SettingsMonitorProps) {
  const mon = settings.monitor;
  const setPanel = (key: keyof MonitorPanelMetrics, val: boolean) =>
    onChange({ ...settings, monitor: { ...mon, panel: { ...mon.panel, [key]: val } } });
  const setCollapsed = (key: keyof MonitorCollapsedMetrics, val: boolean) =>
    onChange({ ...settings, monitor: { ...mon, collapsed: { ...mon.collapsed, [key]: val } } });

  return (
    <div className="pi-settings-section">
      <div className="pi-settings-card">
        <div className="pi-setting-row">
          <span>Interval collapsed</span>
          <div className="pi-seg-2" role="group" aria-label="Interval collapsed">
            {[2000, 3000].map((ms) => (
              <button
                key={ms}
                type="button"
                className={mon.collapsedIntervalMs === ms ? "pi-seg-btn pi-seg-active" : "pi-seg-btn"}
                onClick={() => onChange({ ...settings, monitor: { ...mon, collapsedIntervalMs: ms } })}
              >
                {ms / 1000}d
              </button>
            ))}
          </div>
        </div>
        {adapters.length > 1 ? (
          <div className="pi-setting-row">
            <span>Kartu GPU</span>
            <select
              className="pi-control-input"
              aria-label="Kartu GPU"
              value={mon.selectedGpuLuid}
              onChange={(e) => onChange({ ...settings, monitor: { ...mon, selectedGpuLuid: e.target.value } })}
            >
              <option value="">Otomatis (diskrit)</option>
              {adapters.map((a) => (
                <option key={a.luid} value={a.luid}>{a.name}</option>
              ))}
            </select>
          </div>
        ) : null}
      </div>
      <div className="pi-settings-card">
        <div className="pi-group-label">Panel Monitor</div>
        <div className="pi-toggle-grid-2">
          {PANEL_ITEMS.map(([key, label]) => (
            <div className="pi-setting-row" key={key}>
              <span>{label}</span>
              <ToggleSwitch label={`Panel ${label}`} checked={mon.panel[key]} onChange={(v) => setPanel(key, v)} />
            </div>
          ))}
        </div>
      </div>
      <div className="pi-settings-card">
        <div className="pi-group-label">Tampil di collapsed</div>
        <div className="pi-toggle-grid-2">
          {COLLAPSED_ITEMS.map(([key, label]) => (
            <div className="pi-setting-row" key={key}>
              <span>{label}</span>
              <ToggleSwitch label={`Collapsed ${label}`} checked={mon.collapsed[key]} onChange={(v) => setCollapsed(key, v)} />
            </div>
          ))}
        </div>
      </div>
    </div>
  );
}
