use super::hook_install::{detect_tools, install_hook, remove_hook, resolve_hook_exe, tool_config_path, DetectedTool};
use super::pending::PendingAnswer;
use super::session_store::AgentSession;
use crate::app_state::AppState;
use crate::features::settings::store::{load_settings, save_settings};
use tauri::{AppHandle, Emitter, State};

#[tauri::command]
pub fn agents_list_sessions(state: State<AppState>) -> Vec<AgentSession> {
    super::open_apps::snapshot_with_open_apps(&state.sessions)
}

#[tauri::command]
pub fn agents_answer(
    app: AppHandle,
    state: State<AppState>,
    request_id: String,
    key: String,
    answers: Option<serde_json::Value>,
) -> Result<(), String> {
    let ans = PendingAnswer { key, answers };
    let session_key = state
        .agent_broker
        .resolve(&request_id, Some(ans))
        .ok_or_else(|| "Permintaan sudah ditutup atau kedaluwarsa.".to_string())?;
    state.sessions.clear_pending(&session_key, "working");
    let snap = state.sessions.snapshot();
    let _ = app.emit("agents://sessions", &snap);
    let _ = app.emit("agents-changed", ());
    Ok(())
}

#[tauri::command]
pub fn agents_hand_back(
    app: AppHandle,
    state: State<AppState>,
    request_id: String,
) -> Result<(), String> {
    let session_key = state
        .agent_broker
        .resolve(&request_id, None)
        .ok_or_else(|| "Permintaan sudah ditutup.".to_string())?;
    state.sessions.clear_pending(&session_key, "working");
    let snap = state.sessions.snapshot();
    let _ = app.emit("agents://sessions", &snap);
    let _ = app.emit("agents-changed", ());
    Ok(())
}

#[tauri::command]
pub fn agents_detect_tools(app: AppHandle) -> Vec<DetectedTool> {
    let settings = load_settings(&app);
    detect_tools(&settings.agents)
}

#[tauri::command]
pub fn agents_install_hooks(app: AppHandle, tool: String) -> Result<Vec<DetectedTool>, String> {
    install_hook(&tool)?;
    let settings = load_settings(&app);
    Ok(detect_tools(&settings.agents))
}

#[tauri::command]
pub fn agents_remove_hooks(app: AppHandle, tool: String) -> Result<Vec<DetectedTool>, String> {
    remove_hook(&tool)?;
    let settings = load_settings(&app);
    Ok(detect_tools(&settings.agents))
}

#[tauri::command]
pub fn agents_hook_status(tool: String) -> String {
    let Some((_, cfg)) = tool_config_path(&tool) else {
        return "not-installed".into();
    };
    let exe = resolve_hook_exe().to_string_lossy().to_string();
    super::hook_install::inspect_file_status(&tool, &cfg, &exe).into()
}

#[tauri::command]
pub fn agents_set_tool_mode(app: AppHandle, tool: String, mode: String) -> Result<Vec<DetectedTool>, String> {
    if !["answer", "notify"].contains(&mode.as_str()) {
        return Err(format!("Mode tidak valid: {mode}"));
    }
    let mut settings = load_settings(&app);
    settings.agents.tool_modes.insert(tool, mode);
    save_settings(&app, &settings).map_err(|e| e.message)?;
    Ok(detect_tools(&settings.agents))
}
