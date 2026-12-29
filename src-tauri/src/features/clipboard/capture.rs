use super::image_store::save_dib_item;
use super::privacy::should_skip;
use super::store::ClipboardItem;
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::AppHandle;

#[cfg(windows)]
pub fn read_clipboard_item(app: &AppHandle) -> Option<ClipboardItem> {
    let capture = read_capture().ok()?;
    if should_skip(&capture.format_names, capture.history_flag, capture.cloud_flag) {
        return None;
    }
    if let Some(text) = capture.text.filter(|value| !value.trim().is_empty()) {
        return Some(text_item(text));
    }
    capture.dib.and_then(|dib| save_dib_item(app, &dib))
}

#[cfg(windows)]
struct Capture {
    text: Option<String>,
    dib: Option<Vec<u8>>,
    format_names: Vec<String>,
    history_flag: Option<u32>,
    cloud_flag: Option<u32>,
}

#[cfg(windows)]
fn read_capture() -> Result<Capture, String> {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::System::DataExchange::{CloseClipboard, IsClipboardFormatAvailable, OpenClipboard};
    unsafe {
        if OpenClipboard(Some(HWND::default())).is_err() {
            return Err("clipboard sibuk".into());
        }
        let format_names = list_formats();
        let history_flag = read_dword_format("CanIncludeInClipboardHistory");
        let cloud_flag = read_dword_format("CanUploadToCloudClipboard");
        let dib = if IsClipboardFormatAvailable(8).is_ok() { read_dib() } else { None };
        let text = read_clipboard_text();
        let _ = CloseClipboard();
        Ok(Capture {
            text,
            dib,
            format_names,
            history_flag,
            cloud_flag,
        })
    }
}

#[cfg(windows)]
fn read_clipboard_text() -> Option<String> {
    use windows::Win32::System::DataExchange::{GetClipboardData, IsClipboardFormatAvailable};
    use windows::Win32::System::Memory::{GlobalLock, GlobalUnlock};
    unsafe {
        if IsClipboardFormatAvailable(13).is_err() {
            return None;
        }
        let handle = GetClipboardData(13).ok()?;
        let locked = GlobalLock(windows::Win32::Foundation::HGLOBAL(handle.0));
        if locked.is_null() {
            return None;
        }
        let text = wide_ptr_to_string(locked as *const u16);
        let _ = GlobalUnlock(windows::Win32::Foundation::HGLOBAL(handle.0));
        Some(text)
    }
}

fn list_formats() -> Vec<String> {
    use windows::Win32::System::DataExchange::{EnumClipboardFormats, GetClipboardFormatNameW};
    let mut names = Vec::new();
    unsafe {
        let mut format = 0u32;
        loop {
            format = EnumClipboardFormats(format);
            if format == 0 {
                break;
            }
            let mut buffer = [0u16; 256];
            let written = GetClipboardFormatNameW(format, &mut buffer);
            if written > 0 {
                names.push(String::from_utf16_lossy(&buffer[..written as usize]));
            }
        }
    }
    names
}

#[cfg(windows)]
fn read_dword_format(name: &str) -> Option<u32> {
    use windows::core::HSTRING;
    use windows::Win32::System::DataExchange::{GetClipboardData, RegisterClipboardFormatW};
    use windows::Win32::System::Memory::{GlobalLock, GlobalUnlock};
    unsafe {
        let format = RegisterClipboardFormatW(&HSTRING::from(name));
        if format == 0 {
            return None;
        }
        let handle = GetClipboardData(format).ok()?;
        let locked = GlobalLock(windows::Win32::Foundation::HGLOBAL(handle.0)) as *const u32;
        if locked.is_null() {
            return None;
        }
        let value = *locked;
        let _ = GlobalUnlock(windows::Win32::Foundation::HGLOBAL(handle.0));
        Some(value)
    }
}

#[cfg(windows)]
fn wide_ptr_to_string(ptr: *const u16) -> String {
    unsafe {
        let mut len = 0;
        while *ptr.add(len) != 0 {
            len += 1;
        }
        String::from_utf16_lossy(std::slice::from_raw_parts(ptr, len))
    }
}

fn text_item(text: String) -> ClipboardItem {
    let kind = classify(&text);
    ClipboardItem {
        id: uuid::Uuid::new_v4().to_string(),
        kind,
        preview: text.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(120).collect(),
        payload: text,
        created_at_ms: now_ms(),
    }
}

#[cfg(windows)]
fn read_dib() -> Option<Vec<u8>> {
    use windows::Win32::Foundation::HGLOBAL;
    use windows::Win32::System::DataExchange::GetClipboardData;
    use windows::Win32::System::Memory::{GlobalLock, GlobalSize, GlobalUnlock};
    unsafe {
        let handle = GetClipboardData(8).ok()?;
        let global = HGLOBAL(handle.0);
        let size = GlobalSize(global);
        if size == 0 || size > 12_000_000 {
            return None;
        }
        let locked = GlobalLock(global) as *const u8;
        if locked.is_null() {
            return None;
        }
        let bytes = std::slice::from_raw_parts(locked, size).to_vec();
        let _ = GlobalUnlock(global);
        Some(bytes)
    }
}

fn classify(text: &str) -> String {
    let trimmed = text.trim();
    if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
        return "link".into();
    }
    if trimmed.contains('\n') && (trimmed.contains('{') || trimmed.contains("fn ") || trimmed.contains("const ")) {
        return "code".into();
    }
    "text".into()
}

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis() as i64)
        .unwrap_or(0)
}

#[cfg(not(windows))]
pub fn read_clipboard_item(_app: &AppHandle) -> Option<ClipboardItem> {
    None
}
