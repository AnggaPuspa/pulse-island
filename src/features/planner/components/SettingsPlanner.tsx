import { ToggleSwitch } from "../../../shared/design/components/switch/ToggleSwitch";
import type {
  AppSettings,
  CompletedTodoMode,
  WeekStart,
} from "../../settings/logic/settings-types";

interface SettingsPlannerProps {
  settings: AppSettings;
  onChange: (next: AppSettings) => void;
}

export function SettingsPlanner({ settings, onChange }: SettingsPlannerProps) {
  const p = settings.planner;
  const update = (patch: Partial<AppSettings["planner"]>) =>
    onChange({ ...settings, planner: { ...p, ...patch } });

  return (
    <div className="pi-settings-section">
      <div className="pi-settings-card">
        <div className="pi-group-label">Kalender & To-do</div>
        <div className="pi-setting-row">
          <span>Awal minggu</span>
          <div className="pi-seg-2" role="group" aria-label="Awal minggu">
            {(["monday", "sunday"] as WeekStart[]).map((w) => (
              <button
                key={w}
                type="button"
                className={p.weekStartsOn === w ? "pi-seg-btn pi-seg-active" : "pi-seg-btn"}
                onClick={() => update({ weekStartsOn: w })}
              >
                {w === "monday" ? "Senin" : "Minggu"}
              </button>
            ))}
          </div>
        </div>
        <div className="pi-setting-row">
          <span>To-do selesai</span>
          <select
            className="pi-control-input"
            aria-label="To-do selesai"
            value={p.completedTodoMode}
            onChange={(e) => update({ completedTodoMode: e.target.value as CompletedTodoMode })}
          >
            <option value="bottom">Pindah bawah</option>
            <option value="keep">Tetap</option>
            <option value="hide">Sembunyikan</option>
          </select>
        </div>
        <div className="pi-setting-row">
          <span>Bawa to-do terbuka</span>
          <ToggleSwitch label="Bawa to-do belum selesai" checked={p.carryOverTodos} onChange={(v) => update({ carryOverTodos: v })} />
        </div>
        <div className="pi-setting-row">
          <span>Tampil di collapsed</span>
          <ToggleSwitch label="Tampil planner di collapsed" checked={p.showInCollapsed} onChange={(v) => update({ showInCollapsed: v })} />
        </div>
        <div className="pi-setting-row">
          <span>Tunda default (mnt)</span>
          <input
            className="pi-control-input pi-input-num pi-tabular"
            type="number"
            min={1}
            max={120}
            value={p.defaultSnoozeMinutes}
            onChange={(e) => update({ defaultSnoozeMinutes: Math.max(1, Number(e.target.value) || 10) })}
          />
        </div>
      </div>
    </div>
  );
}
