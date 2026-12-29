use super::model::{CpuReading, Reading};
use super::pdh::PdhCounterQuery;
use std::collections::VecDeque;
use sysinfo::{CpuRefreshKind, RefreshKind, System};

const HISTORY_LEN: usize = 60;
const CPU_COUNTER_PATH: &str = r"\Processor Information(*)\% Processor Time";

pub struct CpuProvider {
    pdh: Option<PdhCounterQuery>,
    fallback: Option<System>,
    history: VecDeque<u8>,
}

impl CpuProvider {
    pub fn new() -> Self {
        Self {
            pdh: None,
            fallback: None,
            history: VecDeque::with_capacity(HISTORY_LEN),
        }
    }

    pub fn release(&mut self) {
        self.pdh = None;
        self.fallback = None;
    }

    pub fn reset_baseline(&mut self) {
        if let Some(pdh) = &mut self.pdh {
            pdh.reset_baseline();
        }
        if let Some(sys) = &mut self.fallback {
            sys.refresh_cpu_all();
        }
    }

    pub fn read(&mut self) -> Reading<CpuReading> {
        if let Some((total, cores)) = self.read_pdh() {
            let clamped = total.clamp(0.0, 100.0);
            self.push_history(clamped);
            return Reading::ok(CpuReading {
                total: clamped,
                cores,
                history: self.history.iter().copied().collect(),
            });
        }
        if let Some((total, cores)) = self.read_fallback() {
            let clamped = total.clamp(0.0, 100.0);
            self.push_history(clamped);
            return Reading::ok(CpuReading {
                total: clamped,
                cores,
                history: self.history.iter().copied().collect(),
            });
        }
        Reading::unavailable("CPU sedang menyiapkan baseline")
    }

    fn read_pdh(&mut self) -> Option<(f32, Vec<f32>)> {
        if self.pdh.is_none() {
            self.pdh = PdhCounterQuery::open(CPU_COUNTER_PATH, true);
        }
        let pdh = self.pdh.as_mut()?;
        let samples = pdh.collect_array()?;
        let mut total: Option<f32> = None;
        let mut cores: Vec<(u32, u32, f32)> = Vec::new();
        for (name, val) in samples {
            if name.eq_ignore_ascii_case("_Total") {
                total = Some(val.clamp(0.0, 100.0) as f32);
                continue;
            }
            if let Some((group, index)) = parse_core_instance(&name) {
                cores.push((group, index, val.clamp(0.0, 100.0) as f32));
            }
        }
        cores.sort_by_key(|(g, i, _)| (*g, *i));
        let core_values: Vec<f32> = cores.into_iter().map(|(_, _, v)| v).collect();
        let total_val = total.or_else(|| {
            if core_values.is_empty() {
                None
            } else {
                Some(core_values.iter().sum::<f32>() / core_values.len() as f32)
            }
        })?;
        Some((total_val, core_values))
    }

    fn read_fallback(&mut self) -> Option<(f32, Vec<f32>)> {
        if self.fallback.is_none() {
            let mut sys = System::new_with_specifics(
                RefreshKind::nothing().with_cpu(CpuRefreshKind::nothing().with_cpu_usage()),
            );
            sys.refresh_cpu_all();
            self.fallback = Some(sys);
            return None;
        }
        let sys = self.fallback.as_mut()?;
        sys.refresh_cpu_usage();
        let total = sys.global_cpu_usage();
        let cores: Vec<f32> = sys.cpus().iter().map(|c| c.cpu_usage().clamp(0.0, 100.0)).collect();
        Some((total, cores))
    }

    fn push_history(&mut self, value: f32) {
        if self.history.len() == HISTORY_LEN {
            self.history.pop_front();
        }
        self.history.push_back(value.round().clamp(0.0, 100.0) as u8);
    }
}

fn parse_core_instance(name: &str) -> Option<(u32, u32)> {
    let (group_s, idx_s) = name.split_once(',')?;
    let group = group_s.trim().parse::<u32>().ok()?;
    let index = idx_s.trim().parse::<u32>().ok()?;
    Some((group, index))
}
