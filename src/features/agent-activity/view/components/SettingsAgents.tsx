import { ToggleSwitch } from "../../../../shared/design/components/switch/ToggleSwitch";
import type { DetectedTool } from "../../logic/agent-types";

interface SettingsAgentsProps {
  tools: DetectedTool[];
  error: string | null;
  onInstall: (tool: string) => void;
  onRemove: (tool: string) => void;
  onSetMode: (tool: string, mode: "answer" | "notify") => void;
}

export function SettingsAgents({ tools, error, onInstall, onRemove, onSetMode }: SettingsAgentsProps) {
  return (
    <div className="pi-settings-section">
      {error ? <div className="pi-caption pi-color-error">{error}</div> : null}
      <div className="pi-caption pi-text-tertiary">
        Konfigurasi hanya diubah saat toggle diaktifkan. Cadangan <code>.pulseisland-backup</code> dibuat otomatis sebelum edit pertama.
      </div>
      {tools.map((t) => {
        const installed = t.hookStatus === "installed" || t.hookStatus === "needs-trust";
        const needsUpdate = t.hookStatus === "needs-update";
        return (
          <div key={t.tool} className="pi-settings-card pi-agent-card">
            <div className="pi-setting-row">
              <div className="pi-agent-card-title">
                <span className="pi-label-strong">{t.label}</span>
                <span className={badgeClass(t.hookStatus)}>{statusLabel(t.hookStatus, t.detected)}</span>
              </div>
              <div className="pi-notice-header-actions">
                {needsUpdate ? (
                  <button type="button" className="pi-chip-mini pi-chip-mini-accent" onClick={() => onInstall(t.tool)}>
                    Perbarui
                  </button>
                ) : null}
                <ToggleSwitch
                  label={`Hook ${t.label}`}
                  checked={installed}
                  onChange={(checked) => (checked ? onInstall(t.tool) : onRemove(t.tool))}
                />
              </div>
            </div>
            <div className="pi-caption pi-text-tertiary pi-ellipsis" title={t.configPath}>
              {t.configPath}
            </div>
            <div className="pi-caption pi-text-muted">{t.note}</div>
            {t.tool === "claude-code" || t.tool === "codex" ? (
              <div className="pi-setting-row">
                <span className="pi-caption pi-text-secondary">Mode approval</span>
                <select
                  className="pi-control-input"
                  aria-label={`Mode approval ${t.label}`}
                  value={t.mode}
                  onChange={(ev) => onSetMode(t.tool, ev.target.value as "answer" | "notify")}
                >
                  <option value="notify">Hanya beri tahu</option>
                  <option value="answer">Jawab dari island</option>
                </select>
              </div>
            ) : null}
          </div>
        );
      })}
    </div>
  );
}

function statusLabel(status: DetectedTool["hookStatus"], detected: boolean): string {
  if (status === "installed") return "Terpasang";
  if (status === "needs-trust") return "Perlu /hooks di Codex";
  if (status === "needs-update") return "Perlu diperbarui";
  if (status === "invalid-json") return "JSON tidak valid";
  return detected ? "Terdeteksi" : "Belum ditemukan";
}

function badgeClass(status: DetectedTool["hookStatus"]): string {
  if (status === "installed") return "pi-badge pi-badge-ok";
  if (status === "needs-update" || status === "needs-trust") return "pi-badge pi-badge-warn";
  if (status === "invalid-json") return "pi-badge pi-badge-err";
  return "pi-badge";
}
