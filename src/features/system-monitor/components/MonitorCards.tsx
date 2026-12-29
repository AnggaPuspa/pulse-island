import { AppIcon } from "../../../shared/design/icons/AppIcon";
import type { MonitorSnapshot } from "../types";
import {
  batteryStatusTone,
  formatBytesGb,
  formatDurationMinutes,
  formatMemoryPair,
  formatPercent,
  formatRate,
} from "../viewModel";
import { MonitorCoreBars } from "./MonitorCoreBars";
import { MonitorSparkline } from "./MonitorSparkline";

export function CpuCard({ snapshot }: { snapshot: MonitorSnapshot }) {
  const cpu = snapshot.cpu;
  return (
    <div className="pi-mon-card">
      <div className="pi-mon-head">
        <span className="pi-mon-label"><AppIcon name="cpu" size={14} /><span>CPU</span></span>
        <span className="pi-mon-value pi-tabular">
          {cpu.state === "ok" ? formatPercent(cpu.value.total) : "—"}
        </span>
      </div>
      {cpu.state === "ok" ? (
        <>
          <MonitorSparkline values={cpu.value.history} max={100} label="Grafik CPU 60 detik" />
          <MonitorCoreBars cores={cpu.value.cores} />
        </>
      ) : (
        <span className="pi-caption pi-text-tertiary">
          {cpu.state === "unavailable" ? cpu.reason : "—"}
        </span>
      )}
    </div>
  );
}

export function GpuCard({ snapshot, onSelectGpu }: { snapshot: MonitorSnapshot; onSelectGpu: (luid: string) => void }) {
  const gpu = snapshot.gpu;
  const cycleAdapter = () => {
    if (gpu.state !== "ok" || gpu.value.adapters.length < 2) return;
    const idx = gpu.value.adapters.findIndex((a) => a.luid === gpu.value.luid);
    const next = gpu.value.adapters[(idx + 1) % gpu.value.adapters.length];
    if (next) onSelectGpu(next.luid);
  };
  return (
    <div className="pi-mon-card">
      <div className="pi-mon-head">
        <span className="pi-mon-label"><span>GPU</span></span>
        <span className="pi-mon-value pi-tabular">
          {gpu.state === "ok" ? formatPercent(gpu.value.usage) : "—"}
        </span>
      </div>
      {gpu.state === "ok" ? (
        <div className="pi-mon-sub">
          <button
            type="button"
            className="pi-mon-gpu-name pi-ellipsis"
            onClick={cycleAdapter}
            title={gpu.value.adapters.length > 1 ? "Klik untuk pindah kartu GPU" : gpu.value.name}
          >
            {gpu.value.name}
          </button>
          {gpu.value.memUsedBytes !== undefined ? (
            <span className="pi-caption pi-text-tertiary pi-tabular">{formatBytesGb(gpu.value.memUsedBytes)}</span>
          ) : null}
        </div>
      ) : (
        <span className="pi-caption pi-text-tertiary">
          {gpu.state === "unavailable" ? gpu.reason : "—"}
        </span>
      )}
    </div>
  );
}

export function MemoryCard({ snapshot }: { snapshot: MonitorSnapshot }) {
  const mem = snapshot.memory;
  const pct = mem.state === "ok" && mem.value.totalBytes > 0
    ? (mem.value.usedBytes / mem.value.totalBytes) * 100
    : 0;
  return (
    <div className="pi-mon-card">
      <div className="pi-mon-head">
        <span className="pi-mon-label"><span>RAM</span></span>
        <span className="pi-caption pi-text-secondary pi-tabular">
          {mem.state === "ok" ? formatMemoryPair(mem.value.usedBytes, mem.value.totalBytes) : "—"}
        </span>
      </div>
      <div className="pi-progress"><span style={{ width: `${Math.min(100, pct)}%` }} /></div>
    </div>
  );
}

export function NetworkCard({ snapshot }: { snapshot: MonitorSnapshot }) {
  const net = snapshot.network;
  return (
    <div className="pi-mon-card">
      <div className="pi-mon-head">
        <span className="pi-mon-label"><span>Jaringan</span></span>
        <span className="pi-caption pi-text-secondary pi-tabular">
          {net.state === "ok" ? `↓ ${formatRate(net.value.downBps, true)} · ↑ ${formatRate(net.value.upBps, true)}` : "—"}
        </span>
      </div>
      {net.state === "ok" ? (
        <MonitorSparkline values={net.value.downHistory} label="Grafik kecepatan download 60 detik" />
      ) : (
        <span className="pi-caption pi-text-tertiary">
          {net.state === "unavailable" ? net.reason : "—"}
        </span>
      )}
    </div>
  );
}

export function BatteryCard({ snapshot }: { snapshot: MonitorSnapshot }) {
  const bat = snapshot.battery;
  if (bat.state === "off") return null;
  if (bat.state === "unavailable") {
    return (
      <div className="pi-mon-card">
        <span className="pi-caption pi-text-tertiary">{bat.reason}</span>
      </div>
    );
  }
  const tone = batteryStatusTone(bat.value);
  const cls = tone === "error" ? "pi-color-error" : tone === "warning" ? "pi-color-warning" : "";
  const remain = formatDurationMinutes(bat.value.minutesLeft);
  return (
    <div className="pi-mon-card">
      <div className="pi-mon-head">
        <span className="pi-mon-label">
          <AppIcon name={bat.value.charging ? "battery-charging" : "battery"} size={14} className={cls} />
          <span>Baterai</span>
        </span>
        <span className={`pi-mon-value pi-tabular ${cls}`}>
          {bat.value.percent}% {bat.value.charging ? "(Dicas)" : remain ? `(${remain})` : ""}
        </span>
      </div>
    </div>
  );
}

export function TempsCard({ snapshot }: { snapshot: MonitorSnapshot }) {
  const t = snapshot.temps;
  return (
    <div className="pi-mon-card">
      <div className="pi-mon-head">
        <span className="pi-mon-label"><AppIcon name="thermometer" size={14} /><span>Suhu</span></span>
        <span className="pi-caption pi-text-secondary pi-tabular">
          {t.state === "ok"
            ? `CPU ${t.value.cpuC !== undefined ? `${Math.round(t.value.cpuC)}°C` : "—"} · GPU ${t.value.gpuC !== undefined ? `${Math.round(t.value.gpuC)}°C` : "—"}`
            : t.state === "unavailable" ? t.reason : "—"}
        </span>
      </div>
    </div>
  );
}
