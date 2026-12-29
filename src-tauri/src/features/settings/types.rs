pub use super::feature_types::{AgentsSettings, MonitorSettings, NoticesSettings, PlannerSettings};
use serde::{Deserialize, Serialize};

fn default_true() -> bool {
    true
}

fn default_island_style() -> String {
    "notch".into()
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
    #[serde(default = "default_true")]
    pub planner: bool,
    #[serde(default = "default_true")]
    pub notices: bool,
    #[serde(default = "default_true")]
    pub ai_usage: bool,
}

impl Default for ModuleToggles {
    fn default() -> Self {
        Self {
            media: true, agents: true, notes: true, status: true,
            clipboard: true, timer: true, shelf: true, routines: true,
            monitor: true, planner: true, notices: true, ai_usage: true,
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
    #[serde(default = "default_true")]
    pub launch_at_startup: bool,
    #[serde(default = "default_true")]
    pub reserve_top_space: bool,
    #[serde(default = "default_island_style")]
    pub island_style: String,
    pub modules: ModuleToggles,
    #[serde(default)]
    pub monitor: MonitorSettings,
    #[serde(default)]
    pub planner: PlannerSettings,
    #[serde(default)]
    pub notices: NoticesSettings,
    #[serde(default)]
    pub agents: AgentsSettings,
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
            timer_sound: true,
            do_not_disturb: false,
            transparent_taskbar: true,
            launch_at_startup: true,
            reserve_top_space: true,
            island_style: default_island_style(),
            modules: ModuleToggles::default(),
            monitor: MonitorSettings::default(),
            planner: PlannerSettings::default(),
            notices: NoticesSettings::default(),
            agents: AgentsSettings::default(),
        }
    }
}
