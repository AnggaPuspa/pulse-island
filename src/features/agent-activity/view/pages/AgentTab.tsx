import { AppIcon } from "../../../../shared/design/icons/AppIcon";
import { BodyText } from "../../../../shared/design/typography/BodyText";
import { Heading } from "../../../../shared/design/typography/Heading";
import type { AgentSession } from "../../logic/agent-types";

interface AgentTabProps {
  sessions: AgentSession[];
  nowMs: number;
}

export function AgentTab({ sessions, nowMs }: AgentTabProps) {
  return (
    <section className="pi-tab">
      <div className="pi-tab-header">
        <Heading>AI agent</Heading>
      </div>
      {sessions.length === 0 ? (
        <BodyText muted>Belum ada sesi aktif. Pasang hook dari panduan.</BodyText>
      ) : (
        <ul className="pi-list">
          {sessions.map((session) => (
            <li key={session.sessionId} className="pi-agent-row">
              <AppIcon name="bot" size={16} className="pi-text-muted" />
              <div className="pi-agent-body">
                <div className="pi-agent-title">
                  <span className="pi-label-strong">{session.agent}</span>
                  <span className="pi-text-tertiary">{session.project}</span>
                </div>
                <div className="pi-caption pi-text-muted pi-ellipsis">
                  {session.summary || "Tanpa ringkasan"}
                </div>
              </div>
              <div className="pi-agent-meta">
                <SessionBadge status={session.status} />
                <span className="pi-caption pi-text-tertiary pi-tabular">
                  {formatDuration(nowMs - session.startedAtMs)}
                </span>
              </div>
            </li>
          ))}
        </ul>
      )}
    </section>
  );
}

function SessionBadge({ status }: { status: AgentSession["status"] }) {
  if (status === "running") {
    return (
      <span className="pi-agent-status">
        <span className="pi-spinner" aria-hidden="true" />
        <span>Berjalan</span>
      </span>
    );
  }
  if (status === "done") {
    return (
      <span className="pi-agent-status pi-color-done">
        <AppIcon name="check-circle" size={14} />
        <span>Selesai</span>
      </span>
    );
  }
  if (status === "error") {
    return (
      <span className="pi-agent-status pi-color-error">
        <AppIcon name="alert-circle" size={14} />
        <span>Error</span>
      </span>
    );
  }
  return <span className="pi-agent-status pi-text-tertiary">Tidak aktif</span>;
}

function formatDuration(ms: number): string {
  const seconds = Math.max(0, Math.floor(ms / 1000));
  const minutes = Math.floor(seconds / 60);
  return `${minutes}m ${String(seconds % 60).padStart(2, "0")}d`;
}
