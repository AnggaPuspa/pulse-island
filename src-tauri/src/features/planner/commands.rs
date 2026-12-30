use super::collapsed::compute_collapsed;
use super::model::{
    CollapsedPlanner, DeleteScope, PlannerEventInput, PlannerTodo, ReminderAction,
};
use super::recurrence::{expand_events, LOCAL_DAY_FMT};
use crate::app_state::AppState;
use crate::features::settings::store::load_settings;
use chrono::Local;
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, State};

#[tauri::command]
pub fn planner_save_event(app: AppHandle, state: State<'_, AppState>, event: PlannerEventInput) -> Result<String, String> {
    let store = state.planner.store().ok_or_else(|| "Planner belum siap.".to_string())?;
    let id = store.save_event(event).map_err(|e| e.message)?;
    state.planner.notify(&app);
    Ok(id)
}

#[tauri::command]
pub fn planner_delete_event(app: AppHandle, state: State<'_, AppState>, id: String, occurrence: Option<String>, scope: DeleteScope) -> Result<(), String> {
    let store = state.planner.store().ok_or_else(|| "Planner belum siap.".to_string())?;
    store.delete_event(&id, occurrence.as_deref(), scope).map_err(|e| e.message)?;
    state.planner.notify(&app);
    Ok(())
}

#[tauri::command]
pub fn planner_clear_events(app: AppHandle, state: State<'_, AppState>) -> Result<(), String> {
    let store = state.planner.store().ok_or_else(|| "Planner belum siap.".to_string())?;
    store.clear_all_events().map_err(|e| e.message)?;
    state.planner.notify(&app);
    Ok(())
}

#[tauri::command]
pub fn planner_save_todo(app: AppHandle, state: State<'_, AppState>, text: String, day: Option<String>) -> Result<PlannerTodo, String> {
    let store = state.planner.store().ok_or_else(|| "Planner belum siap.".to_string())?;
    let todo = store.save_todo(&text, day.as_deref()).map_err(|e| e.message)?;
    state.planner.notify(&app);
    Ok(todo)
}

#[tauri::command]
pub fn planner_toggle_todo(app: AppHandle, state: State<'_, AppState>, id: String) -> Result<(), String> {
    let store = state.planner.store().ok_or_else(|| "Planner belum siap.".to_string())?;
    store.toggle_todo(&id).map_err(|e| e.message)?;
    state.planner.notify(&app);
    Ok(())
}

#[tauri::command]
pub fn planner_move_todo(app: AppHandle, state: State<'_, AppState>, id: String, day: Option<String>) -> Result<(), String> {
    let store = state.planner.store().ok_or_else(|| "Planner belum siap.".to_string())?;
    store.move_todo(&id, day.as_deref()).map_err(|e| e.message)?;
    state.planner.notify(&app);
    Ok(())
}

#[tauri::command]
pub fn planner_delete_todo(app: AppHandle, state: State<'_, AppState>, id: String) -> Result<(), String> {
    let store = state.planner.store().ok_or_else(|| "Planner belum siap.".to_string())?;
    store.delete_todo(&id).map_err(|e| e.message)?;
    state.planner.notify(&app);
    Ok(())
}

#[tauri::command]
pub fn planner_todo_to_event(app: AppHandle, state: State<'_, AppState>, id: String, start_local: String, end_local: String) -> Result<String, String> {
    let store = state.planner.store().ok_or_else(|| "Planner belum siap.".to_string())?;
    let title = store.get_todo_text(&id).ok_or_else(|| "To-do tidak ditemukan.".to_string())?;
    let event_id = store.save_event(PlannerEventInput {
        id: None, title, notes: String::new(), start_local, end_local,
        all_day: false, rrule: None, until_local: None, remind_minutes: Some(15), source_notice_id: None,
    }).map_err(|e| e.message)?;
    state.planner.notify(&app);
    Ok(event_id)
}

#[tauri::command]
pub fn planner_save_note(app: AppHandle, state: State<'_, AppState>, day: String, text: String) -> Result<(), String> {
    let store = state.planner.store().ok_or_else(|| "Planner belum siap.".to_string())?;
    store.save_note(&day, &text).map_err(|e| e.message)?;
    state.planner.notify(&app);
    Ok(())
}

#[tauri::command]
pub fn planner_collapsed(app: AppHandle, state: State<'_, AppState>) -> Option<CollapsedPlanner> {
    let store = state.planner.store()?;
    let settings = load_settings(&app);
    if !settings.modules.planner || !settings.planner.show_in_collapsed {
        return None;
    }
    let now = Local::now().naive_local();
    let today_date = now.date();
    let today_str = today_date.format(LOCAL_DAY_FMT).to_string();
    let events = store.list_events();
    let skipped = store.list_skipped_exceptions();
    let today_events = expand_events(&events, &skipped, today_date, today_date);
    let open_todos = store
        .list_todos_for_day(&today_str, &today_str, settings.planner.carry_over_todos, "hide")
        .len() as u32;
    compute_collapsed(now, &today_events, open_todos)
}

#[tauri::command]
pub fn planner_reminder_action(app: AppHandle, state: State<'_, AppState>, event_id: String, occurrence_local: String, action: ReminderAction) -> Result<(), String> {
    let store = state.planner.store().ok_or_else(|| "Planner belum siap.".to_string())?;
    match action {
        ReminderAction::Snooze => {
            let mins = load_settings(&app).planner.default_snooze_minutes.max(1) as i64;
            let until_ms = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_millis() as i64)
                .unwrap_or(0)
                + mins * 60_000;
            store.snooze_reminder(&event_id, &occurrence_local, until_ms);
        }
        ReminderAction::View | ReminderAction::Dismiss => {
            store.handle_reminder(&event_id, &occurrence_local);
        }
    }
    state.planner.notify(&app);
    Ok(())
}
