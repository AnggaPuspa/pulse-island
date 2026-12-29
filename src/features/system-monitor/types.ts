export type Reading<T> =
  | { state: "ok"; value: T }
  | { state: "unavailable"; reason: string }
  | { state: "off" };

export type MonitorView = "none" | "collapsed" | "panel";
export type ProcessSort = "cpu" | "memory" | "gpu";

export interface MonitorNeeds {
  cpu: boolean;
  memory: boolean;
  gpu: boolean;
  network: boolean;
  disks: boolean;
  battery: boolean;
  temps: boolean;
  processes: boolean;
}

export interface CpuReading {
  total: number;
  cores: number[];
  history: number[];
}

export interface MemoryReading {
  usedBytes: number;
  totalBytes: number;
}

export interface GpuAdapterInfo {
  luid: string;
  name: string;
  discrete: boolean;
}

export interface GpuReading {
  name: string;
  luid: string;
  usage: number;
  memUsedBytes?: number;
  adapters: GpuAdapterInfo[];
}

export interface NetworkReading {
  downBps: number;
  upBps: number;
  downHistory: number[];
  upHistory: number[];
}

export interface DiskReading {
  id: string;
  letters: string[];
  readBps: number;
  writeBps: number;
  activePct: number;
  usedBytes: number;
  totalBytes: number;
  tempC?: number;
}

export interface BatteryReading {
  percent: number;
  charging: boolean;
  minutesLeft?: number;
}

export interface TempsReading {
  cpuC?: number;
  gpuC?: number;
}

export interface ProcessAppEntry {
  app: string;
  pids: number[];
  cpu: number;
  memBytes: number;
  gpu?: number;
}

export interface MonitorSnapshot {
  at: number;
  cpu: Reading<CpuReading>;
  memory: Reading<MemoryReading>;
  gpu: Reading<GpuReading>;
  network: Reading<NetworkReading>;
  disks: Reading<VecDiskReading>;
  battery: Reading<BatteryReading>;
  temps: Reading<TempsReading>;
  processes: Reading<ProcessAppEntry[]>;
}

type VecDiskReading = DiskReading[];

export function emptyMonitorSnapshot(): MonitorSnapshot {
  return {
    at: 0,
    cpu: { state: "off" },
    memory: { state: "off" },
    gpu: { state: "off" },
    network: { state: "off" },
    disks: { state: "off" },
    battery: { state: "off" },
    temps: { state: "off" },
    processes: { state: "off" },
  };
}
