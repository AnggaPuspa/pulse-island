use crate::app_error::{AppError, AppResult};
use serde::{Deserialize, Serialize};

const BLOCKED: [&str; 6] = ["prompt", "response", "transcript", "message", "content", "text"];

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentEvent {
    pub agent: String,
    pub session_id: String,
    pub project: String,
    pub status: String,
    pub summary: String,
}

pub fn read_agent_event(raw: &serde_json::Value) -> AppResult<AgentEvent> {
    let object = raw
        .as_object()
        .ok_or_else(|| AppError::new("Event agent harus berupa objek JSON."))?;
    for key in BLOCKED {
        if object.contains_key(key) {
            return Err(AppError::new(format!("Event agent tidak boleh memuat field {key}.")));
        }
    }
    let agent = required_text(object.get("agent"), "agent")?;
    if !["kiro", "claude-code", "cursor", "codex", "antigravity"].contains(&agent.as_str()) {
        return Err(AppError::new(format!("Nama agent tidak dikenali: {agent}.")));
    }
    let status = required_text(object.get("status"), "status")?;
    if !["running", "done", "error", "inactive"].contains(&status.as_str()) {
        return Err(AppError::new(format!("Status agent tidak dikenali: {status}.")));
    }
    Ok(AgentEvent {
        agent,
        session_id: required_text(object.get("sessionId"), "sessionId")?,
        project: optional_text(object.get("project"), "proyek tidak diketahui"),
        status,
        summary: optional_text(object.get("summary"), "").chars().take(140).collect(),
    })
}

fn required_text(value: Option<&serde_json::Value>, field: &str) -> AppResult<String> {
    value
        .and_then(|item| item.as_str())
        .map(str::trim)
        .filter(|item| !item.is_empty())
        .map(str::to_string)
        .ok_or_else(|| AppError::new(format!("Field {field} wajib berupa teks.")))
}

fn optional_text(value: Option<&serde_json::Value>, fallback: &str) -> String {
    value
        .and_then(|item| item.as_str())
        .map(str::trim)
        .filter(|item| !item.is_empty())
        .unwrap_or(fallback)
        .to_string()
}
