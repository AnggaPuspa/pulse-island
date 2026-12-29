use super::gpu_parse::max_engine_pct;
use super::model::{ProcessAppEntry, ProcessSort, Reading};
use std::collections::HashMap;
use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System};

const MAX_APPS: usize = 8;

#[derive(Debug, Clone)]
pub struct RawProcess {
    pub pid: u32,
    pub name: String,
    pub cpu: f32,
    pub mem_bytes: u64,
}

pub struct ProcessProvider {
    sys: Option<System>,
    tick: u64,
    cached: Vec<ProcessAppEntry>,
}

impl ProcessProvider {
    pub fn new() -> Self {
        Self {
            sys: None,
            tick: 0,
            cached: Vec::new(),
        }
    }

    pub fn release(&mut self) {
        self.sys = None;
        self.tick = 0;
        self.cached.clear();
    }

    pub fn read(
        &mut self,
        gpu_by_pid: &HashMap<u32, HashMap<String, f64>>,
        sort: ProcessSort,
    ) -> Reading<Vec<ProcessAppEntry>> {
        let should_scan = self.sys.is_none() || self.tick % 2 == 0;
        self.tick = self.tick.wrapping_add(1);
        if !should_scan && !self.cached.is_empty() {
            return Reading::ok(self.cached.clone());
        }
        if self.sys.is_none() {
            let mut sys = System::new();
            sys.refresh_processes_specifics(
                ProcessesToUpdate::All,
                true,
                ProcessRefreshKind::nothing().with_cpu().with_memory(),
            );
            self.sys = Some(sys);
            return Reading::unavailable("Daftar aplikasi sedang disiapkan");
        }
        let sys = self.sys.as_mut().expect("sys initialized");
        sys.refresh_processes_specifics(
            ProcessesToUpdate::All,
            true,
            ProcessRefreshKind::nothing().with_cpu().with_memory(),
        );
        let cores = sys.cpus().len().max(1) as f32;
        let raw: Vec<RawProcess> = sys
            .processes()
            .iter()
            .map(|(pid, proc_info)| RawProcess {
                pid: pid.as_u32(),
                name: proc_info.name().to_string_lossy().into_owned(),
                cpu: (proc_info.cpu_usage() / cores).max(0.0),
                mem_bytes: proc_info.memory(),
            })
            .collect();
        self.cached = aggregate_processes(&raw, gpu_by_pid, sort, MAX_APPS);
        Reading::ok(self.cached.clone())
    }
}

pub fn normalize_app_name(raw_name: &str) -> String {
    let trimmed = raw_name.trim();
    let base = trimmed
        .strip_suffix(".exe")
        .or_else(|| trimmed.strip_suffix(".EXE"))
        .unwrap_or(trimmed);
    if base.is_empty() {
        "Lainnya".into()
    } else {
        base.to_string()
    }
}

pub fn aggregate_processes(
    raw: &[RawProcess],
    gpu_by_pid: &HashMap<u32, HashMap<String, f64>>,
    sort: ProcessSort,
    limit: usize,
) -> Vec<ProcessAppEntry> {
    struct Acc {
        pids: Vec<u32>,
        cpu: f32,
        mem_bytes: u64,
        engines: HashMap<String, f64>,
    }
    let mut grouped: HashMap<String, Acc> = HashMap::new();
    for p in raw {
        if p.pid == 0 {
            continue;
        }
        let app = normalize_app_name(&p.name);
        let acc = grouped.entry(app).or_insert_with(|| Acc {
            pids: Vec::new(),
            cpu: 0.0,
            mem_bytes: 0,
            engines: HashMap::new(),
        });
        acc.pids.push(p.pid);
        acc.cpu += p.cpu;
        acc.mem_bytes = acc.mem_bytes.saturating_add(p.mem_bytes);
        if let Some(pid_eng) = gpu_by_pid.get(&p.pid) {
            for (eng, val) in pid_eng {
                *acc.engines.entry(eng.clone()).or_insert(0.0) += *val;
            }
        }
    }
    let has_gpu = !gpu_by_pid.is_empty();
    let mut entries: Vec<ProcessAppEntry> = grouped
        .into_iter()
        .map(|(app, acc)| ProcessAppEntry {
            app,
            pids: acc.pids,
            cpu: acc.cpu.clamp(0.0, 100.0),
            mem_bytes: acc.mem_bytes,
            gpu: has_gpu.then(|| max_engine_pct(&acc.engines)),
        })
        .collect();
    entries.sort_by(|a, b| match sort {
        ProcessSort::Cpu => b.cpu.total_cmp(&a.cpu).then_with(|| b.mem_bytes.cmp(&a.mem_bytes)),
        ProcessSort::Memory => b.mem_bytes.cmp(&a.mem_bytes).then_with(|| b.cpu.total_cmp(&a.cpu)),
        ProcessSort::Gpu => b
            .gpu
            .unwrap_or(0.0)
            .total_cmp(&a.gpu.unwrap_or(0.0))
            .then_with(|| b.cpu.total_cmp(&a.cpu)),
    });
    entries.truncate(limit);
    entries
}

#[cfg(test)]
mod tests {
    use super::{aggregate_processes, RawProcess};
    use crate::features::system_monitor::model::ProcessSort;
    use std::collections::HashMap;

    #[test]
    fn merges_helper_pids_per_app_and_aggregates_gpu_before_max_engine() {
        let raw = vec![
            RawProcess { pid: 10, name: "chrome.exe".into(), cpu: 12.0, mem_bytes: 500 },
            RawProcess { pid: 11, name: "chrome.EXE".into(), cpu: 8.0, mem_bytes: 700 },
            RawProcess { pid: 20, name: "Code.exe".into(), cpu: 5.0, mem_bytes: 1500 },
        ];
        let mut gpu = HashMap::new();
        gpu.insert(10, HashMap::from([("3d".into(), 18.0), ("videodecode".into(), 30.0)]));
        gpu.insert(11, HashMap::from([("3d".into(), 22.0)]));
        gpu.insert(20, HashMap::from([("3d".into(), 10.0)]));

        let by_cpu = aggregate_processes(&raw, &gpu, ProcessSort::Cpu, 8);
        assert_eq!(by_cpu[0].app, "chrome");
        assert_eq!(by_cpu[0].pids.len(), 2);
        assert_eq!(by_cpu[0].cpu, 20.0);
        assert_eq!(by_cpu[0].mem_bytes, 1200);
        // chrome: 3d = 18+22 = 40, videodecode = 30 -> max = 40
        assert_eq!(by_cpu[0].gpu, Some(40.0));

        let by_mem = aggregate_processes(&raw, &gpu, ProcessSort::Memory, 8);
        assert_eq!(by_mem[0].app, "Code");

        let by_gpu = aggregate_processes(&raw, &gpu, ProcessSort::Gpu, 8);
        assert_eq!(by_gpu[0].app, "chrome");
    }
}
