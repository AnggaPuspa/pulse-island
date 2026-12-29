use super::model::MonitorSnapshot;

const PCT_THRESHOLD: f32 = 1.0;
const BPS_THRESHOLD: u64 = 1024;
const MEM_THRESHOLD_BYTES: u64 = 16 * 1024 * 1024;

pub fn differs_visibly(prev: &MonitorSnapshot, next: &MonitorSnapshot) -> bool {
    cpu_changed(prev, next)
        || memory_changed(prev, next)
        || gpu_changed(prev, next)
        || network_changed(prev, next)
        || disks_changed(prev, next)
        || prev.battery != next.battery
        || prev.temps != next.temps
        || prev.processes != next.processes
}

fn cpu_changed(prev: &MonitorSnapshot, next: &MonitorSnapshot) -> bool {
    if prev.cpu.state_tag() != next.cpu.state_tag() {
        return true;
    }
    match (prev.cpu.as_ok(), next.cpu.as_ok()) {
        (Some(a), Some(b)) => (a.total - b.total).abs() >= PCT_THRESHOLD,
        _ => false,
    }
}

fn memory_changed(prev: &MonitorSnapshot, next: &MonitorSnapshot) -> bool {
    if prev.memory.state_tag() != next.memory.state_tag() {
        return true;
    }
    match (prev.memory.as_ok(), next.memory.as_ok()) {
        (Some(a), Some(b)) => {
            a.total_bytes != b.total_bytes || a.used_bytes.abs_diff(b.used_bytes) >= MEM_THRESHOLD_BYTES
        }
        _ => false,
    }
}

fn gpu_changed(prev: &MonitorSnapshot, next: &MonitorSnapshot) -> bool {
    if prev.gpu.state_tag() != next.gpu.state_tag() {
        return true;
    }
    match (prev.gpu.as_ok(), next.gpu.as_ok()) {
        (Some(a), Some(b)) => {
            a.luid != b.luid
                || (a.usage - b.usage).abs() >= PCT_THRESHOLD
                || a.mem_used_bytes != b.mem_used_bytes
        }
        _ => false,
    }
}

fn network_changed(prev: &MonitorSnapshot, next: &MonitorSnapshot) -> bool {
    if prev.network.state_tag() != next.network.state_tag() {
        return true;
    }
    match (prev.network.as_ok(), next.network.as_ok()) {
        (Some(a), Some(b)) => {
            a.down_bps.abs_diff(b.down_bps) >= BPS_THRESHOLD
                || a.up_bps.abs_diff(b.up_bps) >= BPS_THRESHOLD
        }
        _ => false,
    }
}

fn disks_changed(prev: &MonitorSnapshot, next: &MonitorSnapshot) -> bool {
    if prev.disks.state_tag() != next.disks.state_tag() {
        return true;
    }
    match (prev.disks.as_ok(), next.disks.as_ok()) {
        (Some(a), Some(b)) => {
            a.len() != b.len()
                || a.iter().zip(b.iter()).any(|(x, y)| {
                    x.id != y.id
                        || (x.active_pct - y.active_pct).abs() >= PCT_THRESHOLD
                        || x.read_bps.abs_diff(y.read_bps) >= BPS_THRESHOLD
                        || x.write_bps.abs_diff(y.write_bps) >= BPS_THRESHOLD
                        || x.temp_c != y.temp_c
                })
        }
        _ => false,
    }
}
