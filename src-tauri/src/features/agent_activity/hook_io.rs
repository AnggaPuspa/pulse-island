use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};

pub fn read_json_strict(path: &Path) -> Result<Value, String> {
    if !path.exists() {
        return Ok(json!({}));
    }
    let raw = fs::read_to_string(path).map_err(|e| format!("Gagal membaca {}: {e}", path.display()))?;
    if raw.trim().is_empty() {
        return Ok(json!({}));
    }
    serde_json::from_str::<Value>(&raw)
        .map_err(|e| format!("File {} bukan JSON valid (tidak diubah): {e}", path.display()))
}

pub fn backup_once(path: &Path) -> Result<(), String> {
    if !path.exists() {
        return Ok(());
    }
    let backup = PathBuf::from(format!("{}.pulseisland-backup", path.display()));
    if !backup.exists() {
        fs::copy(path, &backup).map_err(|e| format!("Gagal membuat cadangan: {e}"))?;
    }
    Ok(())
}

pub fn write_json_atomic(path: &Path, value: &Value) -> Result<(), String> {
    let text = serde_json::to_string_pretty(value).map_err(|e| e.to_string())?;
    let tmp = PathBuf::from(format!("{}.pulseisland-tmp", path.display()));
    fs::write(&tmp, text).map_err(|e| format!("Gagal menulis file sementara: {e}"))?;
    fs::rename(&tmp, path).map_err(|e| format!("Gagal mengganti file konfigurasi: {e}"))?;
    Ok(())
}
