import { AppIcon } from "../../../../shared/design/icons/AppIcon";
import { BodyText } from "../../../../shared/design/typography/BodyText";
import { Heading } from "../../../../shared/design/typography/Heading";
import type { AgentSession, DetectedTool } from "../../logic/agent-types";
import { AgentApprovalCard } from "../components/AgentApprovalCard";
import { AgentQuestionCard } from "../components/AgentQuestionCard";

interface AgentTabProps {
  sessions: AgentSession[];
  tools?: DetectedTool[];
  nowMs: number;
  onAnswer?: (requestId: string, key: string, answers?: unknown) => void;
  onHandBack?: (requestId: string) => void;
  onManageHooks?: () => void;
}

export function AgentTab({ sessions, tools = [], nowMs, onAnswer, onHandBack, onManageHooks }: AgentTabProps) {
  const needsUpdate = tools.filter((t) => t.hookStatus === "needs-update").length;
  const installed = tools.filter((t) => t.hookStatus === "installed" || t.hookStatus === "needs-trust").length;

  return (
    <section className="pi-tab">
      <div className="pi-tab-header">
        <Heading>AI agent</Heading>
        {onManageHooks ? (
          <button type="button" className="pi-chip-mini pi-chip-mini-accent" onClick={onManageHooks}>
            Kelola Hook
          </button>
        ) : null}
      </div>
      {tools.length > 0 ? (
        <div className="pi-agent-tool-strip">
          <span className="pi-caption pi-text-tertiary pi-tabular">
            {installed}/{tools.length} hook terpasang
          </span>
          {needsUpdate > 0 ? (
            <button type="button" className="pi-badge-warn" onClick={onManageHooks}>
              {needsUpdate} perlu diperbarui
            </button>
          ) : null}
        </div>
      ) : null}
      {sessions.length === 0 ? (
        <div className="pi-settings-card pi-agent-empty">
          <BodyText muted>Belum ada sesi aktif.</BodyText>
          <span className="pi-caption pi-text-tertiary">
            Pasang atau perbarui hook tool di Pengaturan › AI Agent untuk melihat status sesi secara live.
          </span>
          {onManageHooks ? (
            <button type="button" className="pi-btn pi-btn-primary" onClick={onManageHooks}>
              Buka Pengaturan AI Agent
            </button>
          ) : null}
        </div>
      ) : (
        <ul className="pi-list">
          {sessions.map((session) => (
            <li key={session.key ?? session.sessionId} className="pi-agent-item">
              <div className="pi-agent-row">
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
              </div>
              {session.pending && session.pending.kind === "approval" && onAnswer && onHandBack ? (
                <AgentApprovalCard
                  agent={session.agent}
                  request={session.pending}
                  onAnswer={(id, key) => onAnswer(id, key)}
                  onHandBack={onHandBack}
                />
              ) : null}
              {session.pending && session.pending.kind === "question" && onAnswer && onHandBack ? (
                <AgentQuestionCard
                  agent={session.agent}
                  request={session.pending}
                  onAnswer={onAnswer}
                  onHandBack={onHandBack}
                />
              ) : null}
            </li>
          ))}
        </ul>
      )}
    </section>
  );
}

function SessionBadge({ status }: { status: AgentSession["status"] }) {
  if (status === "running" || status === "working") {
    return (
      <span className="pi-agent-status">
        <span className="pi-spinner" aria-hidden="true" />
        <span>Berjalan</span>
      </span>
    );
  }
  if (status === "approval") {
    return (
      <span className="pi-agent-status pi-color-warning">
        <AppIcon name="alert-triangle" size={14} />
        <span>Izin</span>
      </span>
    );
  }
  if (status === "question") return <span className="pi-agent-status pi-color-accent">? Jawab</span>;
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
  if (status === "interrupted") return <span className="pi-agent-status pi-text-tertiary">Dihentikan</span>;
  if (status === "idle") return <span className="pi-agent-status pi-text-muted">Siap</span>;
  return <span className="pi-agent-status pi-text-tertiary">Tidak aktif</span>;
}

function formatDuration(ms: number): string {
  const seconds = Math.max(0, Math.floor(ms / 1000));
  return `${Math.floor(seconds / 60)}m ${String(seconds % 60).padStart(2, "0")}d`;
}
