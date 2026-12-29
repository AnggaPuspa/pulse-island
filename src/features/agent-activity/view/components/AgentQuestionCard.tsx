import { useState } from "react";
import type { PendingRequest } from "../../logic/agent-types";

interface AgentQuestionCardProps {
  agent: string;
  request: PendingRequest;
  onAnswer: (requestId: string, key: string, answers: unknown) => void;
  onHandBack: (requestId: string) => void;
}

export function AgentQuestionCard({ agent, request, onAnswer, onHandBack }: AgentQuestionCardProps) {
  const [customText, setCustomText] = useState("");
  const firstQ = request.questions?.[0];
  const options = firstQ?.options ?? [];

  const submitAnswer = (value: string) => {
    const qText = firstQ?.question ?? request.detail;
    onAnswer(request.id, "allow", {
      questions: request.questions ?? [],
      answers: { [qText]: value },
    });
  };

  return (
    <div className="pi-agent-approval">
      <div className="pi-notice-top">
        <span className="pi-label-strong pi-color-accent">Pertanyaan</span>
        <span className="pi-caption pi-text-tertiary">{agent}</span>
      </div>
      <div className="pi-caption pi-text-primary">{firstQ?.question ?? request.detail}</div>
      <div className="pi-agent-approval-actions">
        {options.map((opt) => (
          <button
            key={opt.label}
            type="button"
            className="pi-chip-mini pi-chip-mini-accent"
            onClick={() => submitAnswer(opt.label)}
          >
            {opt.label}
          </button>
        ))}
      </div>
      <div className="pi-notice-top">
        <input
          className="pi-control-input"
          placeholder="Jawaban lain..."
          value={customText}
          onChange={(ev) => setCustomText(ev.target.value)}
          onKeyDown={(ev) => {
            if (ev.key === "Enter" && customText.trim()) submitAnswer(customText.trim());
          }}
        />
        <button type="button" className="pi-chip-mini" onClick={() => onHandBack(request.id)}>
          Tangani di {agent}
        </button>
      </div>
    </div>
  );
}
