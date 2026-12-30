import { useState, type Dispatch, type SetStateAction } from "react";
import { AppIcon } from "../../../../shared/design/icons/AppIcon";
import { Heading } from "../../../../shared/design/typography/Heading";
import {
  PRESET_BREAK_10_MS,
  PRESET_BREAK_3_MS,
  PRESET_BREAK_5_MS,
  PRESET_FOCUS_15_MS,
  PRESET_FOCUS_25_MS,
  PRESET_FOCUS_50_MS,
  extendTimer,
  formatCountdown,
  formatFinishEta,
  pauseTimer,
  previewTimer,
  resetTimer,
  resumeTimer,
  startTimer,
  timerProgress,
  type TimerState,
} from "../../logic/timer-engine";

type PresetId = "15/3" | "25/5" | "50/10" | "custom";

const RING_RADIUS = 72;
const RING_CIRCUMFERENCE = 2 * Math.PI * RING_RADIUS;

const PRESETS: ReadonlyArray<{
  id: PresetId;
  title: string;
  sub: string;
  focusMs?: number;
  breakMs: number;
  label: string;
}> = [
  { id: "15/3", title: "15m", sub: "3m rehat", focusMs: PRESET_FOCUS_15_MS, breakMs: PRESET_BREAK_3_MS, label: "Fokus 15" },
  { id: "25/5", title: "25m", sub: "5m rehat", focusMs: PRESET_FOCUS_25_MS, breakMs: PRESET_BREAK_5_MS, label: "Fokus 25" },
  { id: "50/10", title: "50m", sub: "10m rehat", focusMs: PRESET_FOCUS_50_MS, breakMs: PRESET_BREAK_10_MS, label: "Fokus 50" },
  { id: "custom", title: "Custom", sub: "Atur mnt", breakMs: PRESET_BREAK_5_MS, label: "Custom" },
];

interface TimerTabProps {
  timer: TimerState;
  onChange: Dispatch<SetStateAction<TimerState>>;
}

