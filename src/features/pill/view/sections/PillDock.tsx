import { useEffect, useRef, useState, type KeyboardEvent } from "react";
import { AppIcon, type AppIconName } from "../../../../shared/design/icons/AppIcon";
import type { PanelTab } from "../../logic/pill-types";

const TOOLTIP_DELAY_MS = 500;

const DOCK_TABS: ReadonlyArray<{ id: PanelTab; label: string; icon: AppIconName }> = [
  { id: "home", label: "Beranda", icon: "house" },
  { id: "ai", label: "AI", icon: "bot" },
  { id: "usage", label: "Penggunaan AI", icon: "bar-chart-2" },
  { id: "music", label: "Musik", icon: "music" },
  { id: "notes", label: "Catatan", icon: "notebook-pen" },
  { id: "clipboard", label: "Clipboard", icon: "clipboard" },
  { id: "timer", label: "Timer", icon: "timer" },
  { id: "shelf", label: "Shelf", icon: "archive" },
  { id: "notices", label: "Notifikasi", icon: "bell" },
  { id: "planner", label: "Planner", icon: "calendar" },
  { id: "monitor", label: "Monitor", icon: "activity" },
  { id: "settings", label: "Pengaturan", icon: "settings" },
];

interface PillDockProps {
  tab: PanelTab;
  enabled: Partial<Record<PanelTab, boolean>>;
  onSelect: (tab: PanelTab) => void;
}

export function PillDock({ tab, enabled, onSelect }: PillDockProps) {
  const visible = DOCK_TABS.filter((item) => enabled[item.id] !== false);
  const refs = useRef<Array<HTMLButtonElement | null>>([]);
  const timerRef = useRef<number | null>(null);
  const [hoveredId, setHoveredId] = useState<PanelTab | null>(null);

  useEffect(() => () => {
    if (timerRef.current) window.clearTimeout(timerRef.current);
  }, []);

  const showTip = (id: PanelTab) => {
    if (timerRef.current) window.clearTimeout(timerRef.current);
    timerRef.current = window.setTimeout(() => setHoveredId(id), TOOLTIP_DELAY_MS);
  };

  const hideTip = () => {
    if (timerRef.current) window.clearTimeout(timerRef.current);
    setHoveredId(null);
  };

  const onKeyDown = (event: KeyboardEvent<HTMLButtonElement>, index: number) => {
    const nextIndex = resolveDockArrow(event.key, index, visible.length);
    if (nextIndex === null) return;
    event.preventDefault();
    const target = visible[nextIndex];
    refs.current[nextIndex]?.focus();
    onSelect(target.id);
  };

  return (
    <nav className="pi-dock" role="tablist" aria-label="Menu panel">
      {visible.map((item, index) => {
        const active = item.id === tab;
        return (
          <div
            key={item.id}
            className="pi-dock-slot"
            onPointerEnter={() => showTip(item.id)}
            onPointerLeave={hideTip}
          >
            {hoveredId === item.id ? (
              <span className="pi-dock-tooltip" role="tooltip">
                {item.label}
              </span>
            ) : null}
            <button
              ref={(el) => {
                refs.current[index] = el;
              }}
              type="button"
              role="tab"
              aria-selected={active}
              aria-label={item.label}
              tabIndex={active ? 0 : -1}
              className={active ? "pi-dock-btn pi-dock-btn-active" : "pi-dock-btn"}
              onClick={() => onSelect(item.id)}
              onKeyDown={(event) => onKeyDown(event, index)}
            >
              <AppIcon name={item.icon} size={16} />
            </button>
          </div>
        );
      })}
    </nav>
  );
}

function resolveDockArrow(key: string, index: number, total: number): number | null {
  if (total === 0) return null;
  if (key === "ArrowRight") return (index + 1) % total;
  if (key === "ArrowLeft") return (index - 1 + total) % total;
  if (key === "Home") return 0;
  if (key === "End") return total - 1;
  return null;
}
