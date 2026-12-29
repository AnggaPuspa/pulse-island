// Detects exclusive, borderless, and background fullscreen while ignoring cloaked/tool windows.

use super::fullscreen_rules::{classify_foreground, should_hide_pill, ScreenContext};

const MONITOR_EDGE_TOLERANCE_PX: i32 = 2;
const MAX_BACKGROUND_WALK: usize = 64;

#[cfg(windows)]
pub fn is_fullscreen_busy() -> bool {
    should_hide_pill(detect_screen_context())
}

#[cfg(windows)]
fn detect_screen_context() -> ScreenContext {
    use windows::Win32::Graphics::Gdi::{MonitorFromWindow, MONITOR_DEFAULTTONEAREST};
    use windows::Win32::UI::Shell::{
        QUNS_PRESENTATION_MODE, QUNS_RUNNING_D3D_FULL_SCREEN, SHQueryUserNotificationState,
    };
    use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId, IsIconic, IsWindowVisible, IsZoomed};

    let exclusive = unsafe {
        SHQueryUserNotificationState()
            .map(|state| state == QUNS_RUNNING_D3D_FULL_SCREEN || state == QUNS_PRESENTATION_MODE)
            .unwrap_or(false)
    };
    if exclusive {
        return ScreenContext::ExclusiveFullscreen;
    }
    let hwnd = unsafe { GetForegroundWindow() };
    let own_pid = std::process::id();
    let monitor = if !hwnd.0.is_null() {
        unsafe { MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST) }
    } else {
        windows::Win32::Graphics::Gdi::HMONITOR::default()
    };
    if !hwnd.0.is_null() && unsafe { IsWindowVisible(hwnd).as_bool() && !IsIconic(hwnd).as_bool() } {
        let mut pid = 0u32;
        unsafe { GetWindowThreadProcessId(hwnd, Some(&mut pid)) };
        if pid != own_pid && !should_ignore_window(hwnd) {
            let covers = window_covers_monitor(hwnd, monitor);
            let caption = has_caption(hwnd);
            let maximized = unsafe { IsZoomed(hwnd).as_bool() };
            let context = classify_foreground(false, covers, caption, maximized);
            if should_hide_pill(context) {
                return context;
            }
        }
    }
    if !monitor.0.is_null() && has_background_fullscreen(monitor, own_pid) {
        return ScreenContext::BackgroundFullscreen;
    }
    ScreenContext::Desktop
}

#[cfg(windows)]
fn has_background_fullscreen(
    monitor: windows::Win32::Graphics::Gdi::HMONITOR,
    own_pid: u32,
) -> bool {
    use windows::Win32::Graphics::Gdi::{MonitorFromWindow, MONITOR_DEFAULTTONEAREST};
    use windows::Win32::UI::WindowsAndMessaging::{
        GetTopWindow, GetWindow, GetWindowThreadProcessId, IsIconic, IsWindowVisible, IsZoomed,
        GW_HWNDNEXT,
    };
    unsafe {
        let mut cur = GetTopWindow(None).unwrap_or_default();
        let mut walked = 0usize;
        while !cur.0.is_null() && walked < MAX_BACKGROUND_WALK {
            walked += 1;
            if IsWindowVisible(cur).as_bool() && !IsIconic(cur).as_bool() {
                let mut pid = 0u32;
                GetWindowThreadProcessId(cur, Some(&mut pid));
                if pid != own_pid
                    && !should_ignore_window(cur)
                    && MonitorFromWindow(cur, MONITOR_DEFAULTTONEAREST) == monitor
                    && !has_caption(cur)
                    && !IsZoomed(cur).as_bool()
                    && window_covers_monitor(cur, monitor)
                {
                    return true;
                }
            }
            cur = GetWindow(cur, GW_HWNDNEXT).unwrap_or_default();
        }
    }
    false
}

#[cfg(windows)]
fn should_ignore_window(hwnd: windows::Win32::Foundation::HWND) -> bool {
    use windows::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_CLOAKED};
    use windows::Win32::UI::WindowsAndMessaging::{
        GetClassNameW, GetWindowLongPtrW, GWL_EXSTYLE, WS_EX_TOOLWINDOW, WS_EX_TRANSPARENT,
    };
    unsafe {
        let ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as u32;
        if ex & (WS_EX_TOOLWINDOW.0 | WS_EX_TRANSPARENT.0) != 0 {
            return true;
        }
        let mut cloaked: u32 = 0;
        let is_cloaked = DwmGetWindowAttribute(
            hwnd,
            DWMWA_CLOAKED,
            (&mut cloaked as *mut u32).cast(),
            std::mem::size_of::<u32>() as u32,
        )
        .is_ok()
            && cloaked != 0;
        if is_cloaked {
            return true;
        }
        let mut buf = [0u16; 64];
        let len = GetClassNameW(hwnd, &mut buf);
        if len <= 0 {
            return false;
        }
        let name = String::from_utf16_lossy(&buf[..len as usize]);
        matches!(
            name.as_str(),
            "Progman" | "WorkerW" | "Shell_TrayWnd" | "Shell_SecondaryTrayWnd"
        ) || name.starts_with("Windows.UI")
    }
}

#[cfg(windows)]
fn has_caption(hwnd: windows::Win32::Foundation::HWND) -> bool {
    use windows::Win32::UI::WindowsAndMessaging::{GetWindowLongPtrW, GWL_STYLE, WS_CAPTION};
    let style = unsafe { GetWindowLongPtrW(hwnd, GWL_STYLE) } as u32;
    style & WS_CAPTION.0 != 0
}

#[cfg(windows)]
fn window_covers_monitor(
    hwnd: windows::Win32::Foundation::HWND,
    monitor: windows::Win32::Graphics::Gdi::HMONITOR,
) -> bool {
    use windows::Win32::Foundation::RECT;
    use windows::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_EXTENDED_FRAME_BOUNDS};
    use windows::Win32::Graphics::Gdi::{GetMonitorInfoW, MONITORINFO};
    use windows::Win32::UI::WindowsAndMessaging::GetWindowRect;
    unsafe {
        let mut rect = RECT::default();
        let got_dwm = DwmGetWindowAttribute(
            hwnd,
            DWMWA_EXTENDED_FRAME_BOUNDS,
            (&mut rect as *mut RECT).cast(),
            std::mem::size_of::<RECT>() as u32,
        )
        .is_ok();
        if !got_dwm && GetWindowRect(hwnd, &mut rect).is_err() {
            return false;
        }
        let mut info = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        if !GetMonitorInfoW(monitor, &mut info).as_bool() {
            return false;
        }
        let m = info.rcMonitor;
        rect.left <= m.left + MONITOR_EDGE_TOLERANCE_PX
            && rect.top <= m.top + MONITOR_EDGE_TOLERANCE_PX
            && rect.right >= m.right - MONITOR_EDGE_TOLERANCE_PX
            && rect.bottom >= m.bottom - MONITOR_EDGE_TOLERANCE_PX
    }
}

#[cfg(not(windows))]
pub fn is_fullscreen_busy() -> bool {
    false
}
