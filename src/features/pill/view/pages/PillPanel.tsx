import type { ReactNode } from "react";
import type { PanelTab } from "../../logic/pill-types";
import { PillDock } from "../sections/PillDock";

interface PillPanelProps {
  tab: PanelTab;
  enabled: Partial<Record<PanelTab, boolean>>;
  onSelectTab: (tab: PanelTab) => void;
  children: ReactNode;
}

export function PillPanel({ tab, enabled, onSelectTab, children }: PillPanelProps) {
  return (
    <div className="pi-panel">
      <div className="pi-panel-body">{children}</div>
      <PillDock tab={tab} enabled={enabled} onSelect={onSelectTab} />
    </div>
  );
}
