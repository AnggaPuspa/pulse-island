use serde_json::{json, Value};

pub fn normalize_tool(tool: &str) -> String {
    match tool.trim().to_lowercase().as_str() {
        "claude" | "claude-code" => "claude-code".into(),
        "codex" => "codex".into(),
        "cursor" => "cursor".into(),
        "kiro" => "kiro".into(),
        "grok" | "grok-build" | "grok-cli" => "grok".into(),
        "antigravity" | "agy" => "antigravity".into(),
        other => other.to_string(),
    }
}

pub fn map_event_state(event_name: &str, notification_type: Option<&str>, tool_name: Option<&str>) -> &'static str {
    let ev = event_name.trim().to_lowercase();
    let tname = tool_name.unwrap_or("").trim().to_lowercase();
    match ev.as_str() {
        "sessionstart" => "idle",
        "userpromptsubmit"
        | "beforesubmitprompt"
        | "posttooluse"
        | "subagentstart"
        | "subagentstop"
        | "preinvocation"
        | "postinvocation"
        | "afteragentresponse" => "working",
        "permissionrequest" => "approval",
        "pretooluse" if tname == "askuserquestion" || tname == "request_user_input" => "question",
        "pretooluse" => "working",
        "notification" => {
            match notification_type.unwrap_or("").to_lowercase().as_str() {
                "permission_prompt" => "approval",
                "idle_prompt" => "idle",
                _ => "working",
            }
        }
        "stop" => "done",
        "stopfailure" => "error",
        "stopcancelled" | "interrupt" => "interrupted",
        "posttoolusefailure" => "working",
        "sessionend" => "closed",
        _ if ev.contains("error") || ev.contains("fail") => "error",
        _ if ev.contains("stop") || ev.contains("end") => "done",
        _ => "working",
    }
}

pub fn map_stop_state(fully_idle: Option<bool>, term_reason: Option<&str>) -> &'static str {
    if fully_idle == Some(false) {
        return "working";
    }
    let reason = term_reason.unwrap_or("").trim().to_ascii_uppercase();
    if reason.contains("ERROR") || reason == "MAX_TOKEN_BUDGET_EXCEEDED" {
        return "error";
    }
    if reason.contains("CANCEL") {
        return "interrupted";
    }
    "done"
}

pub fn build_decision_json(
    tool: &str,
    event_name: &str,
    key: &str,
    updated_permissions: Option<&Value>,
    updated_input: Option<&Value>,
) -> Option<String> {
    let norm = normalize_tool(tool);
    if key == "handback" || key.is_empty() {
        return None;
    }
    if event_name.eq_ignore_ascii_case("PreToolUse") && norm == "claude-code" {
        if let Some(input) = updated_input {
            return Some(
                json!({
                    "hookSpecificOutput": {
                        "hookEventName": "PreToolUse",
                        "permissionDecision": "allow",
                        "updatedInput": input
                    }
                })
                .to_string(),
            );
        }
        return None;
    }
    if !event_name.eq_ignore_ascii_case("PermissionRequest") {
        return None;
    }
    let mut decision = match key {
        "allow" | "always" => json!({ "behavior": "allow" }),
        "deny" => json!({ "behavior": "deny", "message": "Ditolak dari PulseIsland." }),
        _ => return None,
    };
    // Per official Codex hooks docs, never emit updatedPermissions/updatedInput/interrupt for Codex.
    if norm == "claude-code" && key == "always" {
        if let Some(perms) = updated_permissions {
            decision["updatedPermissions"] = perms.clone();
        }
    }
    Some(
        json!({
            "hookSpecificOutput": {
                "hookEventName": "PermissionRequest",
                "decision": decision
            }
        })
        .to_string(),
    )
}

pub fn summarize_tool_detail(tool_name: &str, tool_input: Option<&Value>) -> String {
    let Some(obj) = tool_input.and_then(Value::as_object) else {
        return tool_name.to_string();
    };
    for key in [
        "toolSummary", "CommandLine", "Path", "TargetFile", "focus", "Query",
        "command", "file_path", "path", "url", "question", "query",
    ] {
        if let Some(val) = obj.get(key).and_then(Value::as_str) {
            let trimmed = val.trim();
            if !trimmed.is_empty() {
                return trimmed.chars().take(180).collect();
            }
        }
    }
    if let Some(questions) = obj.get("questions").and_then(Value::as_array) {
        if let Some(q) = questions.first().and_then(|v| v.get("question")).and_then(Value::as_str) {
            return q.chars().take(180).collect();
        }
    }
    tool_name.to_string()
}

#[cfg(test)]
mod tests {
    use super::{build_decision_json, map_event_state, map_stop_state};
    use serde_json::json;

    #[test]
    fn handles_stop_fully_idle_and_grok_events() {
        assert_eq!(map_stop_state(Some(false), Some("NO_TOOL_CALL")), "working");
        assert_eq!(map_stop_state(Some(true), Some("NO_TOOL_CALL")), "done");
        assert_eq!(map_stop_state(None, Some("USER_CANCELED")), "interrupted");
        assert_eq!(map_stop_state(Some(true), Some("ERROR")), "error");
        assert_eq!(map_event_state("StopCancelled", None, None), "interrupted");
        assert_eq!(map_event_state("PostToolUseFailure", None, None), "working");
    }

    #[test]
    fn maps_claude_and_codex_events_accurately() {
        assert_eq!(map_event_state("SessionStart", None, None), "idle");
        assert_eq!(map_event_state("UserPromptSubmit", None, None), "working");
        assert_eq!(map_event_state("PostToolUse", None, None), "working");
        assert_eq!(map_event_state("PermissionRequest", None, Some("Bash")), "approval");
        assert_eq!(map_event_state("PreToolUse", None, Some("AskUserQuestion")), "question");
        assert_eq!(map_event_state("PreToolUse", None, Some("request_user_input")), "question");
        assert_eq!(map_event_state("Notification", Some("permission_prompt"), None), "approval");
        assert_eq!(map_event_state("Stop", None, None), "done");
        assert_eq!(map_event_state("StopFailure", None, None), "error");
        assert_eq!(map_event_state("Interrupt", None, None), "interrupted");
        assert_eq!(map_event_state("SessionEnd", None, None), "closed");
    }

    #[test]
    fn codex_never_receives_updated_permissions_or_input() {
        let perms = json!([{ "type": "addRules", "rules": [] }]);
        let codex = build_decision_json("codex", "PermissionRequest", "always", Some(&perms), None)
            .expect("codex allow");
        assert!(codex.contains("\"behavior\":\"allow\""));
        assert!(!codex.contains("updatedPermissions"));
        assert!(!codex.contains("updatedInput"));

        let claude = build_decision_json("claude-code", "PermissionRequest", "always", Some(&perms), None)
            .expect("claude always");
        assert!(claude.contains("updatedPermissions"));
        assert_eq!(build_decision_json("claude-code", "PermissionRequest", "handback", None, None), None);
        assert_eq!(build_decision_json("codex", "PreToolUse", "allow", None, Some(&json!({}))), None);
    }
}
