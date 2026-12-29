import { useEffect, useRef, useState } from "react";

interface PlannerDailyNoteProps {
  day: string;
  initialNote: string;
  onSave: (day: string, text: string) => void;
}

const SAVE_DELAY_MS = 600;

export function PlannerDailyNote({ day, initialNote, onSave }: PlannerDailyNoteProps) {
  const [text, setText] = useState(initialNote);
  const timerRef = useRef<number | null>(null);

  useEffect(() => {
    setText(initialNote);
  }, [day, initialNote]);

  useEffect(() => () => {
    if (timerRef.current !== null) window.clearTimeout(timerRef.current);
  }, []);

  const handleChange = (next: string) => {
    setText(next);
    if (timerRef.current !== null) window.clearTimeout(timerRef.current);
    timerRef.current = window.setTimeout(() => onSave(day, next), SAVE_DELAY_MS);
  };

  return (
    <textarea
      className="pi-plan-note"
      aria-label="Catatan harian"
      placeholder="Catatan untuk hari ini..."
      value={text}
      onChange={(e) => handleChange(e.target.value)}
    />
  );
}
