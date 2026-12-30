mod app_error;
mod app_state;
mod background;
mod boot;
mod commands;
mod commands_extra;
mod features;
mod focus;
mod shortcuts;

use app_state::AppState;
use features::agent_activity::pending::PendingBroker;
use features::agent_activity::session_store::SessionStore;
use features::clipboard::store::ClipboardStore;
use features::notices::NoticesController;
use features::planner::PlannerController;
use features::system_monitor::MonitorController;
use std::sync::{Arc, Mutex};
use tauri::Manager;

pub use app_state::AppState as PulseState;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    if !features::settings::autostart::acquire_single_instance() {
        return;
    }
    let sessions = Arc::new(SessionStore::new());
    let broker = Arc::new(PendingBroker::new());
    let clipboard = Arc::new(ClipboardStore::new());
    let monitor = Arc::new(MonitorController::new());
    let notices = Arc::new(NoticesController::new());
    let exit_monitor = monitor.clone();
    let exit_notices = notices.clone();
    let exit_broker = broker.clone();
    let boot_sessions = sessions.clone();
    let boot_broker = broker.clone();

    register_commands(base_builder(sessions, broker, clipboard, monitor, notices))
        .setup(move |app| boot::boot_app(app, boot_sessions.clone(), boot_broker.clone()))
        .build(tauri::generate_context!())
        .expect("error while building PulseIsland")
        .run(move |app, event| {
            if matches!(event, tauri::RunEvent::Exit | tauri::RunEvent::ExitRequested { .. }) {
                exit_monitor.stop();
                exit_notices.stop();
                exit_broker.cancel_all();
                if let Some(state) = app.try_state::<AppState>() {
                    state.planner.stop();
                }
                features::pill::win_drop_target::revoke_drop_targets();
                features::pill::appbar::shutdown();
                features::taskbar::restore_taskbar();
            }
        });
}

fn base_builder(
    sessions: Arc<SessionStore>,
    agent_broker: Arc<PendingBroker>,
    clipboard: Arc<ClipboardStore>,
    monitor: Arc<MonitorController>,
    notices: Arc<NoticesController>,
) -> tauri::Builder<tauri::Wry> {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_drag::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .manage(AppState {
            sessions,
            agent_broker,
            clipboard,
            monitor,
            planner: Arc::new(PlannerController::new()),
            notices,
            overlay_phase: Mutex::new("idle".into()),
            services: Mutex::new(Vec::new()),
            pill_hwnd: Mutex::new(0),
        })
}

fn register_commands(builder: tauri::Builder<tauri::Wry>) -> tauri::Builder<tauri::Wry> {
    builder.invoke_handler(tauri::generate_handler![
        commands::load_settings,
        commands::save_settings,
        commands::media_snapshot,
        commands::media_toggle,
        commands::media_next,
        commands::media_previous,
        commands::agent_sessions,
        commands::service_status,
        commands::clipboard_items,
        commands::clipboard_pause,
        commands::clipboard_copy,
        commands::clipboard_delete,
        commands::clipboard_clear,
        commands::submit_note,
        commands::note_queue_count,
        commands::list_banks,
        commands::is_fullscreen,
        commands::resize_pill,
        commands::restore_focus,
        commands::allow_overlay_focus,
        commands_extra::shelf_items,
        commands_extra::shelf_add,
        commands_extra::shelf_remove,
        commands_extra::shelf_clear,
        commands_extra::routine_items,
        commands_extra::routine_complete,
        commands_extra::routine_snooze,
        commands_extra::open_dashboard,
        commands_extra::cursor_over_pill,
        commands_extra::taskbar_status,
        features::system_monitor::monitor_set_view,
        features::system_monitor::monitor_get_snapshot,
        features::system_monitor::monitor_set_gpu,
        features::system_monitor::monitor_set_process_sort,
        features::planner::queries::planner_month,
        features::planner::queries::planner_day,
        features::planner::commands::planner_save_event,
        features::planner::commands::planner_delete_event,
        features::planner::commands::planner_clear_events,
        features::planner::commands::planner_save_todo,
        features::planner::commands::planner_toggle_todo,
        features::planner::commands::planner_move_todo,
        features::planner::commands::planner_delete_todo,
        features::planner::commands::planner_todo_to_event,
        features::planner::commands::planner_save_note,
        features::planner::commands::planner_collapsed,
        features::planner::commands::planner_reminder_action,
        features::notices::commands::notices_get_access,
        features::notices::commands::notices_live_call,
        features::notices::commands::notices_request_access,
        features::notices::commands::notices_list,
        features::notices::commands::notices_mark_read,
        features::notices::commands::notices_remove,
        features::notices::commands::notices_clear,
        features::notices::commands::notices_copy_otp,
        features::notices::commands::notices_set_app_rule,
        features::notices::commands::notices_open_privacy_settings,
        features::notices::commands::notices_open_windows_settings,
        features::notices::commands::notices_open_app,
        features::notices::commands::notices_push_internal,
        features::notices::commands::notices_add_to_planner,
        features::agent_activity::commands::agents_list_sessions,
        features::agent_activity::commands::agents_answer,
        features::agent_activity::commands::agents_hand_back,
        features::agent_activity::commands::agents_detect_tools,
        features::agent_activity::commands::agents_install_hooks,
        features::agent_activity::commands::agents_remove_hooks,
        features::agent_activity::commands::agents_hook_status,
        features::agent_activity::commands::agents_set_tool_mode,
        features::ai_usage::ai_usage_get_snapshot
    ])
}