export function TimerTab({ timer, onChange }: TimerTabProps) {
  const [preset, setPreset] = useState<PresetId>("25/5");
  const [customMinutes, setCustomMinutes] = useState(25);
  const progress = timerProgress(timer);
  const dashOffset = RING_CIRCUMFERENCE * (1 - progress);
  const isBreak = timer.label.toLowerCase().includes("istirahat");

  const resolvePreset = (id: PresetId) => {
    const item = PRESETS.find((p) => p.id === id) ?? PRESETS[1];
    const dur = id === "custom" ? Math.max(1, customMinutes) * 60_000 : (item.focusMs ?? PRESET_FOCUS_25_MS);
    return { item, dur };
  };

  const selectPreset = (id: PresetId) => {
    setPreset(id);
    if (timer.phase !== "idle") return;
    const { item, dur } = resolvePreset(id);
    onChange(previewTimer(dur, item.label, item.breakMs));
  };

  const applyCustomMinutes = (next: number) => {
    const safe = Math.min(180, Math.max(1, Math.round(next) || 1));
    setCustomMinutes(safe);
    if (timer.phase === "idle" && preset === "custom") {
      onChange(previewTimer(safe * 60_000, "Custom", PRESET_BREAK_5_MS));
    }
  };

  const primaryAction = () => {
    if (timer.phase === "running") onChange((current) => pauseTimer(current, Date.now()));
    else if (timer.phase === "paused") onChange((current) => resumeTimer(current, Date.now()));
    else {
      const { item, dur } = resolvePreset(preset);
      onChange((current) => startTimer(current, Date.now(), dur, item.label, item.breakMs));
    }
  };

  const handleReset = () => {
    const { item, dur } = resolvePreset(preset);
    onChange(preset === "25/5" ? resetTimer : previewTimer(dur, item.label, item.breakMs));
  };

  const phaseTag = timer.phase === "finished" ? "SELESAI" : timer.phase === "paused" ? "DIJEDA" : isBreak ? "ISTIRAHAT" : "FOKUS";
  const statusLabel = timer.phase === "running" ? "Berjalan" : timer.phase === "paused" ? "Dijeda" : timer.phase === "finished" ? "Selesai" : "Siap";
  const etaText = timer.phase === "running"
    ? `Selesai ${formatFinishEta(Date.now(), timer.remainingMs)}`
    : timer.phase === "paused"
      ? "Dijeda"
      : timer.phase === "finished"
        ? "Waktunya rehat"
        : `Istirahat ${Math.round(timer.breakMs / 60_000)} mnt`;
  const primaryLabel = timer.phase === "running" ? "Jeda" : timer.phase === "paused" ? "Lanjut" : "Mulai";

  return (
    <section className="pi-timer-layout">
      <div className="pi-timer-dial-col">
        <div className="pi-timer-ring-wrap">
          <svg className="pi-timer-ring" viewBox="0 0 168 168" aria-hidden="true">
            <circle className="pi-timer-ring-track" cx="84" cy="84" r={RING_RADIUS} />
            <circle className="pi-timer-ring-fill" cx="84" cy="84" r={RING_RADIUS} strokeDasharray={RING_CIRCUMFERENCE} strokeDashoffset={dashOffset} />
          </svg>
          <div className="pi-timer-ring-center">
            <span className="pi-timer-phase">{phaseTag}</span>
            <span className="pi-timer-digits pi-tabular">{formatCountdown(timer.remainingMs)}</span>
            <span className="pi-timer-eta pi-tabular">
              {timer.phase === "running" ? <AppIcon name="clock" size={14} className="pi-timer-eta-icon" /> : null}
              <span>{etaText}</span>
            </span>
          </div>
        </div>
      </div>

      <div className="pi-timer-ctrl-col">
        <div className="pi-tab-header">
          <Heading>Timer fokus</Heading>
          <span className={timer.phase === "running" ? "pi-timer-badge pi-timer-badge-live" : "pi-timer-badge"}>
            {statusLabel}
          </span>
        </div>

        <div className="pi-timer-presets" role="group" aria-label="Preset durasi">
          {PRESETS.map((item) => (
            <button
              key={item.id}
              type="button"
              aria-pressed={preset === item.id}
              className={preset === item.id ? "pi-timer-preset pi-timer-preset-active" : "pi-timer-preset"}
              onClick={() => selectPreset(item.id)}
            >
              <span className="pi-timer-preset-title pi-tabular">{item.title}</span>
              <span className="pi-timer-preset-sub">{item.sub}</span>
            </button>
          ))}
        </div>

        {preset === "custom" && timer.phase === "idle" ? (
          <div className="pi-timer-custom-row">
            <button type="button" className="pi-chip-mini" onClick={() => applyCustomMinutes(customMinutes - 5)}>-5</button>
            <input type="number" min={1} max={180} className="pi-control-input pi-input-num pi-tabular" value={customMinutes} aria-label="Durasi custom dalam menit" onChange={(event) => applyCustomMinutes(Number(event.target.value))} />
            <span className="pi-caption pi-text-tertiary">menit</span>
            <button type="button" className="pi-chip-mini" onClick={() => applyCustomMinutes(customMinutes + 5)}>+5</button>
          </div>
        ) : null}

        <div className="pi-timer-actions">
          {timer.phase === "finished" ? (
            <>
              <button
                type="button"
                className="pi-btn pi-btn-primary pi-timer-primary-btn"
                onClick={() => onChange((current) => startTimer(current, Date.now(), current.breakMs, "Istirahat"))}
              >
                <AppIcon name="play" size={14} />
                <span>Istirahat {Math.round(timer.breakMs / 60_000)} mnt</span>
              </button>
              <button
                type="button"
                className="pi-btn"
                onClick={() => onChange((current) => startTimer(current, Date.now(), current.durationMs, current.label))}
              >
                <AppIcon name="rotate-ccw" size={14} />
                <span>Ulangi</span>
              </button>
            </>
          ) : (
            <>
              <button type="button" className="pi-btn pi-btn-primary pi-timer-primary-btn" onClick={primaryAction}>
                <AppIcon name={timer.phase === "running" ? "pause" : "play"} size={14} />
                <span>{primaryLabel}</span>
              </button>
              {timer.phase === "running" || timer.phase === "paused" ? (
                <button type="button" className="pi-btn pi-tabular" onClick={() => onChange((c) => extendTimer(c, 5 * 60_000))}>
                  +5m
                </button>
              ) : null}
              <button type="button" className="pi-btn" onClick={handleReset} aria-label="Reset timer">
                <AppIcon name="rotate-ccw" size={14} />
                <span>Reset</span>
              </button>
            </>
          )}
        </div>
      </div>
    </section>
  );
}
