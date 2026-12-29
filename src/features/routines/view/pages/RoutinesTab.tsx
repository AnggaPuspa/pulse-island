import { BodyText } from "../../../../shared/design/typography/BodyText";
import { Heading } from "../../../../shared/design/typography/Heading";
import type { RoutineItem } from "../../logic/routine-types";

interface RoutinesTabProps {
  items: RoutineItem[];
  offline: boolean;
  onComplete: (item: RoutineItem) => void;
  onSnooze: (item: RoutineItem) => void;
}

export function RoutinesTab({ items, offline, onComplete, onSnooze }: RoutinesTabProps) {
  return (
    <section className="pi-tab">
      <Heading>Routine dan to-do</Heading>
      {offline ? <BodyText muted>Menampilkan daftar terakhir. Layanan sedang offline.</BodyText> : null}
      <ul className="pi-list">
        {items.map((item) => (
          <li key={`${item.kind}-${item.id}`}>
            {item.title}
            <button type="button" className="pi-btn" onClick={() => onComplete(item)}>
              Selesai
            </button>
            <button type="button" className="pi-btn" onClick={() => onSnooze(item)}>
              Snooze
            </button>
          </li>
        ))}
      </ul>
    </section>
  );
}
