import { BodyText } from "../../../shared/design/typography/BodyText";
import { Heading } from "../../../shared/design/typography/Heading";
import type { MonitorPanelMetrics } from "../../settings/logic/settings-types";
import type { MonitorSnapshot, ProcessSort } from "../types";
import {
  BatteryCard,
  CpuCard,
  GpuCard,
  MemoryCard,
  NetworkCard,
  TempsCard,
} from "./MonitorCards";
import { MonitorDisks } from "./MonitorDisks";
import { MonitorProcessList } from "./MonitorProcessList";

interface MonitorTabProps {
  snapshot: MonitorSnapshot;
  panelMetrics: MonitorPanelMetrics;
  processSort: ProcessSort;
  processesOpen: boolean;
  onToggleProcesses: () => void;
  onChangeSort: (sort: ProcessSort) => void;
  onSelectGpu: (luid: string) => void;
}

export function MonitorTab({
  snapshot,
  panelMetrics,
  processSort,
  processesOpen,
  onToggleProcesses,
  onChangeSort,
  onSelectGpu,
}: MonitorTabProps) {
  const anyOn = Object.values(panelMetrics).some(Boolean);
  return (
    <section className="pi-tab pi-mon-tab">
      <div className="pi-tab-header">
        <Heading>System monitor</Heading>
      </div>
      {!anyOn ? (
        <BodyText muted>Semua pembacaan monitor dimatikan di Pengaturan.</BodyText>
      ) : (
        <div className="pi-mon-stack">
          {panelMetrics.cpu ? <CpuCard snapshot={snapshot} /> : null}
          {panelMetrics.gpu ? <GpuCard snapshot={snapshot} onSelectGpu={onSelectGpu} /> : null}
          {panelMetrics.memory ? <MemoryCard snapshot={snapshot} /> : null}
          {panelMetrics.network ? <NetworkCard snapshot={snapshot} /> : null}
          {panelMetrics.battery ? <BatteryCard snapshot={snapshot} /> : null}
          {panelMetrics.temps ? <TempsCard snapshot={snapshot} /> : null}
          {panelMetrics.disks ? <MonitorDisks disks={snapshot.disks} /> : null}
          {panelMetrics.processes ? (
            <MonitorProcessList
              open={processesOpen}
              sort={processSort}
              processes={snapshot.processes}
              onToggleOpen={onToggleProcesses}
              onChangeSort={onChangeSort}
            />
          ) : null}
        </div>
      )}
    </section>
  );
}
