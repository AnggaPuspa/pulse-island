use std::sync::Mutex;

static PREVIOUS_HWND: Mutex<isize> = Mutex::new(0);
static PILL_HWND: Mutex<isize> = Mutex::new(0);

pub fn set_pill_hwnd(hwnd: isize) {
    *PILL_HWND.lock().expect("pill hwnd") = hwnd;
}

pub fn remember_foreground() {
    let pill = *PILL_HWND.lock().expect("pill hwnd");
    remember_if_foreign(pill);
}

pub fn remember_if_foreign(pill_raw: isize) {
    #[cfg(windows)]
    unsafe {
        let hwnd = windows::Win32::UI::WindowsAndMessaging::GetForegroundWindow();
        let raw = hwnd.0 as isize;
        if raw == 0 || is_pill_family(raw, pill_raw) {
            return;
        }
        let mut previous = PREVIOUS_HWND.lock().expect("focus");
        *previous = raw;
    }
    #[cfg(not(windows))]
    {
        let _ = pill_raw;
    }
}

#[cfg(windows)]
fn is_pill_family(raw: isize, pill_raw: isize) -> bool {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::WindowsAndMessaging::{GetAncestor, GA_ROOT};
    if pill_raw == 0 {
        return false;
    }
    if raw == pill_raw {
        return true;
    }
    unsafe {
        let root = GetAncestor(HWND(raw as *mut _), GA_ROOT);
        root.0 as isize == pill_raw
    }
}

#[cfg(not(windows))]
fn is_pill_family(raw: isize, pill_raw: isize) -> bool {
    raw == pill_raw
}

pub fn restore_previous_focus() {
    #[cfg(windows)]
    unsafe {
        let raw = *PREVIOUS_HWND.lock().expect("focus");
        if raw == 0 {
            return;
        }
        let hwnd = windows::Win32::Foundation::HWND(raw as *mut _);
        let _ = windows::Win32::UI::WindowsAndMessaging::SetForegroundWindow(hwnd);
    }
}
