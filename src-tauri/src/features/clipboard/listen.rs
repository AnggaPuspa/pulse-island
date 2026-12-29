use std::sync::atomic::{AtomicBool, Ordering};

static CLIPBOARD_DIRTY: AtomicBool = AtomicBool::new(true);
static POLL_FALLBACK: AtomicBool = AtomicBool::new(false);

pub fn mark_clipboard_dirty() {
    CLIPBOARD_DIRTY.store(true, Ordering::SeqCst);
}

pub fn take_clipboard_dirty() -> bool {
    CLIPBOARD_DIRTY.swap(false, Ordering::SeqCst)
}

pub fn clipboard_poll_fallback() -> bool {
    POLL_FALLBACK.load(Ordering::SeqCst)
}

#[cfg(windows)]
pub fn start_clipboard_watch(hwnd_raw: isize) {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::System::DataExchange::AddClipboardFormatListener;
    let installed = unsafe { AddClipboardFormatListener(HWND(hwnd_raw as *mut _)).is_ok() };
    if installed {
        return;
    }
    POLL_FALLBACK.store(true, Ordering::SeqCst);
    eprintln!("[pulse-island] pemantau clipboard gagal dipasang, memakai pemeriksaan berkala");
}

#[cfg(windows)]
pub fn clipboard_unavailable() -> bool {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::System::DataExchange::{CloseClipboard, OpenClipboard};
    unsafe {
        if OpenClipboard(Some(HWND::default())).is_err() {
            return true;
        }
        let _ = CloseClipboard();
        false
    }
}

#[cfg(not(windows))]
pub fn start_clipboard_watch(_hwnd_raw: isize) {
    POLL_FALLBACK.store(true, Ordering::SeqCst);
}

#[cfg(not(windows))]
pub fn clipboard_unavailable() -> bool {
    false
}
