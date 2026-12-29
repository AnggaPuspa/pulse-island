import type { PendingRequest } from "../../logic/agent-types";

interface AgentApprovalCardProps {
  agent: string;
  request: PendingRequest;
  onAnswer: (requestId: string, key: string) => void;
  onHandBack: (requestId: string) => void;
}

export function AgentApprovalCard({ agent, request, onAnswer, onHandBack }: AgentApprovalCardProps) {
  return (
    <div className="pi-agent-approval">
      <div className="pi-notice-top">
        <span className="pi-label-strong pi-color-warning">Izin {request.toolName}</span>
        <span className="pi-caption pi-text-tertiary">{agent}</span>
      </div>
      <div className="pi-agent-approval-detail">{request.detail}</div>
      <div className="pi-agent-approval-actions">
        {request.options.map((opt) => {
          if (opt.key === "handback") {
            return (
              <button
                key={opt.key}
                type="button"
                className="pi-chip-mini"
                onClick={() => onHandBack(request.id)}
              >
                Tangani di {agent}
              </button>
            );
          }
          const cls = opt.key === "allow" || opt.key === "always"
            ? "pi-chip-mini pi-chip-mini-accent"
            : "pi-chip-mini";
          return (
            <button
              key={opt.key}
              type="button"
              className={cls}
              onClick={() => onAnswer(request.id, opt.key)}
            >
              {opt.label}
            </button>
          );
        })}
      </div>
    </div>
  );
}
