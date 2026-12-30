use crate::app_state::AppState;
use crate::background;
use crate::features;
use crate::features::agent_activity::hook_server::start_hook_server;
use crate::features::agent_activity::pending::PendingBroker;
use crate::features::agent_activity::pipe_server::start_pipe_server;
use crate::features::agent_activity::session_store::SessionStore;
use crate::features::pill::placement::place_pill;
use crate::features::pill::window_style::apply_overlay_style;
use crate::features::settings::store::load_settings;
use crate::shortcuts;
use std::sync::Arc;
use tauri::Manager;

pub fn boot_app(
    app: &mut tauri::App,
    sessions: Arc<SessionStore>,
    broker: Arc<PendingBroker>,
) -> Result<(), Box<dyn std::error::Error>> {
    let settings = load_settings(app.handle());
    start_hook_server(settings.hook_port, sessions.clone(), app.handle().clone());
    start_pipe_server(sessions, broker, app.handle().clone());
    features::media::worker::start_media_worker(app.handle().clone());
    features::clipboard::image_store::prune_unreferenced_images(app.handle(), &[]);
    prepare_pill(app, &settings);
    schedule_drop_target_sync(app.handle().clone());
    features::pill::display_power::start_display_power_watch();
    if let Some(state) = app.try_state::<AppState>() {
        state.monitor.set_gpu(settings.monitor.selected_gpu_luid.clone());
        state.monitor.start(app.handle().clone());
        if let Ok(data_dir) = app.path().app_data_dir() {
            let _ = std::fs::create_dir_all(&data_dir);
            let _ = std::fs::write(
                data_dir.join("boot.log"),
                format!("boot_at={} autostart={}\n", chrono::Local::now().to_rfc3339(), settings.launch_at_startup),
            );
            let _ = state.planner.init_and_start(app.handle().clone(), &data_dir);
            state.notices.start(app.handle().clone(), data_dir);
        }
    }
    features::taskbar::apply_for_settings(settings.transparent_taskbar);
    features::settings::autostart::sync_for_settings(settings.launch_at_startup);
    let _ = shortcuts::register_shortcuts(app.handle(), &settings);
    let _ = features::timer::uses_wall_clock();
    background::start_background_jobs(app.handle().clone());
    features::pill::fullscreen_watch::start_fullscreen_watch(app.handle().clone());
    features::pill::overlay::start_pointer_watch(app.handle().clone());
    watch_window(app.handle().clone());
    schedule_post_boot_sync(app.handle().clone());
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
    place_pill(&window, settings, 185.0, 32.0);
    features::pill::appbar::sync_for_window(&window, settings, false);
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

fn schedule_post_boot_sync(handle: tauri::AppHandle) {
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(3500));
        let settings = load_settings(&handle);
        if let Some(window) = handle.get_webview_window("main") {
            let busy = settings.do_not_disturb || features::pill::fullscreen::is_fullscreen_busy();
            features::pill::appbar::sync_for_window(&window, &settings, busy);
            if !busy {
                let (w, h) = features::pill::pointer_state::last_logical_size();
                place_pill(&window, &settings, w.max(185.0), h.max(32.0));
                let _ = window.show();
                if let Ok(hwnd) = window.hwnd() {
                    features::pill::window_style::raise_topmost(hwnd.0 as isize);
                }
            }
        }
        features::taskbar::apply_for_settings(settings.transparent_taskbar);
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
