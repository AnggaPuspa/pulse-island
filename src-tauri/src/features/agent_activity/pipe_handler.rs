use super::activity_label::format_agent_activity;
use super::event_reader::AgentEvent;
use super::pending::{PendingBroker, PendingOption, PendingRequest};
use super::session_store::{now_ms, SessionStore};
use super::status_map::{
    build_decision_json, map_event_state, map_stop_state, normalize_tool, summarize_tool_detail,
};
use super::transcript_watch::watch_claude_transcript;
use crate::features::settings::store::load_settings;
use serde_json::Value;
use std::sync::Arc;
use std::time::Duration;
use tauri::{AppHandle, Emitter};

const APPROVAL_TIMEOUT_SECS: u64 = 30 * 60;

pub fn handle_pipe_json(
    raw: &str,
    store: &Arc<SessionStore>,
    broker: &Arc<PendingBroker>,
    app: &AppHandle,
) -> Option<String> {
    let parsed: Value = serde_json::from_str(raw.trim()).ok()?;
    let tool = normalize_tool(parsed.get("agent").and_then(Value::as_str).unwrap_or("claude-code"));
    let session_id = parsed
        .get("sessionId")
        .or_else(|| parsed.get("session_id"))
        .and_then(Value::as_str)
        .unwrap_or("unknown-session")
        .to_string();
    let project = parsed
        .get("project")
        .and_then(Value::as_str)
        .unwrap_or("proyek tidak diketahui")
        .to_string();
    let event_name = parsed
        .get("eventName")
        .or_else(|| parsed.get("hook_event_name"))
        .and_then(Value::as_str)
        .unwrap_or("unknown")
        .to_string();
    let notif_type = parsed.get("notification_type").and_then(Value::as_str);
    let tool_name = parsed.get("tool_name").and_then(Value::as_str);
    let tool_input = parsed.get("tool_input");
    let perm_mode = parsed.get("permission_mode").and_then(Value::as_str).unwrap_or("");
    let fully_idle = parsed.get("fullyIdle").or_else(|| parsed.get("fully_idle")).and_then(Value::as_bool);
    let term_reason = parsed.get("terminationReason").or_else(|| parsed.get("termination_reason")).and_then(Value::as_str);
    let invocation_num = parsed.get("invocationNum").or_else(|| parsed.get("invocation_num")).and_then(Value::as_u64);
    let is_stop = event_name.eq_ignore_ascii_case("Stop");
    let state_str = if is_stop {
        map_stop_state(fully_idle, term_reason)
    } else {
        map_event_state(&event_name, notif_type, tool_name)
    };
    let session_key = format!("{tool}:{session_id}");

    // Any progress event cancels stale pending requests for the same session.
    if matches!(state_str, "working" | "done" | "error" | "interrupted" | "closed") {
        broker.cancel_for_session(&session_key);
    }

    let settings = load_settings(app);
    let is_blocking_approval = event_name.eq_ignore_ascii_case("PermissionRequest")
        && settings.agents.mode_for(&tool) == "answer"
        && perm_mode != "auto"
        && perm_mode != "bypassPermissions";
    let is_claude_question = tool == "claude-code"
        && event_name.eq_ignore_ascii_case("PreToolUse")
        && tool_name.map(|t| t.eq_ignore_ascii_case("AskUserQuestion")).unwrap_or(false)
        && settings.agents.mode_for(&tool) == "answer";

    let summary = if is_blocking_approval || is_claude_question {
        tool_name.map(|t| summarize_tool_detail(t, tool_input)).unwrap_or_else(|| event_name.clone())
    } else if is_stop && fully_idle == Some(false) {
        "Menunggu tugas latar...".into()
    } else {
        format_agent_activity(&event_name, tool_name, tool_input, invocation_num)
    };

    if !is_blocking_approval && !is_claude_question {
        store.apply(AgentEvent {
            agent: tool,
            session_id,
            project,
            status: state_str.into(),
            summary,
        });
        emit_sessions(app, store);
        return None;
    }

    let request_id = uuid::Uuid::new_v4().to_string();
    let kind = if is_claude_question { "question" } else { "approval" };
    let suggestions = parsed.get("permission_suggestions").cloned();
    let options = build_options(&tool, kind, suggestions.as_ref());
    let pending = PendingRequest {
        id: request_id.clone(),
        kind: kind.into(),
        tool_name: tool_name.unwrap_or("Tool").into(),
        detail: summary.clone(),
        options,
        mode: "answer".into(),
        expires_at: now_ms() + (APPROVAL_TIMEOUT_SECS as i64 * 1000),
        questions: if is_claude_question {
            tool_input.and_then(|v| v.get("questions")).cloned()
        } else {
            None
        },
    };
    let rx = broker.register(
        session_key.clone(),
        tool.clone(),
        event_name.clone(),
        pending.clone(),
        suggestions.clone(),
    );
    store.apply_with_pending(
        AgentEvent {
            agent: tool.clone(),
            session_id,
            project,
            status: kind.into(),
            summary,
        },
        Some(pending.clone()),
    );
    let _ = app.emit("agents://request", &pending);
    emit_sessions(app, store);

    let _watcher = if tool == "claude-code" {
        parsed.get("transcript_path").and_then(Value::as_str).and_then(|tp| {
            let app_clone = app.clone();
            let store_clone = Arc::clone(store);
            let key_clone = session_key.clone();
            watch_claude_transcript(tp.into(), request_id.clone(), Arc::clone(broker), move || {
                store_clone.clear_pending(&key_clone, "working");
                emit_sessions(&app_clone, &store_clone);
            })
        })
    } else {
        None
    };

    let answer = broker.wait_with_timeout(&request_id, rx, Duration::from_secs(APPROVAL_TIMEOUT_SECS));
    store.clear_pending(&session_key, "working");
    emit_sessions(app, store);

    let ans = answer?;
    build_decision_json(
        &tool,
        &event_name,
        &ans.key,
        suggestions.as_ref(),
        ans.answers.as_ref(),
    )
}

fn build_options(tool: &str, kind: &str, suggestions: Option<&Value>) -> Vec<PendingOption> {
    if kind == "question" {
        return vec![PendingOption { key: "handback".into(), label: "Tangani di tool".into() }];
    }
    let mut opts = vec![
        PendingOption { key: "allow".into(), label: "Izinkan".into() },
        PendingOption { key: "deny".into(), label: "Tolak".into() },
    ];
    if tool == "claude-code" && suggestions.and_then(Value::as_array).map(|a| !a.is_empty()).unwrap_or(false) {
        opts.push(PendingOption { key: "always".into(), label: "Selalu izinkan".into() });
    }
    opts.push(PendingOption { key: "handback".into(), label: "Tangani di tool".into() });
    opts
}

fn emit_sessions(app: &AppHandle, store: &SessionStore) {
    let snap = store.snapshot();
    let _ = app.emit("agents://sessions", &snap);
    let _ = app.emit("agents-changed", ());
}
