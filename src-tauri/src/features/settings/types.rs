use serde::{Deserialize, Serialize};

fn default_true() -> bool {
    true
}

fn default_collapsed_interval_ms() -> u32 {
    2500
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ModuleToggles {
    pub media: bool,
    pub agents: bool,
    pub notes: bool,
    pub status: bool,
    pub clipboard: bool,
    pub timer: bool,
    pub shelf: bool,
    pub routines: bool,
    #[serde(default = "default_true")]
    pub monitor: bool,
}

impl Default for ModuleToggles {
    fn default() -> Self {
        Self {
            media: true,
            agents: true,
            notes: true,
            status: true,
            clipboard: true,
            timer: true,
            shelf: true,
            routines: true,
            monitor: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", default)]
pub struct MonitorPanelMetrics {
    pub cpu: bool,
    pub memory: bool,
    pub gpu: bool,
    pub network: bool,
    pub disks: bool,
    pub battery: bool,
    pub processes: bool,
    pub temps: bool,
}

impl Default for MonitorPanelMetrics {
    fn default() -> Self {
        Self {
            cpu: true,
            memory: true,
            gpu: true,
            network: true,
            disks: true,
            battery: true,
            processes: true,
            temps: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct MonitorCollapsedMetrics {
    pub cpu: bool,
    pub memory: bool,
    pub gpu: bool,
    pub down: bool,
    pub up: bool,
    pub battery: bool,
}

impl MonitorCollapsedMetrics {
    pub fn any(&self) -> bool {
        self.cpu || self.memory || self.gpu || self.down || self.up || self.battery
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", default)]
pub struct MonitorSettings {
    pub panel: MonitorPanelMetrics,
    pub collapsed: MonitorCollapsedMetrics,
    pub selected_gpu_luid: String,
    #[serde(default = "default_collapsed_interval_ms")]
    pub collapsed_interval_ms: u32,
}

impl Default for MonitorSettings {
    fn default() -> Self {
        Self {
            panel: MonitorPanelMetrics::default(),
            collapsed: MonitorCollapsedMetrics::default(),
            selected_gpu_luid: String::new(),
            collapsed_interval_ms: default_collapsed_interval_ms(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    pub anchor: String,
    pub top_offset_px: i32,
    pub panel_trigger: String,
    pub note_shortcut: String,
    pub panel_shortcut: String,
    pub second_brain_url: String,
    pub default_bank: String,
    pub dashboard_url: String,
    pub status_second_brain_url: String,
    pub status_drive_url: String,
    pub status_reminder_url: String,
    pub reminder_api_url: String,
    pub hook_port: u16,
    pub timer_sound: bool,
    pub do_not_disturb: bool,
    #[serde(default = "default_true")]
    pub transparent_taskbar: bool,
    pub modules: ModuleToggles,
    #[serde(default)]
    pub monitor: MonitorSettings,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            anchor: "center".into(),
            top_offset_px: 8,
            panel_trigger: "click".into(),
            note_shortcut: "Ctrl+Shift+Space".into(),
            panel_shortcut: "Ctrl+Shift+Period".into(),
            second_brain_url: String::new(),
            default_bank: "personal".into(),
            dashboard_url: String::new(),
            status_second_brain_url: String::new(),
            status_drive_url: String::new(),
            status_reminder_url: String::new(),
            reminder_api_url: String::new(),
            hook_port: 17321,
            timer_sound: false,
            do_not_disturb: false,
            transparent_taskbar: true,
            modules: ModuleToggles::default(),
            monitor: MonitorSettings::default(),
        }
    }
}
