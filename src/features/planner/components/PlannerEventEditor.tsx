import { useState, type KeyboardEvent } from "react";
import { AppIcon } from "../../../shared/design/icons/AppIcon";
import type { PlannerEventInput, RrulePreset } from "../types";
import { buildRrule, formatDayHeader, isDay31 } from "../viewModel";
import {
  addMinutes,
  DateRangeFields,
  DURATIONS,
  RepeatRemindFields,
  SingleDayTimeFields,
  TimeRangeFields,
} from "./PlannerEventFields";

interface PlannerEventEditorProps {
  defaultDay: string;
  initialTitle?: string;
  onSave: (event: PlannerEventInput) => void;
  onCancel: () => void;
}

export function PlannerEventEditor({ defaultDay, initialTitle = "", onSave, onCancel }: PlannerEventEditorProps) {
  const [title, setTitle] = useState(initialTitle);
  const [notes, setNotes] = useState("");
  const [allDay, setAllDay] = useState(false);
  const [multiDay, setMultiDay] = useState(false);
  const [startDay, setStartDay] = useState(defaultDay);
  const [endDay, setEndDay] = useState(defaultDay);
  const [startTime, setStartTime] = useState("09:00");
  const [endTime, setEndTime] = useState("10:00");
  const [preset, setPreset] = useState<RrulePreset>("none");
  const [untilDay, setUntilDay] = useState("");
  const [remind, setRemind] = useState<string>("15");

  const handleToggleAllDay = () => {
    const next = !allDay;
    setAllDay(next);
    setRemind(next ? "0" : "15");
  };

  const applyDuration = (mins: number) => {
    setEndTime(addMinutes(startTime, mins));
    if (!multiDay) setEndDay(startDay);
  };

  const handleStartDay = (value: string) => {
    setStartDay(value);
    if (endDay < value) setEndDay(value);
  };

  const submit = () => {
    const cleanTitle = title.trim();
    if (!cleanTitle) return;
    const effectiveEndDay = multiDay || allDay ? (endDay >= startDay ? endDay : startDay) : startDay;
    onSave({
      title: cleanTitle,
      notes: notes.trim(),
      startLocal: allDay ? `${startDay}T00:00` : `${startDay}T${startTime}`,
      endLocal: allDay ? `${effectiveEndDay}T23:59` : `${effectiveEndDay}T${endTime}`,
      allDay,
      rrule: buildRrule(preset),
      untilLocal: preset !== "none" && untilDay ? `${untilDay}T23:59` : null,
      remindMinutes: remind === "none" ? null : Number(remind),
    });
  };

  const onEnterSubmit = (e: KeyboardEvent<HTMLInputElement>) => {
    if (e.key === "Enter" && title.trim()) {
      e.preventDefault();
      submit();
    }
  };

  return (
    <div className="pi-plan-editor-sheet">
      <div className="pi-plan-editor-head">
        <div className="pi-plan-editor-title-wrap">
          <button type="button" className="pi-chip-mini" onClick={onCancel} aria-label="Kembali">
            <AppIcon name="chevron-left" size={14} />
            <span>Kembali</span>
          </button>
          <span className="pi-plan-editor-heading">Event baru</span>
          <span className="pi-caption pi-text-tertiary">{formatDayHeader(startDay)}</span>
        </div>
        <div className="pi-plan-actions">
          <button type="button" className="pi-chip-mini" onClick={onCancel}>Batal</button>
          <button
            type="button"
            className="pi-chip-mini pi-chip-mini-accent"
            disabled={!title.trim()}
            onClick={submit}
          >
            Simpan
          </button>
        </div>
      </div>

      <div className="pi-plan-editor-body">
        <input
          autoFocus
          className="pi-control-input pi-plan-input pi-plan-title-input"
          placeholder="Judul event..."
          aria-label="Judul event"
          value={title}
          onChange={(e) => setTitle(e.target.value)}
          onKeyDown={onEnterSubmit}
        />

        <div className="pi-plan-row-between">
          <div className="pi-plan-toggles">
            <button
              type="button"
              aria-pressed={allDay}
              className={allDay ? "pi-plan-pill-toggle pi-plan-pill-toggle-on" : "pi-plan-pill-toggle"}
              onClick={handleToggleAllDay}
            >
              Sepanjang hari
            </button>
            {!allDay ? (
              <button
                type="button"
                aria-pressed={multiDay}
                className={multiDay ? "pi-plan-pill-toggle pi-plan-pill-toggle-on" : "pi-plan-pill-toggle"}
                onClick={() => setMultiDay((v) => !v)}
              >
                Multi-hari
              </button>
            ) : null}
          </div>
          {!allDay ? (
            <div className="pi-plan-dur-group" aria-label="Durasi cepat">
              {DURATIONS.map((d) => (
                <button key={d.mins} type="button" className="pi-plan-dur-btn" onClick={() => applyDuration(d.mins)}>
                  +{d.label}
                </button>
              ))}
            </div>
          ) : null}
        </div>

        {allDay ? (
          <DateRangeFields startDay={startDay} endDay={endDay} onStartDay={handleStartDay} onEndDay={setEndDay} />
        ) : multiDay ? (
          <>
            <DateRangeFields startDay={startDay} endDay={endDay} onStartDay={handleStartDay} onEndDay={setEndDay} />
            <TimeRangeFields startTime={startTime} endTime={endTime} onStartTime={setStartTime} onEndTime={setEndTime} />
          </>
        ) : (
          <SingleDayTimeFields
            day={startDay}
            startTime={startTime}
            endTime={endTime}
            onDay={handleStartDay}
            onStartTime={setStartTime}
            onEndTime={setEndTime}
          />
        )}

        <RepeatRemindFields
          preset={preset}
          remind={remind}
          untilDay={untilDay}
          onPreset={setPreset}
          onRemind={setRemind}
          onUntilDay={setUntilDay}
        />

        {preset === "monthly" && isDay31(`${startDay}T00:00`) ? (
          <span className="pi-caption pi-text-tertiary">Bulan tanpa tanggal 31 akan dilewati.</span>
        ) : null}

        <input
          className="pi-control-input pi-plan-input"
          placeholder="Catatan singkat (opsional)"
          aria-label="Catatan event"
          value={notes}
          onChange={(e) => setNotes(e.target.value)}
          onKeyDown={onEnterSubmit}
        />
      </div>
    </div>
  );
}
