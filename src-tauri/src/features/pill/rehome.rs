use crate::features::pill::monitor_home::layout_changed;
use crate::features::pill::monitor_query::{
    monitor_signature, pill_is_home, pill_visible_on_any_monitor,
};
use crate::features::pill::placement::place_now;
use crate::features::settings::store::load_settings;
use std::sync::atomic::{AtomicBool, Ordering};
use tauri::Manager;

static PLACING: AtomicBool = AtomicBool::new(false);

pub fn run_placed(action: impl FnOnce()) {
    let already = PLACING.swap(true, Ordering::SeqCst);
    action();
    if !already {
        PLACING.store(false, Ordering::SeqCst);
    }
}

pub fn rehome_if_needed(app: &tauri::AppHandle) {
    if PLACING.swap(true, Ordering::SeqCst) {
        return;
    }
    rehome_inner(app);
    PLACING.store(false, Ordering::SeqCst);
}

fn rehome_inner(app: &tauri::AppHandle) {
    let Some(window) = app.get_webview_window("main") else {
        return;
    };
    if !window.is_visible().unwrap_or(false) {
        return;
    }
    let settings = load_settings(app);
    let scale = window.scale_factor().unwrap_or(1.0);
    let Ok(size) = window.inner_size() else {
        return;
    };
    let width = size.width as f64 / scale;
    let height = size.height as f64 / scale;
    let needs_home = layout_changed(&monitor_signature(&window))
        || !pill_visible_on_any_monitor(&window)
        || !pill_is_home(&window, &settings, width, height);
    if needs_home {
        place_now(&window, &settings, width, height);
        crate::features::pill::appbar::sync_for_window(&window, &settings, false);
    }
}
