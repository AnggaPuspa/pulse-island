use super::gpu_parse::{aggregate_gpu_usage, parse_luid_from_instance};
use super::model::{GpuAdapterInfo, GpuReading, Reading};
use super::pdh::PdhCounterQuery;
use std::collections::HashMap;

const GPU_ENGINE_PATH: &str = r"\GPU Engine(*)\Utilization Percentage";
const GPU_MEM_PATH: &str = r"\GPU Adapter Memory(*)\Dedicated Usage";
const DISCRETE_MIN_VRAM: usize = 512 * 1024 * 1024;

pub struct GpuProvider {
    engine_pdh: Option<PdhCounterQuery>,
    mem_pdh: Option<PdhCounterQuery>,
    adapters: Vec<GpuAdapterInfo>,
    adapters_loaded: bool,
}

impl GpuProvider {
    pub fn new() -> Self {
        Self {
            engine_pdh: None,
            mem_pdh: None,
            adapters: Vec::new(),
            adapters_loaded: false,
        }
    }

    pub fn release(&mut self) {
        self.engine_pdh = None;
        self.mem_pdh = None;
    }

    pub fn reset_baseline(&mut self) {
        if let Some(pdh) = &mut self.engine_pdh {
            pdh.reset_baseline();
        }
        if let Some(pdh) = &mut self.mem_pdh {
            pdh.reset_baseline();
        }
    }

    pub fn read(
        &mut self,
        selected_luid: &str,
    ) -> (Reading<GpuReading>, HashMap<u32, HashMap<String, f64>>) {
        if !self.adapters_loaded {
            self.adapters = enumerate_dxgi_adapters();
            self.adapters_loaded = true;
        }
        if self.adapters.is_empty() {
            return (Reading::unavailable("Adapter GPU tidak ditemukan"), HashMap::new());
        }
        if self.engine_pdh.is_none() {
            self.engine_pdh = PdhCounterQuery::open(GPU_ENGINE_PATH, true);
        }
        if self.mem_pdh.is_none() {
            self.mem_pdh = PdhCounterQuery::open(GPU_MEM_PATH, false);
        }
        let chosen = pick_adapter(&self.adapters, selected_luid).clone();
        let Some(engine_samples) = self.engine_pdh.as_mut().and_then(|q| q.collect_array()) else {
            return (Reading::unavailable("GPU sedang menyiapkan baseline"), HashMap::new());
        };
        let agg = aggregate_gpu_usage(&engine_samples);
        let usage = agg.adapter_usage.get(&chosen.luid).copied().unwrap_or(0.0);
        let mem_used_bytes = self.read_adapter_mem(&chosen.luid);
        let reading = Reading::ok(GpuReading {
            name: chosen.name,
            luid: chosen.luid,
            usage,
            mem_used_bytes,
            adapters: self.adapters.clone(),
        });
        (reading, agg.pid_engines)
    }

    fn read_adapter_mem(&mut self, luid: &str) -> Option<u64> {
        let samples = self.mem_pdh.as_mut()?.collect_array()?;
        let mut total = 0u64;
        let mut found = false;
        for (name, val) in samples {
            if parse_luid_from_instance(&name).as_deref() == Some(luid) && val >= 0.0 {
                total = total.saturating_add(val as u64);
                found = true;
            }
        }
        found.then_some(total)
    }
}

fn pick_adapter<'a>(adapters: &'a [GpuAdapterInfo], selected_luid: &str) -> &'a GpuAdapterInfo {
    if !selected_luid.trim().is_empty() {
        if let Some(found) = adapters.iter().find(|a| a.luid.eq_ignore_ascii_case(selected_luid)) {
            return found;
        }
    }
    adapters
        .iter()
        .find(|a| a.discrete)
        .unwrap_or(&adapters[0])
}

#[cfg(windows)]
fn enumerate_dxgi_adapters() -> Vec<GpuAdapterInfo> {
    use windows::Win32::Graphics::Dxgi::{
        CreateDXGIFactory1, IDXGIFactory1, DXGI_ADAPTER_FLAG_SOFTWARE,
    };
    let Ok(factory) = (unsafe { CreateDXGIFactory1::<IDXGIFactory1>() }) else {
        return Vec::new();
    };
    let mut list = Vec::new();
    let mut index = 0u32;
    loop {
        let Ok(adapter) = (unsafe { factory.EnumAdapters1(index) }) else {
            break;
        };
        index += 1;
        let Ok(desc) = (unsafe { adapter.GetDesc1() }) else {
            continue;
        };
        if (desc.Flags & DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32) != 0 {
            continue;
        }
        let end = desc
            .Description
            .iter()
            .position(|c| *c == 0)
            .unwrap_or(desc.Description.len());
        let name = String::from_utf16_lossy(&desc.Description[..end]).trim().to_string();
        let luid = format!(
            "0x{:08x}_0x{:08x}",
            desc.AdapterLuid.HighPart as u32, desc.AdapterLuid.LowPart
        );
        let discrete = desc.DedicatedVideoMemory >= DISCRETE_MIN_VRAM && desc.VendorId != 0x1414;
        if !list.iter().any(|existing: &GpuAdapterInfo| existing.luid == luid) {
            list.push(GpuAdapterInfo {
                luid,
                name: if name.is_empty() { "GPU".into() } else { name },
                discrete,
            });
        }
    }
    list
}

#[cfg(not(windows))]
fn enumerate_dxgi_adapters() -> Vec<GpuAdapterInfo> {
    Vec::new()
}
