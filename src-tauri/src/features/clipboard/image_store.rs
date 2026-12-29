use super::store::ClipboardItem;
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Manager};

const BMP_HEADER_LEN: usize = 14;

pub fn save_dib_item(app: &AppHandle, dib: &[u8]) -> Option<ClipboardItem> {
    if dib.len() < 40 {
        return None;
    }
    let dir = clipboard_dir(app).ok()?;
    let id = dib_fingerprint(dib);
    let path = dir.join(format!("{id}.bmp"));
    if !path.exists() {
        fs::write(&path, dib_to_bmp(dib)).ok()?;
    }
    Some(ClipboardItem {
        id,
        kind: "image".into(),
        preview: "[gambar]".into(),
        payload: path.to_string_lossy().to_string(),
        created_at_ms: now_ms(),
    })
}

fn dib_fingerprint(dib: &[u8]) -> String {
    let mut hash: u64 = 0xcbf29ce484222325;
    for byte in dib {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    format!("{hash:016x}")
}

pub fn write_clipboard_bmp(path: &str) -> Result<(), String> {
    let bytes = fs::read(path).map_err(|err| format!("gambar clipboard tidak terbaca: {err}"))?;
    if bytes.len() <= BMP_HEADER_LEN {
        return Err("berkas gambar clipboard rusak".into());
    }
    write_dib(&bytes[BMP_HEADER_LEN..])
}

pub fn prune_unreferenced_images(app: &AppHandle, items: &[ClipboardItem]) {
    let Ok(dir) = clipboard_dir(app) else {
        return;
    };
    let kept = referenced_image_paths(items);
    let Ok(entries) = fs::read_dir(&dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if is_clipboard_bmp(&path) && !kept.contains(&path) {
            let _ = fs::remove_file(&path);
        }
    }
}

fn referenced_image_paths(items: &[ClipboardItem]) -> HashSet<PathBuf> {
    items
        .iter()
        .filter(|item| item.kind == "image")
        .map(|item| PathBuf::from(&item.payload))
        .collect()
}

fn is_clipboard_bmp(path: &Path) -> bool {
    path.extension().and_then(|ext| ext.to_str()) == Some("bmp")
}

fn clipboard_dir(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = app
        .path()
        .app_data_dir()
        .map_err(|err| err.to_string())?
        .join("clipboard");
    fs::create_dir_all(&dir).map_err(|err| err.to_string())?;
    Ok(dir)
}

fn dib_to_bmp(dib: &[u8]) -> Vec<u8> {
    let file_size = (BMP_HEADER_LEN + dib.len()) as u32;
    let mut out = Vec::with_capacity(file_size as usize);
    out.extend_from_slice(b"BM");
    out.extend_from_slice(&file_size.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&(BMP_HEADER_LEN as u32 + 40).to_le_bytes());
    out.extend_from_slice(dib);
    out
}

#[cfg(windows)]
fn write_dib(dib: &[u8]) -> Result<(), String> {
    use windows::Win32::Foundation::{HANDLE, HWND};
    use windows::Win32::System::DataExchange::{CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData};
    use windows::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};
    unsafe {
        OpenClipboard(Some(HWND::default())).map_err(|err| err.to_string())?;
        let _ = EmptyClipboard();
        let handle = GlobalAlloc(GMEM_MOVEABLE, dib.len()).map_err(|err| err.to_string())?;
        let locked = GlobalLock(handle) as *mut u8;
        std::ptr::copy_nonoverlapping(dib.as_ptr(), locked, dib.len());
        let _ = GlobalUnlock(handle);
        SetClipboardData(8, Some(HANDLE(handle.0))).map_err(|err| err.to_string())?;
        CloseClipboard().map_err(|err| err.to_string())?;
    }
    Ok(())
}

#[cfg(not(windows))]
fn write_dib(_dib: &[u8]) -> Result<(), String> {
    Ok(())
}

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis() as i64)
        .unwrap_or(0)
}
