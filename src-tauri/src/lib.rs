mod app_error;
mod app_state;
mod background;
mod commands;
mod commands_extra;
mod features;
mod focus;
mod shortcuts;

use app_state::AppState;
use features::agent_activity::hook_server::start_hook_server;
use features::agent_activity::session_store::SessionStore;
use features::clipboard::store::ClipboardStore;
use features::pill::placement::place_pill;
use features::pill::window_style::apply_overlay_style;
use features::settings::store::load_settings;
use features::system_monitor::MonitorController;
use std::sync::{Arc, Mutex};
use tauri::Manager;

pub use app_state::AppState as PulseState;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let sessions = Arc::new(SessionStore::new());
    let clipboard = Arc::new(ClipboardStore::new());
    let monitor = Arc::new(MonitorController::new());
    let exit_monitor = monitor.clone();
    let hooked = sessions.clone();
    register_commands(base_builder(sessions, clipboard, monitor))
        .setup(move |app| boot_app(app, hooked.clone()))
        .build(tauri::generate_context!())
        .expect("error while building PulseIsland")
        .run(move |_, event| {
            if matches!(event, tauri::RunEvent::Exit | tauri::RunEvent::ExitRequested { .. }) {
                exit_monitor.stop();
                features::pill::win_drop_target::revoke_drop_targets();
                features::taskbar::restore_taskbar();
            }
        });
}

fn base_builder(
    sessions: Arc<SessionStore>,
    clipboard: Arc<ClipboardStore>,
    monitor: Arc<MonitorController>,
) -> tauri::Builder<tauri::Wry> {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_drag::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .manage(AppState {
            sessions,
            clipboard,
            monitor,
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
        features::system_monitor::monitor_set_process_sort
    ])
}

fn boot_app(app: &mut tauri::App, sessions: Arc<SessionStore>) -> Result<(), Box<dyn std::error::Error>> {
    let settings = load_settings(app.handle());
    start_hook_server(settings.hook_port, sessions, app.handle().clone());
    features::media::worker::start_media_worker(app.handle().clone());
    features::clipboard::image_store::prune_unreferenced_images(app.handle(), &[]);
    prepare_pill(app, &settings);
    schedule_drop_target_sync(app.handle().clone());
    features::pill::display_power::start_display_power_watch();
    if let Some(state) = app.try_state::<AppState>() {
        state.monitor.set_gpu(settings.monitor.selected_gpu_luid.clone());
        state.monitor.start(app.handle().clone());
    }
    features::taskbar::apply_for_settings(settings.transparent_taskbar);
    shortcuts::register_shortcuts(app.handle(), &settings)?;
    let _ = features::timer::uses_wall_clock();
    background::start_background_jobs(app.handle().clone());
    features::pill::fullscreen_watch::start_fullscreen_watch(app.handle().clone());
    features::pill::overlay::start_pointer_watch(app.handle().clone());
    watch_window(app.handle().clone());
    Ok(())
}

fn prepare_pill(app: &tauri::App, settings: &features::settings::types::AppSettings) {
    let Some(window) = app.get_webview_window("main") else {
        return;
    };
    if let Ok(hwnd) = window.hwnd() {
        apply_overlay_style(hwnd.0 as isize, true);
        features::pill::activate::install_no_steal_subclass(hwnd.0 as isize);
        features::clipboard::listen::start_clipboard_watch(hwnd.0 as isize);
    }
    place_pill(&window, settings, 108.0, 32.0);
    store_pill_hwnd(app, &window);
    if let Ok(hwnd) = window.hwnd() {
        features::pill::virtual_desktop::start_and_pin(hwnd.0 as isize);
    }
    features::pill::pointer_state::sync_from_window(&window);
    features::pill::memory::prefer_idle_memory(app.handle());
}

fn store_pill_hwnd(app: &tauri::App, window: &tauri::WebviewWindow) {
    let Ok(hwnd) = window.hwnd() else {
        return;
    };
    if let Some(state) = app.try_state::<AppState>() {
        *state.pill_hwnd.lock().expect("hwnd") = hwnd.0 as isize;
        crate::focus::set_pill_hwnd(hwnd.0 as isize);
    }
}

fn schedule_drop_target_sync(handle: tauri::AppHandle) {
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(1500));
        let hwnd = handle
            .try_state::<AppState>()
            .map(|state| *state.pill_hwnd.lock().expect("hwnd"))
            .unwrap_or(0);
        if hwnd != 0 {
            features::pill::win_drop_target::ensure_drop_targets(&handle, hwnd);
        }
    });
}

fn watch_window(handle: tauri::AppHandle) {
    let Some(window) = handle.get_webview_window("main") else {
        return;
    };
    window.on_window_event(move |event| {
        if matches!(
            event,
            tauri::WindowEvent::ScaleFactorChanged { .. } | tauri::WindowEvent::Moved(_)
        ) {
            crate::features::pill::rehome::rehome_if_needed(&handle);
        }
    });
}
