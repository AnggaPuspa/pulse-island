use super::disks_scan::{scan_internal_disks, PhysicalDiskCache};
use super::model::{DiskReading, Reading};
use super::pdh::PdhCounterQuery;
use std::collections::HashMap;
use std::time::{Duration, Instant};

const IDLE_PATH: &str = r"\PhysicalDisk(*)\% Idle Time";
const READ_PATH: &str = r"\PhysicalDisk(*)\Disk Read Bytes/sec";
const WRITE_PATH: &str = r"\PhysicalDisk(*)\Disk Write Bytes/sec";
const VOLUME_REFRESH_INTERVAL: Duration = Duration::from_secs(10);

pub struct DisksProvider {
    idle_pdh: Option<PdhCounterQuery>,
    read_pdh: Option<PdhCounterQuery>,
    write_pdh: Option<PdhCounterQuery>,
    cache: Vec<PhysicalDiskCache>,
    cache_at: Option<Instant>,
}

impl DisksProvider {
    pub fn new() -> Self {
        Self {
            idle_pdh: None,
            read_pdh: None,
            write_pdh: None,
            cache: Vec::new(),
            cache_at: None,
        }
    }

    pub fn release(&mut self) {
        self.idle_pdh = None;
        self.read_pdh = None;
        self.write_pdh = None;
    }

    pub fn reset_baseline(&mut self) {
        if let Some(q) = &mut self.idle_pdh { q.reset_baseline(); }
        if let Some(q) = &mut self.read_pdh { q.reset_baseline(); }
        if let Some(q) = &mut self.write_pdh { q.reset_baseline(); }
    }

    pub fn disk_indices(&self) -> Vec<u32> {
        self.cache.iter().map(|d| d.index).collect()
    }

    pub fn read(&mut self, ssd_temps: &HashMap<u32, f32>) -> Reading<Vec<DiskReading>> {
        let should_refresh = self
            .cache_at
            .map(|at| at.elapsed() >= VOLUME_REFRESH_INTERVAL)
            .unwrap_or(true);
        if should_refresh {
            self.cache = scan_internal_disks();
            self.cache_at = Some(Instant::now());
        }
        if self.cache.is_empty() {
            return Reading::unavailable("Drive internal tidak ditemukan");
        }
        if self.idle_pdh.is_none() { self.idle_pdh = PdhCounterQuery::open(IDLE_PATH, true); }
        if self.read_pdh.is_none() { self.read_pdh = PdhCounterQuery::open(READ_PATH, true); }
        if self.write_pdh.is_none() { self.write_pdh = PdhCounterQuery::open(WRITE_PATH, true); }
        let idle_map = collect_by_disk(self.idle_pdh.as_mut());
        let read_map = collect_by_disk(self.read_pdh.as_mut());
        let write_map = collect_by_disk(self.write_pdh.as_mut());
        let out = self
            .cache
            .iter()
            .map(|disk| {
                let idle = idle_map.get(&disk.index).copied().unwrap_or(100.0);
                DiskReading {
                    id: format!("disk-{}", disk.index),
                    letters: disk.letters.clone(),
                    read_bps: read_map.get(&disk.index).copied().unwrap_or(0.0).max(0.0) as u64,
                    write_bps: write_map.get(&disk.index).copied().unwrap_or(0.0).max(0.0) as u64,
                    active_pct: (100.0 - idle).clamp(0.0, 100.0) as f32,
                    used_bytes: disk.used_bytes,
                    total_bytes: disk.total_bytes,
                    temp_c: ssd_temps.get(&disk.index).copied(),
                }
            })
            .collect();
        Reading::ok(out)
    }
}

fn collect_by_disk(query: Option<&mut PdhCounterQuery>) -> HashMap<u32, f64> {
    let mut map = HashMap::new();
    let Some(items) = query.and_then(|q| q.collect_array()) else {
        return map;
    };
    for (name, val) in items {
        if let Some(idx) = parse_disk_index(&name) {
            map.insert(idx, val);
        }
    }
    map
}

fn parse_disk_index(instance: &str) -> Option<u32> {
    if instance.eq_ignore_ascii_case("_Total") {
        return None;
    }
    instance.split_whitespace().next()?.parse::<u32>().ok()
}
