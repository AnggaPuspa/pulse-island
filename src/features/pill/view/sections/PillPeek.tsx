import type { MouseEvent } from "react";
import { IconButton } from "../../../../shared/design/components/icon-button/IconButton";
import { AppIcon } from "../../../../shared/design/icons/AppIcon";

interface PillPeekProps {
  hasMedia: boolean;
  playing: boolean;
  agentLabel: string;
  hasNotes?: boolean;
  onPrev: () => void;
  onToggle: () => void;
  onNext: () => void;
  onNote: () => void;
}

export function PillPeek({ hasMedia, playing, agentLabel, hasNotes = true, onPrev, onToggle, onNext, onNote }: PillPeekProps) {
  return (
    <div className="pi-peek pi-capsule">
      {hasMedia ? <MediaPeekButtons playing={playing} onPrev={onPrev} onToggle={onToggle} onNext={onNext} /> : null}
      {agentLabel ? (
        <span className="pi-peek-agent">
          <AppIcon name="bot" size={14} />
          <span className="pi-compact-text">{agentLabel}</span>
        </span>
      ) : null}
      {hasNotes ? (
        <IconButton label="Catatan cepat" size="peek" onClick={stopThen(onNote)}>
          <AppIcon name="notebook-pen" size={16} />
        </IconButton>
      ) : null}
    </div>
  );
}

function MediaPeekButtons({
  playing,
  onPrev,
  onToggle,
  onNext,
}: Pick<PillPeekProps, "playing" | "onPrev" | "onToggle" | "onNext">) {
  return (
    <div className="pi-peek-media">
      <IconButton label="Sebelumnya" size="peek" onClick={stopThen(onPrev)}>
        <AppIcon name="skip-back" size={16} />
      </IconButton>
      <IconButton label={playing ? "Jeda" : "Putar"} size="peek" onClick={stopThen(onToggle)}>
        <AppIcon name={playing ? "pause" : "play"} size={16} />
      </IconButton>
      <IconButton label="Berikutnya" size="peek" onClick={stopThen(onNext)}>
        <AppIcon name="skip-forward" size={16} />
      </IconButton>
    </div>
  );
}

function stopThen(action: () => void) {
  return (event: MouseEvent<HTMLButtonElement>) => {
    event.stopPropagation();
    action();
  };
}
