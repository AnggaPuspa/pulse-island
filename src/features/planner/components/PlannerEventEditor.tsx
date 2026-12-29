import { useState, type KeyboardEvent } from "react";
import type { PlannerEventInput, RrulePreset } from "../types";
import { buildRrule, isDay31 } from "../viewModel";
import {
  addMinutes,
  DateRangeFields,
  DURATIONS,
  RepeatRemindFields,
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

  const handleToggleAllDay = (checked: boolean) => {
    setAllDay(checked);
    setRemind(checked ? "0" : "15");
  };

  const applyDuration = (mins: number) => {
    setEndTime(addMinutes(startTime, mins));
    if (!multiDay) setEndDay(startDay);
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
    <div className="pi-plan-editor">
      <input
        autoFocus
        className="pi-control-input pi-plan-input"
        placeholder="Judul event..."
        aria-label="Judul event"
        value={title}
        onChange={(e) => setTitle(e.target.value)}
        onKeyDown={onEnterSubmit}
      />
      <div className="pi-plan-row-between">
        <div className="pi-plan-toggles">
          <label className="pi-plan-check">
            <input type="checkbox" checked={allDay} onChange={(e) => handleToggleAllDay(e.target.checked)} />
            <span>Sepanjang hari</span>
          </label>
          {!allDay ? (
            <label className="pi-plan-check">
              <input type="checkbox" checked={multiDay} onChange={(e) => setMultiDay(e.target.checked)} />
              <span>Multi-hari</span>
            </label>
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
      {allDay || multiDay ? (
        <DateRangeFields
          startDay={startDay}
          endDay={endDay}
          onStartDay={(value) => {
            setStartDay(value);
            if (endDay < value) setEndDay(value);
          }}
          onEndDay={setEndDay}
        />
      ) : null}
      {!allDay ? (
        <TimeRangeFields
          startTime={startTime}
          endTime={endTime}
          onStartTime={setStartTime}
          onEndTime={setEndTime}
        />
      ) : null}
      <RepeatRemindFields
        preset={preset}
        remind={remind}
        onPreset={setPreset}
        onRemind={setRemind}
      />
      {preset === "monthly" && isDay31(`${startDay}T00:00`) ? (
        <span className="pi-caption pi-text-tertiary">Bulan tanpa tanggal 31 akan dilewati.</span>
      ) : null}
      {preset !== "none" ? (
        <label className="pi-plan-field">
          <span className="pi-caption pi-text-tertiary">Berakhir tanggal (opsional)</span>
          <input
            className="pi-control-input pi-tabular"
            type="date"
            aria-label="Berakhir tanggal"
            value={untilDay}
            onChange={(e) => setUntilDay(e.target.value)}
          />
        </label>
      ) : null}
      <input
        className="pi-control-input pi-plan-input"
        placeholder="Catatan singkat (opsional)"
        aria-label="Catatan event"
        value={notes}
        onChange={(e) => setNotes(e.target.value)}
        onKeyDown={onEnterSubmit}
      />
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
  );
}
