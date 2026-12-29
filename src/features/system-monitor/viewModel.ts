import type { AppSettings } from "../settings/logic/settings-types";
import type { BatteryReading, MonitorNeeds, MonitorSnapshot, MonitorView } from "./types";

const BYTES_KB = 1024;
const BYTES_MB = BYTES_KB * 1024;
const BYTES_GB = BYTES_MB * 1024;

export function emptyNeeds(): MonitorNeeds {
  return {
    cpu: false,
    memory: false,
    gpu: false,
    network: false,
    disks: false,
    battery: false,
    temps: false,
    processes: false,
  };
}

export function computeMonitorNeeds(
  view: MonitorView,
  settings: AppSettings,
  processesOpen: boolean,
): MonitorNeeds {
  if (!settings.modules.monitor || view === "none") return emptyNeeds();
  if (view === "panel") {
    const p = settings.monitor.panel;
    return {
      cpu: p.cpu,
      memory: p.memory,
      gpu: p.gpu,
      network: p.network,
      disks: p.disks,
      battery: p.battery,
      temps: p.temps,
      processes: p.processes && processesOpen,
    };
  }
  const c = settings.monitor.collapsed;
  return {
    cpu: c.cpu,
    memory: c.memory,
    gpu: c.gpu,
    network: c.down || c.up,
    disks: false,
    battery: c.battery,
    temps: false,
    processes: false,
  };
}

export function formatPercent(value: number | undefined): string {
  if (value === undefined || !Number.isFinite(value)) return "—";
  return `${Math.round(Math.max(0, Math.min(100, value)))}%`;
}

export function formatBytesGb(bytes: number): string {
  if (!Number.isFinite(bytes) || bytes < 0) return "—";
  return `${(bytes / BYTES_GB).toFixed(1)} GB`;
}

export function formatMemoryPair(used: number, total: number): string {
  if (!total) return "—";
  return `${(used / BYTES_GB).toFixed(1)} / ${(total / BYTES_GB).toFixed(0)} GB`;
}

export function formatRate(bps: number, compact = false): string {
  if (!Number.isFinite(bps) || bps < 0) return "—";
  if (bps < BYTES_KB) return compact ? `${Math.round(bps)}B` : `${Math.round(bps)} B/s`;
  if (bps < BYTES_MB) {
    const kb = bps / BYTES_KB;
    return compact ? `${kb >= 10 ? Math.round(kb) : kb.toFixed(1)}K` : `${kb.toFixed(0)} KB/s`;
  }
  const mb = bps / BYTES_MB;
  return compact ? `${mb >= 10 ? Math.round(mb) : mb.toFixed(1)}M` : `${mb.toFixed(1)} MB/s`;
}

export function formatDurationMinutes(minutes: number | undefined): string {
  if (minutes === undefined || minutes <= 0) return "";
  const h = Math.floor(minutes / 60);
  const m = minutes % 60;
  return h > 0 ? `${h}j ${m}m` : `${m}m`;
}

export function batteryStatusTone(battery: BatteryReading): "normal" | "warning" | "error" {
  if (battery.charging) return "normal";
  if (battery.percent < 15) return "error";
  if (battery.percent < 25) return "warning";
  return "normal";
}

export function formatCompactMonitor(
  snapshot: MonitorSnapshot,
  settings: AppSettings,
): { label: string; status: "normal" | "warning" | "error" } | null {
  if (!settings.modules.monitor) return null;
  const c = settings.monitor.collapsed;
  const parts: string[] = [];
  let status: "normal" | "warning" | "error" = "normal";

  if (c.cpu && snapshot.cpu.state === "ok") {
    parts.push(`CPU ${Math.round(snapshot.cpu.value.total)}%`);
  }
  if (c.memory && snapshot.memory.state === "ok" && snapshot.memory.value.totalBytes > 0) {
    const pct = (snapshot.memory.value.usedBytes / snapshot.memory.value.totalBytes) * 100;
    parts.push(`RAM ${Math.round(pct)}%`);
  }
  if (c.gpu && snapshot.gpu.state === "ok") {
    parts.push(`GPU ${Math.round(snapshot.gpu.value.usage)}%`);
  }
  if (c.down && snapshot.network.state === "ok") {
    parts.push(`↓ ${formatRate(snapshot.network.value.downBps, true)}`);
  }
  if (c.up && snapshot.network.state === "ok") {
    parts.push(`↑ ${formatRate(snapshot.network.value.upBps, true)}`);
  }
  if (c.battery && snapshot.battery.state === "ok") {
    parts.push(`${snapshot.battery.value.percent}%${snapshot.battery.value.charging ? "+" : ""}`);
    status = batteryStatusTone(snapshot.battery.value);
  }
  if (parts.length === 0) return null;
  return { label: parts.slice(0, 2).join(" · "), status };
}
