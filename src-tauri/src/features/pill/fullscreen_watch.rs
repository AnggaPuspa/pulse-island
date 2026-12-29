// Event-driven fullscreen and Z-order guard using SetWinEventHook.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::OnceLock;
use tauri::{AppHandle, Manager};

static APP: OnceLock<AppHandle> = OnceLock::new();
static CHECK_SCHEDULED: AtomicBool = AtomicBool::new(false);

pub fn start_fullscreen_watch(app: AppHandle) {
    let _ = APP.set(app);
    #[cfg(windows)]
    std::thread::spawn(run_event_loop);
}

#[cfg(windows)]
fn run_event_loop() {
    use windows::Win32::UI::Accessibility::SetWinEventHook;
    use windows::Win32::UI::WindowsAndMessaging::{
        DispatchMessageW, GetMessageW, TranslateMessage, EVENT_OBJECT_REORDER, EVENT_OBJECT_SHOW,
        EVENT_SYSTEM_DESKTOPSWITCH, EVENT_SYSTEM_FOREGROUND, MSG, WINEVENT_OUTOFCONTEXT,
    };
    unsafe {
        let _ = SetWinEventHook(
            EVENT_SYSTEM_FOREGROUND,
            EVENT_SYSTEM_FOREGROUND,
            None,
            Some(on_win_event),
            0,
            0,
            WINEVENT_OUTOFCONTEXT,
        );
        let _ = SetWinEventHook(
            EVENT_SYSTEM_DESKTOPSWITCH,
            EVENT_SYSTEM_DESKTOPSWITCH,
            None,
            Some(on_win_event),
            0,
            0,
            WINEVENT_OUTOFCONTEXT,
        );
        let _ = SetWinEventHook(
            EVENT_OBJECT_SHOW,
            EVENT_OBJECT_REORDER,
            None,
            Some(on_win_event),
            0,
            0,
            WINEVENT_OUTOFCONTEXT,
        );
        let mut message = MSG::default();
        while GetMessageW(&mut message, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&message);
            DispatchMessageW(&message);
        }
    }
}

#[cfg(windows)]
unsafe extern "system" fn on_win_event(
    _hook: windows::Win32::UI::Accessibility::HWINEVENTHOOK,
    event: u32,
    _hwnd: windows::Win32::Foundation::HWND,
    object: i32,
    _child: i32,
    _thread: u32,
    _time: u32,
) {
    use windows::Win32::UI::WindowsAndMessaging::{EVENT_OBJECT_REORDER, EVENT_OBJECT_SHOW, OBJID_WINDOW};
    if (event == EVENT_OBJECT_SHOW || event == EVENT_OBJECT_REORDER) && object != OBJID_WINDOW.0 {
        return;
    }
    if crate::features::pill::display_power::is_unseen() {
        return;
    }
    let Some(app) = APP.get() else {
        return;
    };
    if CHECK_SCHEDULED.swap(true, Ordering::SeqCst) {
        return;
    }
    let handle = app.clone();
    let _ = app.run_on_main_thread(move || {
        CHECK_SCHEDULED.store(false, Ordering::SeqCst);
        crate::background::tick_fullscreen(&handle);
        if let Some(state) = handle.try_state::<crate::app_state::AppState>() {
            let hwnd = *state.pill_hwnd.lock().expect("hwnd");
            crate::features::pill::topmost_guard::check_and_restore(hwnd);
        }
    });
}
