use crate::app_error::{AppError, AppResult};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Manager};

const MAX_ITEMS: usize = 30;
const MAX_AGE_MS: i64 = 24 * 60 * 60 * 1000;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShelfItem {
    pub id: String,
    pub name: String,
    pub stored_path: String,
    #[serde(default)]
    pub size_bytes: u64,
    pub created_at_ms: i64,
}

pub fn stored_file_path(shelf_dir: &Path, id: &str, name: &str) -> PathBuf {
    shelf_dir.join(id).join(name)
}

fn shelf_dir(app: &AppHandle) -> AppResult<PathBuf> {
    let dir = app
        .path()
        .app_data_dir()
        .map_err(|err| AppError::new(err.to_string()))?
        .join("shelf");
    fs::create_dir_all(&dir).map_err(|err| AppError::new(err.to_string()))?;
    Ok(dir)
}

fn index_path(app: &AppHandle) -> AppResult<PathBuf> {
    Ok(shelf_dir(app)?.join("index.json"))
}

pub fn load_items(app: &AppHandle) -> Vec<ShelfItem> {
    let items: Vec<ShelfItem> = index_path(app)
        .ok()
        .and_then(|path| fs::read_to_string(path).ok())
        .and_then(|raw| serde_json::from_str(&raw).ok())
        .unwrap_or_default();
    prune(app, items)
}

pub fn add_paths(app: &AppHandle, paths: Vec<String>) -> AppResult<Vec<ShelfItem>> {
    let mut items = load_items(app);
    let dir = shelf_dir(app)?;
    for path in paths {
        let source = PathBuf::from(&path);
        if !source.is_file() {
            continue;
        }
        let name = source
            .file_name()
            .and_then(|value| value.to_str())
            .unwrap_or("file")
            .to_string();
        let id = uuid::Uuid::new_v4().to_string();
        let stored = stored_file_path(&dir, &id, &name);
        if let Some(parent) = stored.parent() {
            fs::create_dir_all(parent)
                .map_err(|err| AppError::new(format!("gagal membuat folder rak: {err}")))?;
        }
        fs::copy(&source, &stored)
            .map_err(|err| AppError::new(format!("gagal menyalin file rak: {err}")))?;
        let size_bytes = fs::metadata(&stored).map(|m| m.len()).unwrap_or(0);
        items.insert(
            0,
            ShelfItem {
                id,
                name,
                stored_path: stored.to_string_lossy().to_string(),
                size_bytes,
                created_at_ms: now_ms(),
            },
        );
    }
    let overflow = split_overflow(&mut items);
    delete_copies(&dir, &overflow);
    save_items(app, &items)?;
    Ok(items)
}

pub fn remove_item(app: &AppHandle, id: &str) -> AppResult<Vec<ShelfItem>> {
    let dir = shelf_dir(app)?;
    let mut items = load_items(app);
    if let Some(item) = items.iter().find(|item| item.id == id) {
        delete_entry(&dir, item);
    }
    items.retain(|item| item.id != id);
    save_items(app, &items)?;
    Ok(items)
}

pub fn clear_shelf(app: &AppHandle) -> AppResult<Vec<ShelfItem>> {
    let dir = shelf_dir(app)?;
    delete_copies(&dir, &load_items(app));
    save_items(app, &[])?;
    Ok(Vec::new())
}

fn prune(app: &AppHandle, items: Vec<ShelfItem>) -> Vec<ShelfItem> {
    let Ok(dir) = shelf_dir(app) else { return items };
    let now = now_ms();
    let mut kept = Vec::new();
    let mut dropped = Vec::new();
    for mut item in items {
        let fresh = now.saturating_sub(item.created_at_ms) < MAX_AGE_MS && Path::new(&item.stored_path).exists();
        if fresh && kept.len() < MAX_ITEMS {
            migrate_legacy_name(&dir, &mut item);
            if item.size_bytes == 0 {
                item.size_bytes = fs::metadata(&item.stored_path).map(|m| m.len()).unwrap_or(0);
            }
            kept.push(item);
        } else {
            dropped.push(item);
        }
    }
    delete_copies(&dir, &dropped);
    let _ = save_items(app, &kept);
    kept
}

fn migrate_legacy_name(dir: &Path, item: &mut ShelfItem) {
    let current = Path::new(&item.stored_path);
    if current.file_name().and_then(|n| n.to_str()) == Some(item.name.as_str()) {
        return;
    }
    let target = stored_file_path(dir, &item.id, &item.name);
    if let Some(parent) = target.parent() {
        if fs::create_dir_all(parent).is_ok() && fs::rename(current, &target).is_ok() {
            item.stored_path = target.to_string_lossy().to_string();
        }
    }
}

fn split_overflow(items: &mut Vec<ShelfItem>) -> Vec<ShelfItem> {
    if items.len() <= MAX_ITEMS {
        return Vec::new();
    }
    items.split_off(MAX_ITEMS)
}

fn delete_entry(dir: &Path, item: &ShelfItem) {
    let p = Path::new(&item.stored_path);
    let _ = fs::remove_file(p);
    let id_dir = dir.join(&item.id);
    if id_dir.is_dir() {
        let _ = fs::remove_dir_all(id_dir);
    }
}

fn delete_copies(dir: &Path, items: &[ShelfItem]) {
    for item in items {
        delete_entry(dir, item);
    }
}

fn save_items(app: &AppHandle, items: &[ShelfItem]) -> AppResult<()> {
    let raw = serde_json::to_string_pretty(items).map_err(|err| AppError::new(err.to_string()))?;
    fs::write(index_path(app)?, raw).map_err(|err| AppError::new(err.to_string()))
}

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis() as i64)
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::stored_file_path;
    use std::path::Path;

    #[test]
    fn stores_file_with_exact_original_filename_inside_uuid_subfolder() {
        let base = Path::new("shelf");
        let id = "e32dfc5f-65f7-4a8b-972a-eed73c000001";
        let path = stored_file_path(base, id, "Skripsi_Bab1.pdf");
        assert_eq!(path.file_name().and_then(|n| n.to_str()), Some("Skripsi_Bab1.pdf"));
        assert_eq!(path.parent().and_then(|p| p.file_name()).and_then(|n| n.to_str()), Some(id));
    }
}
