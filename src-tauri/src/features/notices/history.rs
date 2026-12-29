use super::model::NoticeItem;
use std::fs;
use std::path::{Path, PathBuf};

const HISTORY_FILE: &str = "notices.bin";

pub fn history_path(data_dir: &Path) -> PathBuf {
    data_dir.join(HISTORY_FILE)
}

pub fn load_history(data_dir: &Path) -> Vec<NoticeItem> {
    let path = history_path(data_dir);
    let Ok(bytes) = fs::read(&path) else {
        return Vec::new();
    };
    let Some(plain) = unprotect_bytes(&bytes) else {
        return Vec::new();
    };
    serde_json::from_slice::<Vec<NoticeItem>>(&plain).unwrap_or_default()
}

pub fn save_history(data_dir: &Path, items: &[NoticeItem], limit: usize) -> Result<(), String> {
    fs::create_dir_all(data_dir).map_err(|e| format!("gagal membuat folder data: {e}"))?;
    let trimmed: Vec<&NoticeItem> = items.iter().take(limit.max(1)).collect();
    let plain = serde_json::to_vec(&trimmed).map_err(|e| format!("serialisasi notices gagal: {e}"))?;
    let encrypted = protect_bytes(&plain).ok_or_else(|| "enkripsi DPAPI gagal".to_string())?;
    let path = history_path(data_dir);
    let tmp = data_dir.join("notices.bin.tmp");
    fs::write(&tmp, encrypted).map_err(|e| format!("tulis notices.bin.tmp gagal: {e}"))?;
    fs::rename(&tmp, &path).map_err(|e| format!("ganti notices.bin gagal: {e}"))?;
    Ok(())
}

pub fn clear_history(data_dir: &Path) {
    let _ = fs::remove_file(history_path(data_dir));
}

#[cfg(windows)]
fn protect_bytes(plain: &[u8]) -> Option<Vec<u8>> {
    use windows::Win32::Foundation::{LocalFree, HLOCAL};
    use windows::Win32::Security::Cryptography::{
        CryptProtectData, CRYPTPROTECT_UI_FORBIDDEN, CRYPT_INTEGER_BLOB,
    };
    let mut input = CRYPT_INTEGER_BLOB {
        cbData: plain.len() as u32,
        pbData: plain.as_ptr() as *mut u8,
    };
    let mut output = CRYPT_INTEGER_BLOB::default();
    unsafe {
        CryptProtectData(
            &mut input,
            windows::core::PCWSTR::null(),
            None,
            None,
            None,
            CRYPTPROTECT_UI_FORBIDDEN,
            &mut output,
        )
        .ok()?;
        let slice = std::slice::from_raw_parts(output.pbData, output.cbData as usize);
        let result = slice.to_vec();
        let _ = LocalFree(Some(HLOCAL(output.pbData as *mut _)));
        Some(result)
    }
}

#[cfg(windows)]
fn unprotect_bytes(cipher: &[u8]) -> Option<Vec<u8>> {
    use windows::Win32::Foundation::{LocalFree, HLOCAL};
    use windows::Win32::Security::Cryptography::{
        CryptUnprotectData, CRYPTPROTECT_UI_FORBIDDEN, CRYPT_INTEGER_BLOB,
    };
    let mut input = CRYPT_INTEGER_BLOB {
        cbData: cipher.len() as u32,
        pbData: cipher.as_ptr() as *mut u8,
    };
    let mut output = CRYPT_INTEGER_BLOB::default();
    unsafe {
        CryptUnprotectData(
            &mut input,
            None,
            None,
            None,
            None,
            CRYPTPROTECT_UI_FORBIDDEN,
            &mut output,
        )
        .ok()?;
        let slice = std::slice::from_raw_parts(output.pbData, output.cbData as usize);
        let result = slice.to_vec();
        let _ = LocalFree(Some(HLOCAL(output.pbData as *mut _)));
        Some(result)
    }
}

#[cfg(not(windows))]
fn protect_bytes(plain: &[u8]) -> Option<Vec<u8>> {
    Some(plain.to_vec())
}

#[cfg(not(windows))]
fn unprotect_bytes(cipher: &[u8]) -> Option<Vec<u8>> {
    Some(cipher.to_vec())
}
