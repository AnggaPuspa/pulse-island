// Adaptive global cursor hover tracker, external-drag detector, and click-through controller.

use crate::app_state::AppState;
use crate::features::pill::{display_power, pointer_state, topmost_guard, window_style};
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager};

const TRACK_NEAR_MS: u64 = 40;
const TRACK_FAR_MS: u64 = 280;
const TRACK_STEP_MS: u64 = 20;
const APPROACH_SPEED_PX_PER_MS: f64 = 10.0;
const UNSEEN_SLEEP_MS: u64 = 500;
const NEAR_DRAG_GUARD_PX: f64 = 180.0;

static INSIDE_BEFORE: AtomicBool = AtomicBool::new(false);
static DRAG_BEFORE: AtomicBool = AtomicBool::new(false);

pub fn adaptive_poll_ms(expanded: bool, distance_px: f64) -> u64 {
    if expanded {
        return TRACK_NEAR_MS;
    }
    let steps = (distance_px.max(0.0) / APPROACH_SPEED_PX_PER_MS / TRACK_STEP_MS as f64).floor() as u64;
    (steps * TRACK_STEP_MS).clamp(TRACK_NEAR_MS, TRACK_FAR_MS)
}

pub fn should_click_through(is_collapsed: bool, inside_pill: bool, external_drag: bool) -> bool {
    is_collapsed && !inside_pill && !external_drag
}

pub fn evaluate_external_drag(button_down: bool, own_press: bool) -> bool {
    button_down && !own_press
}

pub fn remember_inside(inside: bool) {
    INSIDE_BEFORE.store(inside, Ordering::SeqCst);
}

pub fn start_hover_tracker(app: AppHandle) {
    thread::spawn(move || run_tracker_loop(app));
}

fn run_tracker_loop(app: AppHandle) {
    loop {
        if display_power::is_unseen() {
            thread::sleep(Duration::from_millis(UNSEEN_SLEEP_MS));
            continue;
        }
        let sleep_ms = tick_tracker(&app);
        thread::sleep(Duration::from_millis(sleep_ms));
    }
}

fn tick_tracker(app: &AppHandle) -> u64 {
    let Some((x, y, button_down)) = read_cursor_and_buttons() else {
        return TRACK_FAR_MS;
    };
    let hwnd = app
        .try_state::<AppState>()
        .map(|s| *s.pill_hwnd.lock().expect("hwnd"))
        .unwrap_or(0);
    if !button_down {
        pointer_state::set_own_press(false);
    }
    let external_drag = evaluate_external_drag(button_down, pointer_state::is_own_press());
    let prev_drag = DRAG_BEFORE.swap(external_drag, Ordering::SeqCst);
    if external_drag != prev_drag {
        pointer_state::set_external_drag(external_drag);
        if external_drag && hwnd != 0 {
            crate::features::pill::win_drop_target::ensure_drop_targets(app, hwnd);
        }
        let _ = app.emit("external-drag-changed", external_drag);
    }
    let inside_now = pointer_state::point_inside_pill(x, y);
    let distance = pointer_state::distance_to_pill(x, y);
    if external_drag && distance <= NEAR_DRAG_GUARD_PX && hwnd != 0 {
        topmost_guard::check_and_restore(hwnd);
    }
    if hwnd != 0 {
        let click_through = should_click_through(
            pointer_state::is_collapsed_phase(),
            inside_now,
            external_drag,
        );
        window_style::set_click_through(hwnd, click_through);
    }
    let inside_before = INSIDE_BEFORE.swap(inside_now, Ordering::SeqCst);
    if inside_now && !inside_before {
        display_power::mark_input_seen();
        let _ = app.emit("pill-pointer-enter", ());
    } else if !inside_now && inside_before {
        let _ = app.emit("pill-pointer-leave", ());
    }
    adaptive_poll_ms(pointer_state::is_overlay_open() || external_drag, distance)
}

#[cfg(windows)]
fn read_cursor_and_buttons() -> Option<(i32, i32, bool)> {
    use windows::Win32::Foundation::POINT;
    use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_LBUTTON, VK_RBUTTON};
    use windows::Win32::UI::WindowsAndMessaging::GetCursorPos;
    unsafe {
        let mut pt = POINT::default();
        if GetCursorPos(&mut pt).is_err() {
            return None;
        }
        let left = (GetAsyncKeyState(VK_LBUTTON.0 as i32) as u16 & 0x8000) != 0;
        let right = (GetAsyncKeyState(VK_RBUTTON.0 as i32) as u16 & 0x8000) != 0;
        Some((pt.x, pt.y, left || right))
    }
}

#[cfg(not(windows))]
fn read_cursor_and_buttons() -> Option<(i32, i32, bool)> {
    None
}

#[cfg(test)]
mod tests {
    use super::{adaptive_poll_ms, evaluate_external_drag, should_click_through};

    #[test]
    fn computes_adaptive_interval_in_20ms_steps() {
        assert_eq!(adaptive_poll_ms(true, 1000.0), 40);
        assert_eq!(adaptive_poll_ms(false, 0.0), 40);
        assert_eq!(adaptive_poll_ms(false, 400.0), 40);
        assert_eq!(adaptive_poll_ms(false, 1000.0), 100);
        assert_eq!(adaptive_poll_ms(false, 5000.0), 280);
    }

    #[test]
    fn enables_click_through_only_when_collapsed_outside_and_not_dragging() {
        assert!(should_click_through(true, false, false));
        assert!(!should_click_through(true, true, false));
        assert!(!should_click_through(true, false, true));
        assert!(!should_click_through(false, false, false));
    }

    #[test]
    fn detects_external_drag_when_button_held_outside_pill() {
        assert!(evaluate_external_drag(true, false));
        assert!(!evaluate_external_drag(true, true));
        assert!(!evaluate_external_drag(false, false));
    }
}
