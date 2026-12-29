use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU8, Ordering};

const PHASE_HIDDEN: u8 = 0;
const PHASE_IDLE: u8 = 1;
const PHASE_COMPACT: u8 = 2;
const PHASE_PEEK: u8 = 3;
const PHASE_NOTE: u8 = 4;
const PHASE_PANEL: u8 = 5;

static PILL_VISIBLE: AtomicBool = AtomicBool::new(false);
static PILL_LEFT: AtomicI32 = AtomicI32::new(0);
static PILL_TOP: AtomicI32 = AtomicI32::new(0);
static PILL_RIGHT: AtomicI32 = AtomicI32::new(0);
static PILL_BOTTOM: AtomicI32 = AtomicI32::new(0);
static OVERLAY_PHASE: AtomicU8 = AtomicU8::new(PHASE_IDLE);
static SHELF_TAB_ACTIVE: AtomicBool = AtomicBool::new(false);
static OWN_PRESS: AtomicBool = AtomicBool::new(false);
static EXTERNAL_DRAG: AtomicBool = AtomicBool::new(false);
static LAST_LOGICAL_W: AtomicI32 = AtomicI32::new(108);
static LAST_LOGICAL_H: AtomicI32 = AtomicI32::new(32);

pub fn sync_phase(phase: &str) {
    let encoded = match phase {
        "hidden" => PHASE_HIDDEN,
        "idle" => PHASE_IDLE,
        "compact" => PHASE_COMPACT,
        "peek" => PHASE_PEEK,
        "note" => PHASE_NOTE,
        "panel" => PHASE_PANEL,
        _ => PHASE_IDLE,
    };
    OVERLAY_PHASE.store(encoded, Ordering::SeqCst);
}

pub fn sync_rect(visible: bool, left: i32, top: i32, right: i32, bottom: i32) {
    PILL_LEFT.store(left, Ordering::Release);
    PILL_TOP.store(top, Ordering::Release);
    PILL_RIGHT.store(right, Ordering::Release);
    PILL_BOTTOM.store(bottom, Ordering::Release);
    PILL_VISIBLE.store(visible, Ordering::Release);
}

pub fn set_visible(visible: bool) {
    PILL_VISIBLE.store(visible, Ordering::Release);
}

pub fn set_shelf_tab(active: bool) {
    SHELF_TAB_ACTIVE.store(active, Ordering::SeqCst);
}

pub fn is_shelf_tab() -> bool {
    SHELF_TAB_ACTIVE.load(Ordering::SeqCst)
}

pub fn set_own_press(own: bool) {
    OWN_PRESS.store(own, Ordering::SeqCst);
}

pub fn is_own_press() -> bool {
    OWN_PRESS.load(Ordering::SeqCst)
}

pub fn set_external_drag(dragging: bool) {
    EXTERNAL_DRAG.store(dragging, Ordering::SeqCst);
}

pub fn is_external_drag() -> bool {
    EXTERNAL_DRAG.load(Ordering::SeqCst)
}

pub fn remember_logical_size(width: f64, height: f64) {
    LAST_LOGICAL_W.store(width.round().max(1.0) as i32, Ordering::SeqCst);
    LAST_LOGICAL_H.store(height.round().max(1.0) as i32, Ordering::SeqCst);
}

pub fn last_logical_size() -> (f64, f64) {
    (
        LAST_LOGICAL_W.load(Ordering::SeqCst) as f64,
        LAST_LOGICAL_H.load(Ordering::SeqCst) as f64,
    )
}

pub fn sync_from_window(window: &tauri::WebviewWindow) {
    #[cfg(windows)]
    {
        if let Ok(hwnd) = window.hwnd() {
            sync_from_hwnd(hwnd.0 as isize);
        }
    }
    #[cfg(not(windows))]
    {
        let _ = window;
    }
}

