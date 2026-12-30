import type { RrulePreset } from "../types";

export const REMIND_OPTIONS: ReadonlyArray<{ label: string; value: string }> = [
  { label: "Tanpa pengingat", value: "none" },
  { label: "Saat mulai", value: "0" },
  { label: "5 mnt sebelum", value: "5" },
  { label: "10 mnt sebelum", value: "10" },
  { label: "15 mnt sebelum", value: "15" },
  { label: "30 mnt sebelum", value: "30" },
  { label: "1 jam sebelum", value: "60" },
  { label: "1 hari sebelum", value: "1440" },
];

export const DURATIONS: ReadonlyArray<{ label: string; mins: number }> = [
  { label: "30m", mins: 30 },
  { label: "1j", mins: 60 },
  { label: "2j", mins: 120 },
];

export function addMinutes(hhmm: string, delta: number): string {
  const [h, m] = hhmm.split(":").map((v) => Number(v) || 0);
  const total = Math.min(23 * 60 + 59, Math.max(0, h * 60 + m + delta));
  return `${String(Math.floor(total / 60)).padStart(2, "0")}:${String(total % 60).padStart(2, "0")}`;
}

export function SingleDayTimeFields({
  day,
  startTime,
  endTime,
  onDay,
  onStartTime,
  onEndTime,
}: {
  day: string;
  startTime: string;
  endTime: string;
  onDay: (value: string) => void;
  onStartTime: (value: string) => void;
  onEndTime: (value: string) => void;
}) {
  return (
    <div className="pi-plan-grid3">
      <label className="pi-plan-field">
        <span className="pi-caption pi-text-tertiary">Tanggal</span>
        <input className="pi-control-input pi-tabular" type="date" aria-label="Tanggal event" value={day} onChange={(e) => onDay(e.target.value)} />
      </label>
      <label className="pi-plan-field">
        <span className="pi-caption pi-text-tertiary">Mulai</span>
        <input className="pi-control-input pi-tabular" type="time" aria-label="Jam mulai" value={startTime} onChange={(e) => onStartTime(e.target.value)} />
      </label>
      <label className="pi-plan-field">
        <span className="pi-caption pi-text-tertiary">Selesai</span>
        <input className="pi-control-input pi-tabular" type="time" aria-label="Jam selesai" value={endTime} onChange={(e) => onEndTime(e.target.value)} />
      </label>
    </div>
  );
}

export function DateRangeFields({
  startDay,
  endDay,
  onStartDay,
  onEndDay,
}: {
  startDay: string;
  endDay: string;
  onStartDay: (value: string) => void;
  onEndDay: (value: string) => void;
}) {
  return (
    <div className="pi-plan-grid2">
      <label className="pi-plan-field">
        <span className="pi-caption pi-text-tertiary">Dari tanggal</span>
        <input className="pi-control-input pi-tabular" type="date" aria-label="Tanggal mulai" value={startDay} onChange={(e) => onStartDay(e.target.value)} />
      </label>
      <label className="pi-plan-field">
        <span className="pi-caption pi-text-tertiary">Sampai tanggal</span>
        <input className="pi-control-input pi-tabular" type="date" aria-label="Tanggal selesai" value={endDay} min={startDay} onChange={(e) => onEndDay(e.target.value)} />
      </label>
    </div>
  );
}

export function TimeRangeFields({
  startTime,
  endTime,
  onStartTime,
  onEndTime,
}: {
  startTime: string;
  endTime: string;
  onStartTime: (value: string) => void;
  onEndTime: (value: string) => void;
}) {
  return (
    <div className="pi-plan-grid2">
      <label className="pi-plan-field">
        <span className="pi-caption pi-text-tertiary">Mulai</span>
        <input className="pi-control-input pi-tabular" type="time" aria-label="Jam mulai" value={startTime} onChange={(e) => onStartTime(e.target.value)} />
      </label>
      <label className="pi-plan-field">
        <span className="pi-caption pi-text-tertiary">Selesai</span>
        <input className="pi-control-input pi-tabular" type="time" aria-label="Jam selesai" value={endTime} onChange={(e) => onEndTime(e.target.value)} />
      </label>
    </div>
  );
}

export function RepeatRemindFields({
  preset,
  remind,
  untilDay,
  onPreset,
  onRemind,
  onUntilDay,
}: {
  preset: RrulePreset;
  remind: string;
  untilDay: string;
  onPreset: (value: RrulePreset) => void;
  onRemind: (value: string) => void;
  onUntilDay: (value: string) => void;
}) {
  const showUntil = preset !== "none";
  return (
    <div className={showUntil ? "pi-plan-grid3" : "pi-plan-grid2"}>
      <label className="pi-plan-field">
        <span className="pi-caption pi-text-tertiary">Pengulangan</span>
        <select className="pi-control-input" aria-label="Pengulangan" value={preset} onChange={(e) => onPreset(e.target.value as RrulePreset)}>
          <option value="none">Sekali</option>
          <option value="daily">Harian</option>
          <option value="weekdays">Hari kerja (Sen–Jum)</option>
          <option value="weekly">Mingguan</option>
          <option value="monthly">Bulanan</option>
          <option value="yearly">Tahunan</option>
        </select>
      </label>
      <label className="pi-plan-field">
        <span className="pi-caption pi-text-tertiary">Pengingat</span>
        <select className="pi-control-input" aria-label="Pengingat" value={remind} onChange={(e) => onRemind(e.target.value)}>
          {REMIND_OPTIONS.map((opt) => (
            <option key={opt.value} value={opt.value}>{opt.label}</option>
          ))}
        </select>
      </label>
      {showUntil ? (
        <label className="pi-plan-field">
          <span className="pi-caption pi-text-tertiary">Berakhir (opsional)</span>
          <input className="pi-control-input pi-tabular" type="date" aria-label="Berakhir tanggal" value={untilDay} onChange={(e) => onUntilDay(e.target.value)} />
        </label>
      ) : null}
    </div>
  );
}
