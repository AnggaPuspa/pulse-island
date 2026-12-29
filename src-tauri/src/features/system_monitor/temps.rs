// Optional temperature sensors (default OFF). Uses PDH ACPI thermal zones + temps_hw.
use super::model::{Reading, TempsReading};
use super::pdh::PdhCounterQuery;
use super::temps_hw::{read_gpu_temp_d3dkmt, read_ssd_temps};
use std::collections::HashMap;
use std::time::{Duration, Instant};

const THERMAL_PATH: &str = r"\Thermal Zone Information(*)\High Precision Temperature";
const SSD_TEMP_INTERVAL: Duration = Duration::from_secs(30);

pub struct TempsProvider {
    thermal_pdh: Option<PdhCounterQuery>,
    zone_seen: HashMap<String, (f32, bool)>,
    ssd_cache: HashMap<u32, f32>,
    ssd_at: Option<Instant>,
}

impl TempsProvider {
    pub fn new() -> Self {
        Self {
            thermal_pdh: None,
            zone_seen: HashMap::new(),
            ssd_cache: HashMap::new(),
            ssd_at: None,
        }
    }

    pub fn release(&mut self) {
        self.thermal_pdh = None;
        self.zone_seen.clear();
        self.ssd_cache.clear();
        self.ssd_at = None;
    }

    pub fn read(
        &mut self,
        gpu_luid: Option<&str>,
        disk_indices: &[u32],
    ) -> (Reading<TempsReading>, HashMap<u32, f32>) {
        let cpu_c = self.read_cpu_temp();
        let gpu_c = gpu_luid.and_then(read_gpu_temp_d3dkmt);
        let ssd_due = self
            .ssd_at
            .map(|at| at.elapsed() >= SSD_TEMP_INTERVAL)
            .unwrap_or(true);
        if ssd_due && !disk_indices.is_empty() {
            self.ssd_cache = read_ssd_temps(disk_indices);
            self.ssd_at = Some(Instant::now());
        }
        if cpu_c.is_none() && gpu_c.is_none() {
            return (
                Reading::unavailable("tidak tersedia tanpa driver"),
                self.ssd_cache.clone(),
            );
        }
        (Reading::ok(TempsReading { cpu_c, gpu_c }), self.ssd_cache.clone())
    }

    fn read_cpu_temp(&mut self) -> Option<f32> {
        if self.thermal_pdh.is_none() {
            self.thermal_pdh = PdhCounterQuery::open(THERMAL_PATH, false);
        }
        let samples = self.thermal_pdh.as_mut()?.collect_array()?;
        let mut dynamic_max: Option<f32> = None;
        for (name, tenths_k) in samples {
            let celsius = (tenths_k / 10.0) - 273.15;
            if !(15.0..=115.0).contains(&celsius) {
                continue;
            }
            let c = celsius as f32;
            let entry = self.zone_seen.entry(name).or_insert((c, false));
            if (entry.0 - c).abs() >= 0.2 {
                entry.1 = true;
            }
            if entry.1 {
                dynamic_max = Some(dynamic_max.map(|m| m.max(c)).unwrap_or(c));
            }
        }
        dynamic_max
    }
}
