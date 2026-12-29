import { useState, type Dispatch, type SetStateAction } from "react";
import { AppIcon } from "../../../../shared/design/icons/AppIcon";
import { Heading } from "../../../../shared/design/typography/Heading";
import {
  PRESET_BREAK_10_MS,
  PRESET_BREAK_5_MS,
  PRESET_FOCUS_25_MS,
  PRESET_FOCUS_50_MS,
  formatCountdown,
  pauseTimer,
  resetTimer,
  resumeTimer,
  startTimer,
  type TimerState,
} from "../../logic/timer-engine";

type PresetId = "25/5" | "50/10" | "custom";

interface TimerTabProps {
  timer: TimerState;
  onChange: Dispatch<SetStateAction<TimerState>>;
}

export function TimerTab({ timer, onChange }: TimerTabProps) {
  const [preset, setPreset] = useState<PresetId>("25/5");
  const [customMinutes, setCustomMinutes] = useState(25);

  const startSelected = () => {
    const now = Date.now();
    if (preset === "50/10") {
      onChange((current) => startTimer(current, now, PRESET_FOCUS_50_MS, "Fokus 50", PRESET_BREAK_10_MS));
      return;
    }
    if (preset === "custom") {
      const durationMs = Math.max(1, customMinutes) * 60 * 1000;
      onChange((current) => startTimer(current, now, durationMs, "Custom", PRESET_BREAK_5_MS));
      return;
    }
    onChange((current) => startTimer(current, now, PRESET_FOCUS_25_MS, "Fokus 25", PRESET_BREAK_5_MS));
  };

  const primaryAction = () => {
    if (timer.phase === "running") {
      onChange((current) => pauseTimer(current, Date.now()));
      return;
    }
    if (timer.phase === "paused") {
      onChange((current) => resumeTimer(current, Date.now()));
      return;
    }
    startSelected();
  };

  const primaryLabel =
    timer.phase === "running" ? "Jeda" : timer.phase === "paused" ? "Lanjut" : "Mulai";

  return (
    <section className="pi-tab pi-timer-tab">
      <div className="pi-tab-header">
        <Heading>Timer fokus</Heading>
      </div>
      <div className="pi-timer-display pi-tabular">{formatCountdown(timer.remainingMs)}</div>
      <div className="pi-row pi-row-center">
        <PresetChip active={preset === "25/5"} label="25/5" onClick={() => setPreset("25/5")} />
        <PresetChip active={preset === "50/10"} label="50/10" onClick={() => setPreset("50/10")} />
        <PresetChip active={preset === "custom"} label="Custom" onClick={() => setPreset("custom")} />
      </div>
      {preset === "custom" ? (
        <div className="pi-row pi-row-center">
          <input
            type="number"
            min={1}
            className="pi-input-compact pi-tabular"
            value={customMinutes}
            aria-label="Durasi custom dalam menit"
            onChange={(event) => setCustomMinutes(Number(event.target.value))}
          />
          <span className="pi-caption pi-text-muted">menit</span>
        </div>
      ) : null}
      {timer.phase === "finished" ? (
        <div className="pi-row pi-row-center">
          <button
            type="button"
            className="pi-btn pi-btn-primary"
            onClick={() => onChange((current) => startTimer(current, Date.now(), current.breakMs, "Istirahat"))}
          >
            Istirahat {Math.round(timer.breakMs / 60000)} menit
          </button>
          <button
            type="button"
            className="pi-btn"
            onClick={() => onChange((current) => startTimer(current, Date.now(), current.durationMs, current.label))}
          >
            Lanjut
          </button>
        </div>
      ) : (
        <div className="pi-row pi-row-center">
          <button type="button" className="pi-btn pi-btn-primary" onClick={primaryAction}>
            {primaryLabel}
          </button>
          <button type="button" className="pi-btn" onClick={() => onChange(resetTimer)}>
            <AppIcon name="rotate-ccw" size={14} />
            <span>Reset</span>
          </button>
        </div>
      )}
    </section>
  );
}

function PresetChip({
  label,
  active,
  onClick,
}: {
  label: string;
  active: boolean;
  onClick: () => void;
}) {
  return (
    <button
      type="button"
      className={active ? "pi-chip pi-chip-active" : "pi-chip"}
      onClick={onClick}
    >
      {label}
    </button>
  );
}
