use crate::app_state::AppState;
use crate::features::pill::{hover_tracker, pointer_state};
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};
use std::sync::mpsc::{self, Receiver, SyncSender};
use std::sync::OnceLock;
use std::thread;
use tauri::{AppHandle, Emitter, Manager};

const HOOK_CHANNEL_CAPACITY: usize = 64;
#[cfg(windows)]
const VK_ESCAPE: u32 = 0x1B;
#[cfg_attr(not(windows), allow(dead_code))]
const OUTSIDE_DRAG_THRESHOLD_PX: i32 = 6;

#[derive(Clone, Copy, Debug)]
enum PointerAction {
    RememberForeign,
    CloseOverlay,
    PillClick,
}

static HOOK_TX: OnceLock<SyncSender<PointerAction>> = OnceLock::new();
static CLICK_BEFORE: AtomicBool = AtomicBool::new(false);
static OUTSIDE_SHELF_PRESS: AtomicBool = AtomicBool::new(false);
static OUTSIDE_PRESS_X: AtomicI32 = AtomicI32::new(0);
static OUTSIDE_PRESS_Y: AtomicI32 = AtomicI32::new(0);

pub fn start_pointer_watch(app: AppHandle) {
    if let Some(state) = app.try_state::<AppState>() {
        let hwnd = *state.pill_hwnd.lock().expect("hwnd");
        pointer_state::sync_from_hwnd(hwnd);
    }
    hover_tracker::remember_inside(crate::features::pill::overlay::cursor_over_pill(&app));
    let (tx, rx) = mpsc::sync_channel(HOOK_CHANNEL_CAPACITY);
    let _ = HOOK_TX.set(tx);
    let dispatch_app = app.clone();
    thread::spawn(move || run_dispatcher(dispatch_app, rx));
    thread::spawn(run_hook_loop);
    hover_tracker::start_hover_tracker(app);
}

pub fn remember_cursor_inside(inside: bool) {
    hover_tracker::remember_inside(inside);
}

fn dispatch(action: PointerAction) {
    if let Some(tx) = HOOK_TX.get() {
        let _ = tx.try_send(action);
    }
}

fn run_dispatcher(app: AppHandle, rx: Receiver<PointerAction>) {
    while let Ok(action) = rx.recv() {
        match action {
            PointerAction::RememberForeign => crate::focus::remember_foreground(),
            PointerAction::CloseOverlay => {
                if overlay_open(&app) && !pointer_state::is_external_drag() {
                    let _ = app.emit("close-overlay", ());
                }
            }
            PointerAction::PillClick => {
                crate::focus::remember_foreground();
                let _ = app.emit("pill-click", ());
            }
        }
    }
}

fn run_hook_loop() {
    #[cfg(windows)]
    unsafe {
        use windows::Win32::UI::WindowsAndMessaging::{
            DispatchMessageW, GetMessageW, SetWindowsHookExW, TranslateMessage, MSG, WH_KEYBOARD_LL,
            WH_MOUSE_LL,
        };
        let _ = SetWindowsHookExW(WH_MOUSE_LL, Some(mouse_proc), None, 0);
        let _ = SetWindowsHookExW(WH_KEYBOARD_LL, Some(keyboard_proc), None, 0);
        let mut message = MSG::default();
        while GetMessageW(&mut message, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&message);
            DispatchMessageW(&message);
        }
    }
}

#[cfg(windows)]
unsafe extern "system" fn mouse_proc(
    code: i32,
    wparam: windows::Win32::Foundation::WPARAM,
    lparam: windows::Win32::Foundation::LPARAM,
) -> windows::Win32::Foundation::LRESULT {
    use windows::Win32::UI::WindowsAndMessaging::{
        CallNextHookEx, MSLLHOOKSTRUCT, WM_LBUTTONDOWN, WM_LBUTTONUP,
    };
    if code >= 0 {
        let info = unsafe { *(lparam.0 as *const MSLLHOOKSTRUCT) };
        match wparam.0 as u32 {
            WM_LBUTTONDOWN => handle_press(info.pt.x, info.pt.y),
            WM_LBUTTONUP => handle_release(info.pt.x, info.pt.y),
            _ => {}
        }
    }
    unsafe { CallNextHookEx(None, code, wparam, lparam) }
}

#[cfg(windows)]
unsafe extern "system" fn keyboard_proc(
    code: i32,
    wparam: windows::Win32::Foundation::WPARAM,
    lparam: windows::Win32::Foundation::LPARAM,
) -> windows::Win32::Foundation::LRESULT {
    use windows::Win32::UI::WindowsAndMessaging::{
        CallNextHookEx, KBDLLHOOKSTRUCT, WM_KEYDOWN, WM_SYSKEYDOWN,
    };
    if code >= 0 && (wparam.0 as u32 == WM_KEYDOWN || wparam.0 as u32 == WM_SYSKEYDOWN) {
        let key = unsafe { *(lparam.0 as *const KBDLLHOOKSTRUCT) };
        if key.vkCode == VK_ESCAPE && pointer_state::is_overlay_open() {
            dispatch(PointerAction::CloseOverlay);
        }
    }
    unsafe { CallNextHookEx(None, code, wparam, lparam) }
}

#[cfg_attr(not(windows), allow(dead_code))]
fn handle_press(x: i32, y: i32) {
    let inside_now = pointer_state::point_inside_pill(x, y);
    if inside_now {
        pointer_state::set_own_press(true);
        CLICK_BEFORE.store(true, Ordering::SeqCst);
        OUTSIDE_SHELF_PRESS.store(false, Ordering::SeqCst);
        return;
    }
    pointer_state::set_own_press(false);
    let open = pointer_state::is_overlay_open();
    if !open {
        dispatch(PointerAction::RememberForeign);
        return;
    }
    // While Shelf is open, defer outside-click dismiss until button release so starting
    // a file drag in Explorer does not collapse the drop target.
    if pointer_state::is_shelf_tab() {
        OUTSIDE_PRESS_X.store(x, Ordering::SeqCst);
        OUTSIDE_PRESS_Y.store(y, Ordering::SeqCst);
        OUTSIDE_SHELF_PRESS.store(true, Ordering::SeqCst);
        return;
    }
    dispatch(PointerAction::CloseOverlay);
}

#[cfg_attr(not(windows), allow(dead_code))]
fn handle_release(x: i32, y: i32) {
    let inside_now = pointer_state::point_inside_pill(x, y);
    let click_before = CLICK_BEFORE.swap(false, Ordering::SeqCst);
    pointer_state::set_own_press(false);
    if click_before && inside_now && pointer_state::is_compact_phase() {
        dispatch(PointerAction::PillClick);
    }
    if OUTSIDE_SHELF_PRESS.swap(false, Ordering::SeqCst) && !inside_now {
        let dx = (x - OUTSIDE_PRESS_X.load(Ordering::SeqCst)).abs();
        let dy = (y - OUTSIDE_PRESS_Y.load(Ordering::SeqCst)).abs();
        if dx.max(dy) <= OUTSIDE_DRAG_THRESHOLD_PX && pointer_state::is_overlay_open() {
            dispatch(PointerAction::CloseOverlay);
        }
    }
}

fn overlay_open(app: &AppHandle) -> bool {
    app.try_state::<AppState>()
        .map(|state| state.overlay_open())
        .unwrap_or(false)
}
