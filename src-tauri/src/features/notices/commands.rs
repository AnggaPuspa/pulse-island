use super::listener;
use super::model::{NoticeAccessInfo, NoticesSnapshot};
use crate::app_state::AppState;
use crate::features::clipboard::write_text::write_clipboard_text;
use crate::features::planner::model::PlannerEventInput;
use crate::features::settings::store::{load_settings, save_settings};
use tauri::{AppHandle, State};

#[tauri::command]
pub fn notices_get_access(state: State<AppState>) -> NoticeAccessInfo {
    state.notices.snapshot().access
}

#[tauri::command]
pub fn notices_live_call(state: State<AppState>) -> super::mic_parse::LiveCallSnapshot {
    state.notices.mic.snapshot()
}

#[tauri::command]
pub fn notices_request_access(app: AppHandle, state: State<AppState>) -> Result<NoticeAccessInfo, String> {
    let (tx, rx) = std::sync::mpsc::channel();
    app.run_on_main_thread(move || {
        let _ = tx.send(listener::request_access_sync());
    })
    .map_err(|err| err.to_string())?;
    let status = rx
        .recv_timeout(std::time::Duration::from_secs(30))
        .unwrap_or_else(|_| listener::get_access_status());
    state.notices.set_access_status(&app, status.clone());
    if status == "allowed" {
        state.notices.reconcile(&app, true);
    }
    Ok(state.notices.snapshot().access)
}

#[tauri::command]
pub fn notices_list(app: AppHandle, state: State<AppState>, refresh: Option<bool>) -> NoticesSnapshot {
    if refresh.unwrap_or(false) {
        state.notices.reconcile(&app, false);
    }
    state.notices.snapshot()
}

#[tauri::command]
pub fn notices_mark_read(app: AppHandle, state: State<AppState>, ids: Vec<String>) {
    state.notices.mark_read(&app, &ids);
}

#[tauri::command]
pub fn notices_remove(app: AppHandle, state: State<AppState>, id: String) -> Result<bool, String> {
    state.notices.remove(&app, &id)
}

#[tauri::command]
pub fn notices_clear(app: AppHandle, state: State<AppState>) {
    state.notices.clear(&app);
}

#[tauri::command]
pub fn notices_copy_otp(state: State<AppState>, id: String) -> Result<(), String> {
    let item = state
        .notices
        .snapshot()
        .items
        .into_iter()
        .find(|it| it.id == id)
        .ok_or_else(|| "Notifikasi tidak ditemukan.".to_string())?;
    let code = item.otp.ok_or_else(|| "Kode verifikasi tidak ditemukan.".to_string())?;
    write_clipboard_text(&code)
}

#[tauri::command]
pub fn notices_set_app_rule(
    app: AppHandle,
    state: State<AppState>,
    app_id: String,
    rule: String,
) -> Result<(), String> {
    if !["allow", "silent", "ignore"].contains(&rule.as_str()) {
        return Err(format!("Aturan tidak valid: {rule}"));
    }
    let mut settings = load_settings(&app);
    settings.notices.app_rules.insert(app_id, rule);
    save_settings(&app, &settings).map_err(|e| e.message)?;
    state.notices.emit_changed(&app);
    Ok(())
}

fn open_ms_settings(uri: &str) -> Result<(), String> {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let _ = std::process::Command::new("cmd")
            .args(["/C", "start", "", uri])
            .creation_flags(CREATE_NO_WINDOW)
            .spawn();
    }
    Ok(())
}

#[tauri::command]
pub fn notices_open_privacy_settings() -> Result<(), String> {
    open_ms_settings("ms-settings:privacy-notifications")
}

#[tauri::command]
pub fn notices_open_windows_settings() -> Result<(), String> {
    open_ms_settings("ms-settings:notifications")
}

#[tauri::command]
pub fn notices_push_internal(
    app: AppHandle,
    state: State<AppState>,
    title: String,
    body: String,
    source: String,
    play_sound: Option<bool>,
) {
    state.notices.push_internal(&app, title, body, &source, true);
    if play_sound.unwrap_or(false) {
        super::ops::play_native_chime();
    }
}

#[tauri::command]
pub fn notices_open_app(app_id: String) -> Result<(), String> {
    let trimmed = app_id.trim();
    if trimmed.is_empty()
        || !trimmed
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-' | '!' | '\\' | '{' | '}'))
    {
        return Err("ID aplikasi tidak valid.".into());
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let target = format!(r"shell:AppsFolder\{trimmed}");
        std::process::Command::new("explorer.exe")
            .arg(target)
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()
            .map_err(|e| format!("Gagal membuka aplikasi: {e}"))?;
    }
    Ok(())
}

#[tauri::command]
pub fn notices_add_to_planner(
    app: AppHandle,
    state: State<AppState>,
    id: String,
    kind: String,
) -> Result<(), String> {
    let item = state
        .notices
        .snapshot()
        .items
        .into_iter()
        .find(|it| it.id == id)
        .ok_or_else(|| "Notifikasi tidak ditemukan.".to_string())?;
    let store = state
        .planner
        .store()
        .ok_or_else(|| "Planner belum siap.".to_string())?;
    let title = if item.title.trim().is_empty() {
        item.body.chars().take(60).collect::<String>()
    } else {
        item.title.clone()
    };
    let today = chrono::Local::now().format("%Y-%m-%d").to_string();
    if kind == "todo" {
        store.save_todo(&title, Some(&today)).map_err(|e| e.message)?;
    } else {
        let now = chrono::Local::now();
        let start = now.format("%Y-%m-%dT%H:%M").to_string();
        let end = (now + chrono::Duration::minutes(30)).format("%Y-%m-%dT%H:%M").to_string();
        let draft = PlannerEventInput {
            id: None,
            title,
            notes: item.body,
            start_local: start,
            end_local: end,
            all_day: false,
            rrule: None,
            until_local: None,
            remind_minutes: Some(15),
            source_notice_id: Some(item.id),
        };
        store.save_event(draft).map_err(|e| e.message)?;
    }
    state.planner.notify(&app);
    Ok(())
}
