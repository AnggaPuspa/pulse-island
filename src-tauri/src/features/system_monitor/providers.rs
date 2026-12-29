use super::battery::read_battery;
use super::cpu::CpuProvider;
use super::disks::DisksProvider;
use super::gpu::GpuProvider;
use super::memory::read_memory;
use super::model::{MonitorNeeds, MonitorSnapshot, ProcessSort, Reading};
use super::network::NetworkProvider;
use super::processes::ProcessProvider;
use super::temps::TempsProvider;
use std::collections::HashMap;
use std::time::{SystemTime, UNIX_EPOCH};

pub(super) struct Providers {
    cpu: CpuProvider,
    gpu: GpuProvider,
    network: NetworkProvider,
    disks: DisksProvider,
    temps: TempsProvider,
    processes: ProcessProvider,
}

impl Providers {
    pub(super) fn new() -> Self {
        Self {
            cpu: CpuProvider::new(),
            gpu: GpuProvider::new(),
            network: NetworkProvider::new(),
            disks: DisksProvider::new(),
            temps: TempsProvider::new(),
            processes: ProcessProvider::new(),
        }
    }

    pub(super) fn release_unused(&mut self, needs: MonitorNeeds) {
        if !needs.cpu { self.cpu.release(); }
        if !needs.gpu && !needs.processes { self.gpu.release(); }
        if !needs.network { self.network.release(); }
        if !needs.disks { self.disks.release(); }
        if !needs.temps { self.temps.release(); }
        if !needs.processes { self.processes.release(); }
    }

    pub(super) fn reset_baselines(&mut self) {
        self.cpu.reset_baseline();
        self.gpu.reset_baseline();
        self.network.reset_baseline();
        self.disks.reset_baseline();
    }

    pub(super) fn sample(&mut self, needs: MonitorNeeds, gpu_luid: &str, sort: ProcessSort) -> MonitorSnapshot {
        let cpu = if needs.cpu { self.cpu.read() } else { Reading::off() };
        let memory = if needs.memory { read_memory() } else { Reading::off() };
        let (gpu, pid_gpu) = if needs.gpu || needs.processes {
            let (g, p) = self.gpu.read(gpu_luid);
            (if needs.gpu { g } else { Reading::off() }, p)
        } else {
            (Reading::off(), HashMap::new())
        };
        let network = if needs.network { self.network.read() } else { Reading::off() };
        let (temps, ssd_temps) = if needs.temps {
            let active_luid = gpu.as_ok().map(|g| g.luid.as_str());
            let indices = self.disks.disk_indices();
            self.temps.read(active_luid, &indices)
        } else {
            (Reading::off(), HashMap::new())
        };
        let disks = if needs.disks { self.disks.read(&ssd_temps) } else { Reading::off() };
        let battery = if needs.battery { read_battery() } else { Reading::off() };
        let processes = if needs.processes {
            self.processes.read(&pid_gpu, sort)
        } else {
            Reading::off()
        };
        MonitorSnapshot {
            at: now_ms(),
            cpu, memory, gpu, network, disks, battery, temps, processes,
        }
    }
}

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}
