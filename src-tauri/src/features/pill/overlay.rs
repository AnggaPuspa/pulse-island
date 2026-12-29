use crate::app_state::AppState;
use tauri::{AppHandle, Manager};

pub fn set_overlay_phase(app: &AppHandle, phase: &str) {
    if let Some(state) = app.try_state::<AppState>() {
        *state.overlay_phase.lock().expect("overlay") = phase.to_string();
    }
    crate::features::pill::pointer_state::sync_phase(phase);
    crate::features::pill::memory::sync_memory_for_phase(app, phase);
}

pub fn start_pointer_watch(app: AppHandle) {
    crate::features::pill::pointer_hook::start_pointer_watch(app);
}

pub fn cursor_over_pill(app: &AppHandle) -> bool {
    let inside = cursor_inside_pill(app);
    crate::features::pill::pointer_hook::remember_cursor_inside(inside);
    inside
}

fn cursor_inside_pill(app: &AppHandle) -> bool {
    !cursor_outside_pill(app)
}

#[cfg(windows)]
fn cursor_outside_pill(app: &AppHandle) -> bool {
    use windows::Win32::Foundation::{HWND, POINT, RECT};
    use windows::Win32::UI::WindowsAndMessaging::{GetCursorPos, GetWindowRect, IsWindowVisible};
    let Some(state) = app.try_state::<AppState>() else {
        return true;
    };
    let raw = *state.pill_hwnd.lock().expect("hwnd");
    if raw == 0 {
        return true;
    }
    unsafe {
        let hwnd = HWND(raw as *mut _);
        if !IsWindowVisible(hwnd).as_bool() {
            return true;
        }
        let mut point = POINT::default();
        let mut rect = RECT::default();
        if GetCursorPos(&mut point).is_err() || GetWindowRect(hwnd, &mut rect).is_err() {
            return true;
        }
        point.x < rect.left || point.x > rect.right || point.y < rect.top || point.y > rect.bottom
    }
}

#[cfg(not(windows))]
fn cursor_outside_pill(_app: &AppHandle) -> bool {
    true
}
