use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

static ALLOW_ACTIVATE: AtomicBool = AtomicBool::new(false);
static SUBCLASS_INSTALLED: AtomicBool = AtomicBool::new(false);
static TASKBAR_CREATED_MSG: AtomicU32 = AtomicU32::new(0);

pub fn set_allow_activate(enabled: bool) {
    ALLOW_ACTIVATE.store(enabled, Ordering::SeqCst);
}

pub fn allow_activate() -> bool {
    ALLOW_ACTIVATE.load(Ordering::SeqCst)
}

#[cfg(windows)]
pub fn install_no_steal_subclass(hwnd_raw: isize) {
    use windows::core::w;
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::Shell::SetWindowSubclass;
    use windows::Win32::UI::WindowsAndMessaging::RegisterWindowMessageW;
    if SUBCLASS_INSTALLED.swap(true, Ordering::SeqCst) {
        return;
    }
    unsafe {
        let msg = RegisterWindowMessageW(w!("TaskbarCreated"));
        TASKBAR_CREATED_MSG.store(msg, Ordering::SeqCst);
        let _ = SetWindowSubclass(HWND(hwnd_raw as *mut _), Some(subclass_proc), 1, 0);
    }
}

#[cfg(windows)]
unsafe extern "system" fn subclass_proc(
    hwnd: windows::Win32::Foundation::HWND,
    msg: u32,
    wparam: windows::Win32::Foundation::WPARAM,
    lparam: windows::Win32::Foundation::LPARAM,
    _id: usize,
    _data: usize,
) -> windows::Win32::Foundation::LRESULT {
    use windows::Win32::UI::Shell::DefSubclassProc;
    use windows::Win32::UI::WindowsAndMessaging::{
        MA_NOACTIVATE, WM_ACTIVATE, WM_CLIPBOARDUPDATE, WM_DISPLAYCHANGE, WM_MOUSEACTIVATE,
        WM_SETTINGCHANGE,
    };
    let taskbar_created = TASKBAR_CREATED_MSG.load(Ordering::SeqCst);
    if taskbar_created != 0 && msg == taskbar_created {
        crate::features::taskbar::on_shell_event();
        crate::features::pill::virtual_desktop::reconnect(hwnd.0 as isize);
    }
    if msg == WM_DISPLAYCHANGE {
        crate::features::pill::monitor_home::mark_display_changed();
        crate::features::taskbar::on_shell_event();
    }
    if msg == WM_SETTINGCHANGE {
        crate::features::taskbar::on_shell_event();
    }
    if msg == WM_CLIPBOARDUPDATE {
        crate::features::clipboard::listen::mark_clipboard_dirty();
    }
    if msg == WM_MOUSEACTIVATE && !allow_activate() {
        return windows::Win32::Foundation::LRESULT(MA_NOACTIVATE as isize);
    }
    let result = unsafe { DefSubclassProc(hwnd, msg, wparam, lparam) };
    if msg == WM_ACTIVATE && !allow_activate() {
        crate::focus::restore_previous_focus();
    }
    result
}

#[cfg(not(windows))]
pub fn install_no_steal_subclass(_hwnd_raw: isize) {}
