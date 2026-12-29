use crate::features::quick_note::credentials::load_reminder_token;
use crate::features::routines::client::{complete_item, load_routines, snooze_item, RoutineItem, RoutineSnapshot};
use crate::features::settings::store::load_settings as read_settings;
use crate::features::shelf::store::{add_paths, clear_shelf, load_items, remove_item};
use crate::features::pill::overlay::cursor_over_pill as pill_cursor_over;
use tauri::AppHandle;

#[tauri::command]
pub fn shelf_items(app: AppHandle) -> Vec<crate::features::shelf::store::ShelfItem> {
    load_items(&app)
}

#[tauri::command]
pub fn shelf_add(app: AppHandle, paths: Vec<String>) -> Result<Vec<crate::features::shelf::store::ShelfItem>, String> {
    add_paths(&app, paths).map_err(|err| err.message)
}

#[tauri::command]
pub fn shelf_remove(app: AppHandle, id: String) -> Result<Vec<crate::features::shelf::store::ShelfItem>, String> {
    remove_item(&app, &id).map_err(|err| err.message)
}

#[tauri::command]
pub fn shelf_clear(app: AppHandle) -> Result<Vec<crate::features::shelf::store::ShelfItem>, String> {
    clear_shelf(&app).map_err(|err| err.message)
}

#[tauri::command]
pub fn routine_items(app: AppHandle) -> RoutineSnapshot {
    let settings = read_settings(&app);
    load_routines(&app, &settings.reminder_api_url, &load_reminder_token())
}

#[tauri::command]
pub fn routine_complete(app: AppHandle, item: RoutineItem) -> Result<(), String> {
    let settings = read_settings(&app);
    complete_item(&settings.reminder_api_url, &load_reminder_token(), &item).map_err(|err| err.message)
}

#[tauri::command]
pub fn routine_snooze(app: AppHandle, item: RoutineItem) -> Result<(), String> {
    let settings = read_settings(&app);
    snooze_item(&settings.reminder_api_url, &load_reminder_token(), &item).map_err(|err| err.message)
}

#[tauri::command]
pub fn cursor_over_pill(app: AppHandle) -> bool {
    pill_cursor_over(&app)
}

#[tauri::command]
pub fn taskbar_status(app: AppHandle) -> crate::features::taskbar::TaskbarTransparencyStatus {
    let settings = read_settings(&app);
    crate::features::taskbar::status(settings.transparent_taskbar)
}

#[tauri::command]
pub fn open_dashboard(app: AppHandle) -> Result<(), String> {
    let url = read_settings(&app).dashboard_url;
    if url.trim().is_empty() {
        return Err("Alamat dashboard belum diatur.".into());
    }
    tauri_plugin_opener::open_url(url, None::<&str>).map_err(|err| err.to_string())
}
