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
    <div className="pi-settings-group">
      <div className="pi-group-label">Hook AI Agent</div>
      {error ? <div className="pi-caption pi-color-error">{error}</div> : null}
      {tools.map((t) => {
        const installed = t.hookStatus === "installed" || t.hookStatus === "needs-trust";
        return (
          <div key={t.tool} className="pi-agent-tool-setting">
            <div className="pi-setting-row">
              <span>
                {t.label}
                <span className="pi-caption pi-text-tertiary"> · {statusLabel(t.hookStatus, t.detected)}</span>
              </span>
              <ToggleSwitch
                label={`Hook ${t.label}`}
                checked={installed}
                onChange={(checked) => (checked ? onInstall(t.tool) : onRemove(t.tool))}
              />
            </div>
            {(t.tool === "claude-code" || t.tool === "codex") ? (
              <div className="pi-setting-row">
                <span className="pi-caption pi-text-muted">Approval</span>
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
