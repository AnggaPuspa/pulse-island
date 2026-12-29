use crate::app_error::{AppError, AppResult};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};
use tauri::{AppHandle, Manager};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QueuedNote {
    pub id: String,
    pub bank_id: String,
    pub content: String,
    pub created_at_ms: i64,
}

fn queue_file_lock() -> &'static Mutex<()> {
    static LOCK: OnceLock<Mutex<()>> = OnceLock::new();
    LOCK.get_or_init(|| Mutex::new(()))
}

fn queue_path(app: &AppHandle) -> AppResult<PathBuf> {
    let dir = app
        .path()
        .app_data_dir()
        .map_err(|err| AppError::new(format!("folder data aplikasi tidak tersedia: {err}")))?;
    fs::create_dir_all(&dir).map_err(|err| AppError::new(format!("gagal membuat folder data: {err}")))?;
    Ok(dir.join("note-queue.json"))
}

fn read_queue(app: &AppHandle) -> Vec<QueuedNote> {
    queue_path(app)
        .ok()
        .and_then(|path| fs::read_to_string(path).ok())
        .and_then(|raw| serde_json::from_str(&raw).ok())
        .unwrap_or_default()
}

fn write_queue(app: &AppHandle, queue: &[QueuedNote]) -> AppResult<()> {
    let path = queue_path(app)?;
    let raw = serde_json::to_string_pretty(queue)
        .map_err(|err| AppError::new(format!("antrean tidak bisa diserialisasi: {err}")))?;
    fs::write(path, raw).map_err(|err| AppError::new(format!("gagal menulis antrean: {err}")))
}

pub fn load_queue(app: &AppHandle) -> Vec<QueuedNote> {
    let _guard = queue_file_lock().lock().expect("antrean");
    read_queue(app)
}

pub fn enqueue(app: &AppHandle, note: QueuedNote) -> AppResult<usize> {
    let _guard = queue_file_lock().lock().expect("antrean");
    let mut queue = read_queue(app);
    queue.push(note);
    write_queue(app, &queue)?;
    Ok(queue.len())
}

pub fn discard_sent(app: &AppHandle, sent_ids: &[String]) -> AppResult<()> {
    let _guard = queue_file_lock().lock().expect("antrean");
    let mut queue = read_queue(app);
    queue.retain(|note| !sent_ids.iter().any(|id| id == &note.id));
    write_queue(app, &queue)
}
