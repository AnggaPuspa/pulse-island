// Hidden sentinel window owning a Win32 top AppBar so maximized windows stop below the island.

use super::appbar_rules::{
    compute_appbar_rect, reserved_strip_logical_px, should_register_appbar, AppBarRect,
};
use super::monitor_query::{home_monitor, screen_box};
use crate::features::settings::types::AppSettings;
use tauri::WebviewWindow;

#[cfg(windows)]
mod win_impl {
    use super::AppBarRect;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Condvar, Mutex, OnceLock};
    use std::time::Duration;
    use windows::core::w;
    use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, RECT, WPARAM};
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::UI::Shell::{
        SHAppBarMessage, ABE_TOP, ABM_NEW, ABM_QUERYPOS, ABM_REMOVE, ABM_SETPOS, ABN_POSCHANGED,
        APPBARDATA,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetMessageW,
        PostMessageW, PostQuitMessage, RegisterClassW, SendMessageTimeoutW, TranslateMessage, MSG,
        SMTO_ABORTIFHUNG, WM_APP, WNDCLASSW, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
        WS_EX_TRANSPARENT, WS_POPUP,
    };

    const WM_APPBAR_CALLBACK: u32 = WM_APP + 10;
    const WM_APPBAR_SYNC: u32 = WM_APP + 11;
    const WM_APPBAR_SHUTDOWN: u32 = WM_APP + 12;

    #[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
    struct AppBarTarget {
        active: bool,
        rect: AppBarRect,
    }

    static TARGET: Mutex<AppBarTarget> = Mutex::new(AppBarTarget {
        active: false,
        rect: AppBarRect { left: 0, top: 0, right: 0, bottom: 0, height: 0 },
    });
    static LAST_SENT: Mutex<Option<AppBarTarget>> = Mutex::new(None);
    static REGISTERED: AtomicBool = AtomicBool::new(false);
    static SENTINEL_READY: OnceLock<(Mutex<isize>, Condvar)> = OnceLock::new();
    static THREAD_STARTED: OnceLock<()> = OnceLock::new();

    fn sentinel_slot() -> &'static (Mutex<isize>, Condvar) {
        SENTINEL_READY.get_or_init(|| (Mutex::new(0), Condvar::new()))
    }

    fn ensure_sentinel_hwnd() -> isize {
        THREAD_STARTED.get_or_init(|| { std::thread::spawn(run_message_loop); });
        let (lock, cvar) = sentinel_slot();
        let guard = lock.lock().expect("sentinel");
        if *guard != 0 { return *guard; }
        let (guard, _) = cvar
            .wait_timeout_while(guard, Duration::from_millis(500), |h| *h == 0)
            .expect("sentinel wait");
        *guard
    }

    pub fn sync(active: bool, rect: AppBarRect) {
        let next = AppBarTarget { active, rect };
        let current_hwnd = *sentinel_slot().0.lock().expect("sentinel");
        if !active && current_hwnd == 0 { return; }
        let hwnd_raw = if active { ensure_sentinel_hwnd() } else { current_hwnd };
        if hwnd_raw == 0 { return; }
        {
            let mut last = LAST_SENT.lock().expect("last appbar");
            if *last == Some(next) && (!active || REGISTERED.load(Ordering::SeqCst)) { return; }
            *last = Some(next);
        }
        *TARGET.lock().expect("appbar target") = next;
        unsafe {
            let _ = PostMessageW(Some(HWND(hwnd_raw as *mut _)), WM_APPBAR_SYNC, WPARAM(0), LPARAM(0));
        }
    }

    pub fn shutdown() {
        let hwnd_raw = *sentinel_slot().0.lock().expect("sentinel");
        if hwnd_raw == 0 { return; }
        unsafe {
            let _ = SendMessageTimeoutW(
                HWND(hwnd_raw as *mut _), WM_APPBAR_SHUTDOWN, WPARAM(0), LPARAM(0),
                SMTO_ABORTIFHUNG, 500, None,
            );
        }
        *sentinel_slot().0.lock().expect("sentinel") = 0;
        *LAST_SENT.lock().expect("last appbar") = None;
    }

    fn run_message_loop() {
        unsafe {
            let class_name = w!("PulseIslandAppBarSentinel");
            let hinst: HINSTANCE = GetModuleHandleW(None).unwrap_or_default().into();
            let wc = WNDCLASSW {
                lpfnWndProc: Some(appbar_wnd_proc),
                hInstance: hinst,
                lpszClassName: class_name,
                ..Default::default()
            };
            let _ = RegisterClassW(&wc);
            let ex = WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TRANSPARENT;
            let Ok(hwnd) = CreateWindowExW(ex, class_name, w!(""), WS_POPUP, 0, 0, 0, 0, None, None, Some(hinst), None) else {
                return;
            };
            if hwnd.0.is_null() { return; }
            {
                let (lock, cvar) = sentinel_slot();
                *lock.lock().expect("sentinel") = hwnd.0 as isize;
                cvar.notify_all();
            }
            let mut msg = MSG::default();
            while GetMessageW(&mut msg, None, 0, 0).as_bool() {
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
            remove_appbar(hwnd);
            let _ = DestroyWindow(hwnd);
        }
    }

    unsafe extern "system" fn appbar_wnd_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
        match msg {
            WM_APPBAR_SYNC => {
                let target = *TARGET.lock().expect("appbar target");
                if target.active { register_and_position(hwnd, target.rect); } else { remove_appbar(hwnd); }
                LRESULT(0)
            }
            WM_APPBAR_CALLBACK => {
                if wparam.0 as u32 == ABN_POSCHANGED && REGISTERED.load(Ordering::SeqCst) {
                    let target = *TARGET.lock().expect("appbar target");
                    if target.active { apply_appbar_pos(hwnd, target.rect); }
                }
                LRESULT(0)
            }
            WM_APPBAR_SHUTDOWN => {
                remove_appbar(hwnd);
                PostQuitMessage(0);
                LRESULT(0)
            }
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    }

    unsafe fn base_data(hwnd: HWND) -> APPBARDATA {
        APPBARDATA {
            cbSize: std::mem::size_of::<APPBARDATA>() as u32,
            hWnd: hwnd,
            uCallbackMessage: WM_APPBAR_CALLBACK,
            ..Default::default()
        }
    }

    unsafe fn register_and_position(hwnd: HWND, rect: AppBarRect) {
        if !REGISTERED.load(Ordering::SeqCst) {
            let mut abd = base_data(hwnd);
            if SHAppBarMessage(ABM_NEW, &mut abd) == 0 { return; }
            REGISTERED.store(true, Ordering::SeqCst);
        }
        apply_appbar_pos(hwnd, rect);
    }

    unsafe fn apply_appbar_pos(hwnd: HWND, rect: AppBarRect) {
        let mut abd = base_data(hwnd);
        abd.uEdge = ABE_TOP;
        abd.rc = RECT { left: rect.left, top: rect.top, right: rect.right, bottom: rect.bottom };
        SHAppBarMessage(ABM_QUERYPOS, &mut abd);
        // Recompute bottom from the shell-adjusted top so we stack below a top taskbar.
        abd.rc.bottom = abd.rc.top + rect.height;
        SHAppBarMessage(ABM_SETPOS, &mut abd);
    }

    unsafe fn remove_appbar(hwnd: HWND) {
        if REGISTERED.swap(false, Ordering::SeqCst) {
            let mut abd = base_data(hwnd);
            SHAppBarMessage(ABM_REMOVE, &mut abd);
        }
    }
}

pub fn sync_for_window(window: &WebviewWindow, settings: &AppSettings, fullscreen: bool) {
    let active = should_register_appbar(settings.reserve_top_space, fullscreen, settings.do_not_disturb);
    let Some(monitor) = home_monitor(window) else { return; };
    let logical_h = reserved_strip_logical_px(&settings.island_style, settings.top_offset_px);
    let rect = compute_appbar_rect(screen_box(&monitor), logical_h);
    #[cfg(windows)]
    win_impl::sync(active, rect);
    #[cfg(not(windows))]
    let _ = (active, rect);
}

pub fn shutdown() {
    #[cfg(windows)]
    win_impl::shutdown();
}
