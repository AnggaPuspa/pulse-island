use super::types::AppSettings;
use crate::app_error::{AppError, AppResult};
use std::fs;
use std::path::PathBuf;
use std::sync::{OnceLock, RwLock};
use tauri::{AppHandle, Manager};

const SETTINGS_FILE: &str = "settings.json";
static SETTINGS_CACHE: OnceLock<RwLock<Option<AppSettings>>> = OnceLock::new();

fn settings_cache() -> &'static RwLock<Option<AppSettings>> {
    SETTINGS_CACHE.get_or_init(|| RwLock::new(None))
}

fn read_cached_settings() -> Option<AppSettings> {
    settings_cache().read().ok()?.clone()
}

fn write_cached_settings(settings: &AppSettings) {
    if let Ok(mut guard) = settings_cache().write() {
        *guard = Some(settings.clone());
    }
}

pub fn settings_path(app: &AppHandle) -> AppResult<PathBuf> {
    let dir = app
        .path()
        .app_data_dir()
        .map_err(|err| AppError::new(format!("folder data aplikasi tidak tersedia: {err}")))?;
    fs::create_dir_all(&dir).map_err(|err| AppError::new(format!("gagal membuat folder data: {err}")))?;
    Ok(dir.join(SETTINGS_FILE))
}

pub fn load_settings(app: &AppHandle) -> AppSettings {
    if let Some(cached) = read_cached_settings() {
        return cached;
    }
    let settings = read_settings_from_disk(app);
    write_cached_settings(&settings);
    settings
}

fn read_settings_from_disk(app: &AppHandle) -> AppSettings {
    let mut settings = AppSettings::default();
    apply_env(&mut settings);
    if let Ok(path) = settings_path(app) {
        if let Ok(raw) = fs::read_to_string(path) {
            if let Ok(saved) = serde_json::from_str::<AppSettings>(&raw) {
                settings = saved;
            }
        }
    }
    settings
}

pub fn save_settings(app: &AppHandle, settings: &AppSettings) -> AppResult<()> {
    let path = settings_path(app)?;
    let raw = serde_json::to_string_pretty(settings)
        .map_err(|err| AppError::new(format!("pengaturan tidak bisa diserialisasi: {err}")))?;
    fs::write(path, raw).map_err(|err| AppError::new(format!("gagal menulis pengaturan: {err}")))?;
    write_cached_settings(settings);
    Ok(())
}

fn apply_env(settings: &mut AppSettings) {
    if let Ok(url) = std::env::var("SECOND_BRAIN_API_URL") {
        settings.second_brain_url = url;
    }
    if let Ok(bank) = std::env::var("SECOND_BRAIN_DEFAULT_BANK") {
        settings.default_bank = bank;
    }
    if let Ok(url) = std::env::var("DASHBOARD_URL") {
        settings.dashboard_url = url;
    }
    if let Ok(url) = std::env::var("STATUS_SECOND_BRAIN_HEALTH_URL") {
        settings.status_second_brain_url = url;
    }
    if let Ok(url) = std::env::var("STATUS_DRIVE_HEALTH_URL") {
        settings.status_drive_url = url;
    }
    if let Ok(url) = std::env::var("STATUS_REMINDER_HEALTH_URL") {
        settings.status_reminder_url = url;
    }
    if let Ok(url) = std::env::var("REMINDER_API_URL") {
        settings.reminder_api_url = url;
    }
    if let Ok(port) = std::env::var("PULSE_HOOK_PORT") {
        if let Ok(parsed) = port.parse::<u16>() {
            settings.hook_port = parsed;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{read_cached_settings, settings_cache, write_cached_settings};
    use crate::features::settings::types::AppSettings;

    #[test]
    fn cache_stores_and_updates_settings() {
        if let Ok(mut guard) = settings_cache().write() {
            *guard = None;
        }
        assert!(read_cached_settings().is_none());

        let mut first = AppSettings::default();
        first.top_offset_px = 18;
        write_cached_settings(&first);
        assert_eq!(read_cached_settings().map(|s| s.top_offset_px), Some(18));

        let mut updated = first;
        updated.top_offset_px = 26;
        updated.do_not_disturb = true;
        write_cached_settings(&updated);
        let cached = read_cached_settings().expect("cached settings");
        assert_eq!(cached.top_offset_px, 26);
        assert!(cached.do_not_disturb);
    }
}
