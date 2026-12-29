use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "state", rename_all = "camelCase")]
pub enum Reading<T> {
    Ok { value: T },
    Unavailable { reason: String },
    Off,
}

impl<T> Reading<T> {
    pub fn ok(value: T) -> Self {
        Self::Ok { value }
    }

    pub fn unavailable(reason: impl Into<String>) -> Self {
        Self::Unavailable {
            reason: reason.into(),
        }
    }

    pub fn off() -> Self {
        Self::Off
    }

    pub fn as_ok(&self) -> Option<&T> {
        match self {
            Self::Ok { value } => Some(value),
            _ => None,
        }
    }

    pub fn state_tag(&self) -> u8 {
        match self {
            Self::Off => 0,
            Self::Unavailable { .. } => 1,
            Self::Ok { .. } => 2,
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub enum MonitorView {
    #[default]
    None,
    Collapsed,
    Panel,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub enum ProcessSort {
    #[default]
    Cpu,
    Memory,
    Gpu,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct MonitorNeeds {
    pub cpu: bool,
    pub memory: bool,
    pub gpu: bool,
    pub network: bool,
    pub disks: bool,
    pub battery: bool,
    pub temps: bool,
    pub processes: bool,
}

impl MonitorNeeds {
    pub fn any(&self) -> bool {
        self.cpu
            || self.memory
            || self.gpu
            || self.network
            || self.disks
            || self.battery
            || self.temps
            || self.processes
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct CpuReading {
    pub total: f32,
    pub cores: Vec<f32>,
    pub history: Vec<u8>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct MemoryReading {
    pub used_bytes: u64,
    pub total_bytes: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct GpuAdapterInfo {
    pub luid: String,
    pub name: String,
    pub discrete: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct GpuReading {
    pub name: String,
    pub luid: String,
    pub usage: f32,
    pub mem_used_bytes: Option<u64>,
    pub adapters: Vec<GpuAdapterInfo>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct NetworkReading {
    pub down_bps: u64,
    pub up_bps: u64,
    pub down_history: Vec<u64>,
    pub up_history: Vec<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DiskReading {
    pub id: String,
    pub letters: Vec<String>,
    pub read_bps: u64,
    pub write_bps: u64,
    pub active_pct: f32,
    pub used_bytes: u64,
    pub total_bytes: u64,
    pub temp_c: Option<f32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct BatteryReading {
    pub percent: u8,
    pub charging: bool,
    pub minutes_left: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TempsReading {
    pub cpu_c: Option<f32>,
    pub gpu_c: Option<f32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ProcessAppEntry {
    pub app: String,
    pub pids: Vec<u32>,
    pub cpu: f32,
    pub mem_bytes: u64,
    pub gpu: Option<f32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MonitorSnapshot {
    pub at: i64,
    pub cpu: Reading<CpuReading>,
    pub memory: Reading<MemoryReading>,
    pub gpu: Reading<GpuReading>,
    pub network: Reading<NetworkReading>,
    pub disks: Reading<Vec<DiskReading>>,
    pub battery: Reading<BatteryReading>,
    pub temps: Reading<TempsReading>,
    pub processes: Reading<Vec<ProcessAppEntry>>,
}

impl Default for MonitorSnapshot {
    fn default() -> Self {
        Self {
            at: 0,
            cpu: Reading::off(),
            memory: Reading::off(),
            gpu: Reading::off(),
            network: Reading::off(),
            disks: Reading::off(),
            battery: Reading::off(),
            temps: Reading::off(),
            processes: Reading::off(),
        }
    }
}
