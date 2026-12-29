use crate::features::pill::appbar_rules::{effective_top_offset, is_notch_style};
use crate::features::pill::chrome_metrics::{
    compute_notch_chrome_metrics, compute_physical_chrome_metrics,
};
use crate::features::pill::monitor_home::pill_position;
use crate::features::pill::monitor_query::{home_monitor, screen_box};
use crate::features::pill::overlay::set_overlay_phase;
use crate::features::pill::pointer_state;
use crate::features::pill::rehome::run_placed;
use crate::features::pill::window_style;
use crate::features::settings::types::AppSettings;
use std::sync::atomic::{AtomicBool, Ordering};
use tauri::{Manager, PhysicalPosition, PhysicalSize, WebviewWindow};

static PILL_READY: AtomicBool = AtomicBool::new(false);
static LAST_NOTCH: AtomicBool = AtomicBool::new(true);

pub fn is_pill_ready() -> bool {
    PILL_READY.load(Ordering::SeqCst)
}

pub fn place_pill(window: &WebviewWindow, settings: &AppSettings, width: f64, height: f64) {
    run_placed(|| place_now(window, settings, width, height));
}

pub(crate) fn place_now(window: &WebviewWindow, settings: &AppSettings, width: f64, height: f64) {
    let Some(monitor) = home_monitor(window) else {
        return;
    };
    let screen = screen_box(&monitor);
    let notch = is_notch_style(&settings.island_style);
    LAST_NOTCH.store(notch, Ordering::SeqCst);
    let offset = effective_top_offset(&settings.island_style, settings.top_offset_px);
    let metrics = compute_physical_chrome_metrics(width, height, screen.scale);
    let point = pill_position(screen, width, height, &settings.anchor, offset);
    pointer_state::remember_logical_size(width, height);
    let _ = window.set_size(PhysicalSize::new(metrics.width.max(1) as u32, metrics.height.max(1) as u32));
    let _ = window.set_position(PhysicalPosition::new(point.x, point.y));
    place_native_atomic(window, point.x, point.y, metrics.width, metrics.height);
    apply_native_chrome(window, width, height, screen.scale, true, notch);
    pointer_state::sync_from_window(window);
}

fn apply_native_chrome(
    window: &WebviewWindow,
    width: f64,
    height: f64,
    scale: f64,
    no_activate: bool,
    is_notch: bool,
) {
    if let Ok(hwnd) = window.hwnd() {
        let metrics = if is_notch {
            compute_notch_chrome_metrics(width, height, scale)
        } else {
            compute_physical_chrome_metrics(width, height, scale)
        };
        window_style::apply_overlay_style(hwnd.0 as isize, no_activate);
        crate::features::pill::activate::install_no_steal_subclass(hwnd.0 as isize);
        window_style::hide_resize_borders(hwnd.0 as isize);
        if is_notch {
            window_style::apply_notch_region(hwnd.0 as isize, metrics.width, metrics.height, metrics.corner_px);
        } else {
            window_style::apply_round_region(hwnd.0 as isize, metrics.width, metrics.height, metrics.corner_px);
        }
    }
}

fn place_native_atomic(window: &WebviewWindow, x: i32, y: i32, width: i32, height: i32) {
    #[cfg(windows)]
    {
        use windows::Win32::Foundation::HWND;
        use windows::Win32::UI::WindowsAndMessaging::{SetWindowPos, HWND_TOPMOST, SWP_NOACTIVATE};
        if let Ok(hwnd) = window.hwnd() {
            unsafe {
                let _ = SetWindowPos(
                    HWND(hwnd.0),
                    Some(HWND_TOPMOST),
                    x,
                    y,
                    width,
                    height,
                    SWP_NOACTIVATE,
                );
            }
        }
    }
    #[cfg(not(windows))]
    {
        let _ = (window, x, y, width, height);
    }
}

pub fn apply_phase_window(
    app: &tauri::AppHandle,
    settings: &AppSettings,
    phase: &str,
    width: f64,
    height: f64,
    tab: Option<&str>,
) {
    let Some(window) = app.get_webview_window("main") else {
        return;
    };
    PILL_READY.store(true, Ordering::SeqCst);
    set_overlay_phase(app, phase);
    pointer_state::set_shelf_tab(tab == Some("shelf"));
    let should_hide = phase == "hidden"
        || settings.do_not_disturb
        || crate::features::pill::fullscreen::is_fullscreen_busy();
    if should_hide {
        let _ = window.hide();
        pointer_state::set_visible(false);
        if let Ok(hwnd) = window.hwnd() {
            window_style::set_click_through(hwnd.0 as isize, false);
        }
        return;
    }
    place_pill(&window, settings, width, height);
    let _ = window.show();
    apply_phase_focus(&window, phase, width, height);
    if let Ok(hwnd) = window.hwnd() {
        window_style::raise_topmost(hwnd.0 as isize);
        crate::features::pill::win_drop_target::ensure_drop_targets(app, hwnd.0 as isize);
        if phase == "panel" || phase == "note" {
            window_style::set_click_through(hwnd.0 as isize, false);
        }
        crate::features::pill::virtual_desktop::ensure_pinned(hwnd.0 as isize);
    }
    pointer_state::sync_from_window(&window);
}

fn apply_phase_focus(window: &WebviewWindow, phase: &str, width: f64, height: f64) {
    let note = phase == "note";
    let panel_keys = phase == "panel" && crate::features::pill::activate::allow_activate();
    let interactive = note || panel_keys;
    if phase != "panel" {
        crate::features::pill::activate::set_allow_activate(note);
    }
    let _ = window.set_focusable(interactive);
    let scale = home_monitor(window)
        .map(|monitor| monitor.scale_factor())
        .unwrap_or(1.0);
    let notch = LAST_NOTCH.load(Ordering::SeqCst);
    apply_native_chrome(window, width, height, scale, !interactive, notch);
    // Tauri can clear WS_EX_NOACTIVATE after set_focusable; reapply overlay chrome.
    apply_native_chrome(window, width, height, scale, !interactive, notch);
    if note {
        crate::focus::remember_foreground();
        let _ = window.set_focus();
    }
}

pub fn allow_overlay_focus(app: &tauri::AppHandle) {
    let Some(window) = app.get_webview_window("main") else {
        return;
    };
    crate::focus::remember_foreground();
    crate::features::pill::activate::set_allow_activate(true);
    let _ = window.set_focusable(true);
    let (width, height) = pointer_state::last_logical_size();
    let scale = home_monitor(&window)
        .map(|monitor| monitor.scale_factor())
        .unwrap_or(1.0);
    let notch = LAST_NOTCH.load(Ordering::SeqCst);
    apply_native_chrome(&window, width, height, scale, false, notch);
    apply_native_chrome(&window, width, height, scale, false, notch);
    let _ = window.set_focus();
}
