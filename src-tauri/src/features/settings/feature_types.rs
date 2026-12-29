use serde::{Deserialize, Serialize};
use std::collections::HashMap;

fn default_true() -> bool {
    true
}

fn default_collapsed_interval_ms() -> u32 {
    2500
}

fn default_week_starts() -> String {
    "monday".into()
}

fn default_completed_mode() -> String {
    "bottom".into()
}

fn default_snooze_minutes() -> u32 {
    10
}

fn default_toast_duration_sec() -> u32 {
    3
}

fn default_history_limit() -> usize {
    200
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", default)]
pub struct MonitorPanelMetrics {
    pub cpu: bool, pub memory: bool, pub gpu: bool, pub network: bool,
    pub disks: bool, pub battery: bool, pub processes: bool, pub temps: bool,
}

impl Default for MonitorPanelMetrics {
    fn default() -> Self {
        Self {
            cpu: true, memory: true, gpu: true, network: true,
            disks: true, battery: true, processes: true, temps: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct MonitorCollapsedMetrics {
    pub cpu: bool, pub memory: bool, pub gpu: bool,
    pub down: bool, pub up: bool, pub battery: bool,
}

impl MonitorCollapsedMetrics {
    #[allow(dead_code)]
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

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", default)]
pub struct PlannerSettings {
    #[serde(default = "default_week_starts")]
    pub week_starts_on: String,
    #[serde(default = "default_completed_mode")]
    pub completed_todo_mode: String,
    #[serde(default = "default_true")]
    pub carry_over_todos: bool,
    #[serde(default = "default_snooze_minutes")]
    pub default_snooze_minutes: u32,
    #[serde(default = "default_true")]
    pub show_in_collapsed: bool,
}

impl Default for PlannerSettings {
    fn default() -> Self {
        Self {
            week_starts_on: default_week_starts(),
            completed_todo_mode: default_completed_mode(),
            carry_over_todos: true,
            default_snooze_minutes: default_snooze_minutes(),
            show_in_collapsed: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", default)]
pub struct NoticesSettings {
    #[serde(default = "default_toast_duration_sec")]
    pub toast_duration_sec: u32,
    #[serde(default = "default_true")]
    pub show_app_icon: bool,
    pub paused: bool,
    #[serde(default = "default_true")]
    pub save_history: bool,
    #[serde(default = "default_history_limit")]
    pub history_limit: usize,
    pub app_rules: HashMap<String, String>,
}

impl Default for NoticesSettings {
    fn default() -> Self {
        Self {
            toast_duration_sec: default_toast_duration_sec(),
            show_app_icon: true,
            paused: false,
            save_history: true,
            history_limit: default_history_limit(),
            app_rules: HashMap::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", default)]
pub struct AgentsSettings {
    pub tool_modes: HashMap<String, String>,
}

impl Default for AgentsSettings {
    fn default() -> Self {
        let mut tool_modes = HashMap::new();
        tool_modes.insert("claude-code".into(), "answer".into());
        tool_modes.insert("codex".into(), "notify".into());
        tool_modes.insert("cursor".into(), "notify".into());
        tool_modes.insert("kiro".into(), "notify".into());
        tool_modes.insert("antigravity".into(), "notify".into());
        Self { tool_modes }
    }
}

impl AgentsSettings {
    pub fn mode_for(&self, tool: &str) -> String {
        let key = normalize_tool_key(tool);
        if let Some(mode) = self.tool_modes.get(key) {
            return mode.clone();
        }
        if key == "claude-code" {
            "answer".into()
        } else {
            "notify".into()
        }
    }
}

pub fn normalize_tool_key(tool: &str) -> &str {
    match tool {
        "claude" | "claude-code" => "claude-code",
        "codex" => "codex",
        "cursor" => "cursor",
        "kiro" => "kiro",
        "antigravity" | "agy" => "antigravity",
        other => other,
    }
}
