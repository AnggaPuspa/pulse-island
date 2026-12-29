import { useState } from "react";
import type { PlannerEventInput, RrulePreset } from "../types";
import { buildRrule, isDay31 } from "../viewModel";

interface PlannerEventEditorProps {
  defaultDay: string;
  onSave: (event: PlannerEventInput) => void;
  onCancel: () => void;
}

const REMIND_OPTIONS: ReadonlyArray<{ label: string; value: string }> = [
  { label: "Tanpa pengingat", value: "none" },
  { label: "Saat mulai", value: "0" },
  { label: "5 mnt sebelum", value: "5" },
  { label: "10 mnt sebelum", value: "10" },
  { label: "15 mnt sebelum", value: "15" },
  { label: "30 mnt sebelum", value: "30" },
  { label: "1 jam sebelum", value: "60" },
  { label: "1 hari sebelum", value: "1440" },
];

export function PlannerEventEditor({ defaultDay, onSave, onCancel }: PlannerEventEditorProps) {
  const [title, setTitle] = useState("");
  const [notes, setNotes] = useState("");
  const [allDay, setAllDay] = useState(false);
  const [startLocal, setStartLocal] = useState(`${defaultDay}T09:00`);
  const [endLocal, setEndLocal] = useState(`${defaultDay}T10:00`);
  const [preset, setPreset] = useState<RrulePreset>("none");
  const [untilDay, setUntilDay] = useState("");
  const [remind, setRemind] = useState<string>("15");

  const handleToggleAllDay = (checked: boolean) => {
    setAllDay(checked);
    const day = startLocal.split("T")[0] || defaultDay;
    if (checked) {
      setStartLocal(`${day}T00:00`);
      setEndLocal(`${day}T23:59`);
      setRemind("0");
    } else {
      setStartLocal(`${day}T09:00`);
      setEndLocal(`${day}T10:00`);
      setRemind("15");
    }
  };

  const submit = () => {
    if (!title.trim()) return;
    onSave({
      title: title.trim(),
      notes: notes.trim(),
      startLocal: allDay ? `${startLocal.split("T")[0]}T00:00` : startLocal,
      endLocal: allDay ? `${endLocal.split("T")[0]}T23:59` : endLocal,
      allDay,
      rrule: buildRrule(preset),
      untilLocal: preset !== "none" && untilDay ? `${untilDay}T23:59` : null,
      remindMinutes: remind === "none" ? null : Number(remind),
    });
  };

  return (
    <div className="pi-plan-editor">
      <input
        className="pi-control-input pi-plan-input"
        placeholder="Judul event"
        aria-label="Judul event"
        value={title}
        onChange={(e) => setTitle(e.target.value)}
      />
      <label className="pi-plan-check">
        <input type="checkbox" checked={allDay} onChange={(e) => handleToggleAllDay(e.target.checked)} />
        <span>Sepanjang hari</span>
      </label>
      <label className="pi-plan-field">
        <span className="pi-caption pi-text-tertiary">Mulai</span>
        <input
          className="pi-control-input pi-tabular"
          type={allDay ? "date" : "datetime-local"}
          aria-label="Waktu mulai"
          value={allDay ? startLocal.split("T")[0] : startLocal}
          onChange={(e) => setStartLocal(allDay ? `${e.target.value}T00:00` : e.target.value)}
        />
      </label>
      <label className="pi-plan-field">
        <span className="pi-caption pi-text-tertiary">Selesai</span>
        <input
          className="pi-control-input pi-tabular"
          type={allDay ? "date" : "datetime-local"}
          aria-label="Waktu selesai"
          value={allDay ? endLocal.split("T")[0] : endLocal}
          onChange={(e) => setEndLocal(allDay ? `${e.target.value}T23:59` : e.target.value)}
        />
      </label>
      <div className="pi-plan-grid2">
        <select
          className="pi-control-input"
          aria-label="Pengulangan"
          value={preset}
          onChange={(e) => setPreset(e.target.value as RrulePreset)}
        >
          <option value="none">Tidak berulang</option>
          <option value="daily">Harian</option>
          <option value="weekdays">Hari kerja</option>
          <option value="weekly">Mingguan</option>
          <option value="monthly">Bulanan</option>
          <option value="yearly">Tahunan</option>
        </select>
        <select
          className="pi-control-input"
          aria-label="Pengingat"
          value={remind}
          onChange={(e) => setRemind(e.target.value)}
        >
          {REMIND_OPTIONS.map((opt) => (
            <option key={opt.value} value={opt.value}>{opt.label}</option>
          ))}
        </select>
      </div>
      {preset === "monthly" && isDay31(startLocal) ? (
        <span className="pi-caption pi-text-tertiary">Bulan tanpa tanggal 31 akan dilewati.</span>
      ) : null}
      {preset !== "none" ? (
        <input
          className="pi-control-input pi-tabular"
          type="date"
          aria-label="Berakhir tanggal"
          placeholder="Berakhir"
          value={untilDay}
          onChange={(e) => setUntilDay(e.target.value)}
        />
      ) : null}
      <input
        className="pi-control-input pi-plan-input"
        placeholder="Catatan (opsional)"
        aria-label="Catatan event"
        value={notes}
        onChange={(e) => setNotes(e.target.value)}
      />
      <div className="pi-plan-actions">
        <button type="button" className="pi-chip-mini" onClick={onCancel}>Batal</button>
        <button type="button" className="pi-chip-mini pi-chip-mini-accent" onClick={submit}>Simpan</button>
      </div>
    </div>
  );
}
