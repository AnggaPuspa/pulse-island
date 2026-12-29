// Event-driven topmost Z-order watcher with rate-limited diagnostic logging.

use super::topmost_rules::{evaluate_z_order, AboveWindowInfo, RateLimitedLog, TopmostDecision, LOG_COOLDOWN_MS, MAX_WALK_WINDOWS};
use std::sync::{Mutex, OnceLock};

static ORDER_LOG: OnceLock<Mutex<RateLimitedLog>> = OnceLock::new();

fn log_decision(cause: &str, process: &str, restored: Option<bool>) {
    let outcome = match restored {
        Some(true) => "restored=ok",
        Some(false) => "restored=fail",
        None => "left_as_is",
    };
    let key = format!("{cause}|{process}|{outcome}");
    let now_ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0);
    let logger = ORDER_LOG.get_or_init(|| Mutex::new(RateLimitedLog::new(LOG_COOLDOWN_MS)));
    let emit = logger.lock().map(|mut l| l.should_log(&key, now_ms)).unwrap_or(false);
    if emit {
        let who = if process.is_empty() { "unknown" } else { process };
        eprintln!("[pulse-island][topmost] {cause} ({who}); {outcome}");
    }
}

#[cfg(windows)]
pub fn check_and_restore(hwnd_raw: isize) {
    use windows::Win32::Foundation::{HWND, RECT};
    use windows::Win32::UI::WindowsAndMessaging::{
        GetWindowLongPtrW, GetWindowRect, IsIconic, IsWindowVisible, GWL_EXSTYLE, WS_EX_TOPMOST,
    };
    if hwnd_raw == 0 {
        return;
    }
    unsafe {
        let hwnd = HWND(hwnd_raw as *mut _);
        if !IsWindowVisible(hwnd).as_bool() || IsIconic(hwnd).as_bool() {
            return;
        }
        let has_topmost = (GetWindowLongPtrW(hwnd, GWL_EXSTYLE) & WS_EX_TOPMOST.0 as isize) != 0;
        let mut island = RECT::default();
        if GetWindowRect(hwnd, &mut island).is_err() {
            return;
        }
        let above = collect_windows_above(hwnd, island);
        match evaluate_z_order(has_topmost, &above) {
            TopmostDecision::Keep => {}
            TopmostDecision::Restore { cause, process } => {
                let ok = crate::features::pill::window_style::raise_topmost(hwnd_raw);
                log_decision(cause, &process, Some(ok));
            }
            TopmostDecision::LeaveAsIs { cause, process } => log_decision(cause, &process, None),
        }
    }
}

#[cfg(windows)]
unsafe fn collect_windows_above(
    hwnd: windows::Win32::Foundation::HWND,
    island: windows::Win32::Foundation::RECT,
) -> Vec<AboveWindowInfo> {
    use crate::features::pill::monitor_home::rects_overlap;
    use windows::Win32::Foundation::RECT;
    use windows::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_CLOAKED};
    use windows::Win32::UI::WindowsAndMessaging::{
        GetClassNameW, GetWindow, GetWindowLongPtrW, GetWindowRect, GetWindowThreadProcessId,
        IsIconic, IsWindowVisible, GWL_EXSTYLE, GW_HWNDPREV, WS_EX_TOPMOST,
    };

    let own_pid = std::process::id();
    let mut above_list = Vec::new();
    let mut cur = GetWindow(hwnd, GW_HWNDPREV).unwrap_or_default();
    while !cur.0.is_null() && above_list.len() < MAX_WALK_WINDOWS {
        if IsWindowVisible(cur).as_bool() && !IsIconic(cur).as_bool() {
            let mut cloaked: u32 = 0;
            let is_cloaked = DwmGetWindowAttribute(
                cur,
                DWMWA_CLOAKED,
                (&mut cloaked as *mut u32).cast(),
                std::mem::size_of::<u32>() as u32,
            )
            .is_ok()
                && cloaked != 0;
            let mut pid = 0u32;
            GetWindowThreadProcessId(cur, Some(&mut pid));
            if !is_cloaked && pid != own_pid {
                let mut buf = [0u16; 64];
                let len = GetClassNameW(cur, &mut buf);
                let cls = if len > 0 {
                    String::from_utf16_lossy(&buf[..len as usize])
                } else {
                    String::new()
                };
                let mut rect = RECT::default();
                let covers = GetWindowRect(cur, &mut rect).is_ok()
                    && rects_overlap(
                        rect.left,
                        rect.top,
                        rect.right - rect.left,
                        rect.bottom - rect.top,
                        island.left,
                        island.top,
                        island.right - island.left,
                        island.bottom - island.top,
                    );
                let is_topmost = (GetWindowLongPtrW(cur, GWL_EXSTYLE) & WS_EX_TOPMOST.0 as isize) != 0;
                above_list.push(AboveWindowInfo {
                    is_topmost,
                    is_taskbar: cls == "Shell_TrayWnd" || cls == "Shell_SecondaryTrayWnd",
                    is_menu: cls == "#32768",
                    covers_island: covers,
                    process_name: process_name(pid),
                });
            }
        }
        cur = GetWindow(cur, GW_HWNDPREV).unwrap_or_default();
    }
    above_list
}

#[cfg(windows)]
fn process_name(pid: u32) -> String {
    use windows::core::PWSTR;
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Threading::{
        OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_FORMAT,
        PROCESS_QUERY_LIMITED_INFORMATION,
    };
    if pid == 0 {
        return String::new();
    }
    unsafe {
        let Ok(handle) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else {
            return String::new();
        };
        let mut buf = [0u16; 260];
        let mut len = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(
            handle,
            PROCESS_NAME_FORMAT(0),
            PWSTR(buf.as_mut_ptr()),
            &mut len,
        )
        .is_ok();
        let _ = CloseHandle(handle);
        if !ok {
            return String::new();
        }
        let full = String::from_utf16_lossy(&buf[..len as usize]);
        std::path::Path::new(&full)
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("")
            .to_string()
    }
}

#[cfg(not(windows))]
pub fn check_and_restore(_hwnd_raw: isize) {}