pub fn sync_from_hwnd(hwnd_raw: isize) {
    #[cfg(windows)]
    {
        use windows::Win32::Foundation::{HWND, RECT};
        use windows::Win32::UI::WindowsAndMessaging::{GetWindowRect, IsWindowVisible};
        if hwnd_raw == 0 {
            set_visible(false);
            return;
        }
        unsafe {
            let hwnd = HWND(hwnd_raw as *mut _);
            if !IsWindowVisible(hwnd).as_bool() {
                set_visible(false);
                return;
            }
            let mut rect = RECT::default();
            if GetWindowRect(hwnd, &mut rect).is_err() {
                set_visible(false);
                return;
            }
            sync_rect(true, rect.left, rect.top, rect.right, rect.bottom);
        }
    }
    #[cfg(not(windows))]
    {
        let _ = hwnd_raw;
    }
}

pub fn point_inside_pill(x: i32, y: i32) -> bool {
    if !PILL_VISIBLE.load(Ordering::Acquire) {
        return false;
    }
    let left = PILL_LEFT.load(Ordering::Acquire);
    let top = PILL_TOP.load(Ordering::Acquire);
    let right = PILL_RIGHT.load(Ordering::Acquire);
    let bottom = PILL_BOTTOM.load(Ordering::Acquire);
    x >= left && x <= right && y >= top && y <= bottom
}

pub fn distance_to_pill(x: i32, y: i32) -> f64 {
    if !PILL_VISIBLE.load(Ordering::Acquire) {
        return 9999.0;
    }
    let left = PILL_LEFT.load(Ordering::Acquire);
    let top = PILL_TOP.load(Ordering::Acquire);
    let right = PILL_RIGHT.load(Ordering::Acquire);
    let bottom = PILL_BOTTOM.load(Ordering::Acquire);
    let dx = (left - x).max(0).max(x - right) as f64;
    let dy = (top - y).max(0).max(y - bottom) as f64;
    (dx * dx + dy * dy).sqrt()
}

pub fn is_overlay_open() -> bool {
    matches!(OVERLAY_PHASE.load(Ordering::SeqCst), PHASE_PANEL | PHASE_NOTE)
}

pub fn is_collapsed_phase() -> bool {
    matches!(
        OVERLAY_PHASE.load(Ordering::SeqCst),
        PHASE_IDLE | PHASE_COMPACT | PHASE_PEEK
    )
}

pub fn is_compact_phase() -> bool {
    matches!(OVERLAY_PHASE.load(Ordering::SeqCst), PHASE_IDLE | PHASE_COMPACT)
}

#[cfg(test)]
mod tests {
    use super::{
        distance_to_pill, is_collapsed_phase, is_compact_phase, is_overlay_open,
        point_inside_pill, remember_logical_size, last_logical_size, sync_phase, sync_rect,
    };

    #[test]
    fn tracks_overlay_phases_rect_and_distance() {
        sync_phase("hidden");
        assert!(!is_overlay_open() && !is_compact_phase() && !is_collapsed_phase());
        sync_phase("idle");
        assert!(!is_overlay_open() && is_compact_phase() && is_collapsed_phase());
        sync_phase("compact");
        assert!(!is_overlay_open() && is_compact_phase() && is_collapsed_phase());
        sync_phase("peek");
        assert!(!is_overlay_open() && !is_compact_phase() && is_collapsed_phase());
        sync_phase("note");
        assert!(is_overlay_open() && !is_compact_phase() && !is_collapsed_phase());
        sync_phase("panel");
        assert!(is_overlay_open() && !is_compact_phase() && !is_collapsed_phase());

        sync_rect(true, 100, 10, 300, 60);
        assert!(point_inside_pill(100, 10));
        assert!(point_inside_pill(200, 35));
        assert!(!point_inside_pill(99, 35));
        assert!((distance_to_pill(200, 35) - 0.0).abs() < 0.01);
        assert!((distance_to_pill(330, 100) - 50.0).abs() < 0.01);

        sync_rect(false, 100, 10, 300, 60);
        assert!(!point_inside_pill(200, 35));

        remember_logical_size(400.0, 280.0);
        assert_eq!(last_logical_size(), (400.0, 280.0));
    }
}
