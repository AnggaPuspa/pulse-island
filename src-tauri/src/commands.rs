use crate::app_state::AppState;
use crate::features::clipboard::write_text::write_clipboard_text;
use crate::features::clipboard::image_store::write_clipboard_bmp;
use crate::features::clipboard::store::ClipboardItem;
use crate::features::media::worker::{cached_snapshot, run_media_command};
use crate::features::pill::fullscreen::is_fullscreen_busy;
use crate::features::pill::placement::{allow_overlay_focus as focus_overlay, apply_phase_window};
use crate::features::quick_note::credentials::{
    load_second_brain_token, save_reminder_token, save_second_brain_token,
};
use crate::features::quick_note::offline_queue::{enqueue, load_queue, QueuedNote};
use crate::features::quick_note::second_brain::{list_banks as fetch_banks, retain_note};
use crate::features::settings::store::{load_settings as read_settings, save_settings as write_settings};
use crate::features::settings::types::AppSettings;
use crate::shortcuts::register_shortcuts;
use tauri::{AppHandle, Manager, State};

#[tauri::command]
pub fn load_settings(app: AppHandle) -> AppSettings {
    read_settings(&app)
}

#[tauri::command]
pub fn save_settings(
    app: AppHandle,
    settings: AppSettings,
    token: Option<String>,
    reminder_token: Option<String>,
) -> Result<(), String> {
    persist_tokens(token, reminder_token)?;
    write_settings(&app, &settings).map_err(|err| err.message)?;
    let _ = register_shortcuts(&app, &settings);
    crate::features::taskbar::apply_for_settings(settings.transparent_taskbar);
    crate::features::settings::autostart::sync_for_settings(settings.launch_at_startup);
    if let Some(state) = app.try_state::<AppState>() {
        state.planner.wake();
        if settings.modules.notices {
            state.notices.enable_live(app.clone());
        } else {
            state.notices.stop();
        }
    }
    if let Some(window) = app.get_webview_window("main") {
        let (width, height) = crate::features::pill::pointer_state::last_logical_size();
        crate::features::pill::placement::place_pill(&window, &settings, width, height);
        crate::features::pill::appbar::sync_for_window(&window, &settings, is_fullscreen_busy());
    }
    Ok(())
}

fn persist_tokens(token: Option<String>, reminder_token: Option<String>) -> Result<(), String> {
    if let Some(value) = token {
        save_second_brain_token(&value).map_err(|err| err.message)?;
    }
    if let Some(value) = reminder_token {
        save_reminder_token(&value).map_err(|err| err.message)?;
    }
    Ok(())
}

#[tauri::command]
pub fn media_snapshot() -> crate::features::media::snapshot::MediaSnapshot {
    cached_snapshot()
}

#[tauri::command]
pub fn media_toggle() -> Result<(), String> {
    run_media_command("toggle")
}

#[tauri::command]
pub fn media_next() -> Result<(), String> {
    run_media_command("next")
}

#[tauri::command]
pub fn media_previous() -> Result<(), String> {
    run_media_command("previous")
}

#[tauri::command]
pub fn agent_sessions(state: State<AppState>) -> Vec<crate::features::agent_activity::session_store::AgentSession> {
    crate::features::agent_activity::open_apps::snapshot_with_open_apps(&state.sessions)
}

#[tauri::command]
pub fn service_status(state: State<AppState>) -> Vec<crate::features::service_status::health::ServiceStatus> {
    state.services.lock().expect("services").clone()
}

#[tauri::command]
pub fn clipboard_items(state: State<AppState>) -> Vec<ClipboardItem> {
    state.clipboard.items()
}

#[tauri::command]
pub fn clipboard_pause(state: State<AppState>, paused: bool) {
    state.clipboard.set_paused(paused);
}

#[tauri::command]
pub fn clipboard_copy(item: ClipboardItem) -> Result<(), String> {
    if item.kind == "image" {
        return write_clipboard_bmp(&item.payload);
    }
    write_clipboard_text(&item.payload)
}

#[tauri::command]
pub fn clipboard_delete(app: AppHandle, state: State<AppState>, id: String) {
    state.clipboard.remove(&id);
    crate::features::clipboard::image_store::prune_unreferenced_images(&app, &state.clipboard.items());
}

#[tauri::command]
pub fn clipboard_clear(app: AppHandle, state: State<AppState>) {
    state.clipboard.clear();
    crate::features::clipboard::image_store::prune_unreferenced_images(&app, &state.clipboard.items());
}

#[tauri::command]
pub fn submit_note(app: AppHandle, bank_id: String, content: String) -> Result<usize, String> {
    let settings = read_settings(&app);
    let token = load_second_brain_token();
    match retain_note(&settings.second_brain_url, &token, &bank_id, &content) {
        Ok(()) => Ok(load_queue(&app).len()),
        Err(_) => enqueue(
            &app,
            QueuedNote {
                id: uuid::Uuid::new_v4().to_string(),
                bank_id,
                content,
                created_at_ms: chrono::Utc::now().timestamp_millis(),
            },
        )
        .map_err(|err| err.message),
    }
}

#[tauri::command]
pub fn note_queue_count(app: AppHandle) -> usize {
    load_queue(&app).len()
}

#[tauri::command]
pub fn list_banks(app: AppHandle) -> Vec<String> {
    let settings = read_settings(&app);
    fetch_banks(&settings.second_brain_url, &load_second_brain_token()).unwrap_or_else(|_| {
        vec![settings.default_bank]
    })
}

#[tauri::command]
pub fn is_fullscreen() -> bool {
    is_fullscreen_busy()
}

#[tauri::command]
pub fn resize_pill(app: AppHandle, width: f64, height: f64, phase: String, tab: Option<String>) {
    let settings = read_settings(&app);
    apply_phase_window(&app, &settings, &phase, width, height, tab.as_deref());
}

#[tauri::command]
pub fn restore_focus() {
    crate::focus::restore_previous_focus();
}

#[tauri::command]
pub fn allow_overlay_focus(app: AppHandle) {
    focus_overlay(&app);
}

