mod battery;
mod cpu;
mod diff;
mod disks;
mod disks_scan;
mod gpu;
pub mod gpu_parse;
mod memory;
pub mod model;
mod network;
mod pdh;
pub mod processes;
mod providers;
mod sampler;
mod temps;
mod temps_hw;

pub use sampler::MonitorController;

use crate::app_state::AppState;
use crate::features::settings::store::load_settings;
use model::{MonitorNeeds, MonitorSnapshot, MonitorView, ProcessSort};
use tauri::{AppHandle, State};

#[tauri::command]
pub fn monitor_set_view(
    app: AppHandle,
    state: State<'_, AppState>,
    view: MonitorView,
    needs: MonitorNeeds,
) {
    let settings = load_settings(&app);
    state
        .monitor
        .set_view(view, needs, settings.monitor.collapsed_interval_ms);
}

#[tauri::command]
pub fn monitor_get_snapshot(state: State<'_, AppState>) -> MonitorSnapshot {
    state.monitor.snapshot()
}

#[tauri::command]
pub fn monitor_set_gpu(state: State<'_, AppState>, luid: String) {
    state.monitor.set_gpu(luid);
}

#[tauri::command]
pub fn monitor_set_process_sort(state: State<'_, AppState>, sort: ProcessSort) {
    state.monitor.set_process_sort(sort);
}
