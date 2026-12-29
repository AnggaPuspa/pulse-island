use super::policy::{decide_action, describe_status, TaskbarAction, TaskbarTransparencyStatus};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

static ENABLED: AtomicBool = AtomicBool::new(false);
static APPLIED: AtomicBool = AtomicBool::new(false);
static APPLIED_COUNT: AtomicUsize = AtomicUsize::new(0);
static XAML_DETECTED: AtomicBool = AtomicBool::new(false);

pub fn apply_for_settings(enabled: bool) {
    ENABLED.store(enabled, Ordering::SeqCst);
    let was_applied = APPLIED.load(Ordering::SeqCst);
    match decide_action(enabled, was_applied) {
        TaskbarAction::Apply => refresh_applied(true),
        TaskbarAction::Restore => restore_taskbar(),
        TaskbarAction::Noop => {
            let (_, xaml) = inspect_taskbar_kind();
            XAML_DETECTED.store(xaml, Ordering::SeqCst);
        }
    }
}

pub fn reapply_if_enabled(enabled: bool) {
    ENABLED.store(enabled, Ordering::SeqCst);
    if super::policy::should_reapply(enabled, crate::features::pill::display_power::is_unseen()) {
        refresh_applied(true);
    }
}

pub fn on_shell_event() {
    if ENABLED.load(Ordering::SeqCst) {
        refresh_applied(true);
    }
}

pub fn restore_taskbar() {
    if !APPLIED.swap(false, Ordering::SeqCst) {
        return;
    }
    let _ = apply_all_taskbars(false);
    APPLIED_COUNT.store(0, Ordering::SeqCst);
}

pub fn status(enabled: bool) -> TaskbarTransparencyStatus {
    describe_status(
        enabled,
        APPLIED_COUNT.load(Ordering::SeqCst),
        XAML_DETECTED.load(Ordering::SeqCst),
    )
}

fn refresh_applied(transparent: bool) {
    let (count, xaml) = apply_all_taskbars(transparent);
    APPLIED.store(transparent && count > 0, Ordering::SeqCst);
    APPLIED_COUNT.store(if transparent { count } else { 0 }, Ordering::SeqCst);
    XAML_DETECTED.store(xaml, Ordering::SeqCst);
}

#[cfg(windows)]
fn collect_taskbar_hwnds() -> Vec<windows::Win32::Foundation::HWND> {
    use windows::core::{w, BOOL};
    use windows::Win32::Foundation::{HWND, LPARAM};
    use windows::Win32::UI::WindowsAndMessaging::{EnumWindows, FindWindowW, GetClassNameW};

    let mut handles = Vec::new();
    unsafe {
        if let Ok(primary) = FindWindowW(w!("Shell_TrayWnd"), None) {
            if !primary.0.is_null() {
                handles.push(primary);
            }
        }
        unsafe extern "system" fn enum_proc(hwnd: HWND, lparam: LPARAM) -> BOOL {
            let mut buf = [0u16; 64];
            let len = GetClassNameW(hwnd, &mut buf);
            if len > 0 {
                let name = String::from_utf16_lossy(&buf[..len as usize]);
                if name == "Shell_SecondaryTrayWnd" {
                    let list = &mut *(lparam.0 as *mut Vec<HWND>);
                    list.push(hwnd);
                }
            }
            BOOL(1)
        }
        let ptr = &mut handles as *mut Vec<HWND>;
        let _ = EnumWindows(Some(enum_proc), LPARAM(ptr as isize));
    }
    handles
}

#[cfg(windows)]
fn inspect_taskbar_kind() -> (usize, bool) {
    use windows::core::w;
    use windows::Win32::UI::WindowsAndMessaging::FindWindowExW;
    let handles = collect_taskbar_hwnds();
    let xaml = handles.iter().any(|hwnd| unsafe {
        FindWindowExW(
            Some(*hwnd),
            None,
            w!("Windows.UI.Composition.DesktopWindowContentBridge"),
            None,
        )
        .map(|child| !child.0.is_null())
        .unwrap_or(false)
    });
    (handles.len(), xaml)
}

#[cfg(windows)]
fn apply_all_taskbars(transparent: bool) -> (usize, bool) {
    let Some(set_attr) = super::accent_api::resolve_composition_fn() else {
        let (_, xaml) = inspect_taskbar_kind();
        return (0, xaml);
    };
    let (_, xaml) = inspect_taskbar_kind();
    let mut applied = 0usize;
    for hwnd in collect_taskbar_hwnds() {
        if super::accent_api::apply_accent(set_attr, hwnd, transparent) {
            applied += 1;
        }
    }
    (applied, xaml)
}

#[cfg(not(windows))]
fn inspect_taskbar_kind() -> (usize, bool) {
    (0, false)
}

#[cfg(not(windows))]
fn apply_all_taskbars(_transparent: bool) -> (usize, bool) {
    (0, false)
}
