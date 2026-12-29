use serde_json::{json, Value};

const CLAUDE_EVENTS: &[(&str, bool)] = &[
    ("SessionStart", false),
    ("UserPromptSubmit", false),
    ("PreToolUse", true),
    ("PostToolUse", false),
    ("PermissionRequest", true),
    ("SubagentStart", false),
    ("SubagentStop", false),
    ("Notification", false),
    ("Stop", false),
    ("StopFailure", false),
    ("SessionEnd", false),
];

const CODEX_EVENTS: &[(&str, u32)] = &[
    ("SessionStart", 10),
    ("UserPromptSubmit", 10),
    ("PreToolUse", 1800),
    ("PostToolUse", 10),
    ("PermissionRequest", 1800),
    ("SubagentStart", 10),
    ("SubagentStop", 10),
    ("Stop", 10),
    ("Interrupt", 3),
    ("SessionEnd", 3),
];

pub fn hook_marker(exe_path: &str) -> String {
    exe_path.replace("\\\\", "/").replace('\\', "/").to_lowercase()
}

pub fn entry_is_ours(entry: &Value, marker: &str) -> bool {
    let text = entry.to_string().replace("\\\\", "/").replace('\\', "/").to_lowercase();
    text.contains("pulse-island-hook.exe") || (!marker.is_empty() && text.contains(marker))
}

pub fn merge_claude_settings(existing: &Value, exe_path: &str) -> Value {
    let mut root = existing.as_object().cloned().unwrap_or_default();
    let mut hooks = root
        .get("hooks")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    let marker = hook_marker(exe_path);

    for (event, is_blocking) in CLAUDE_EVENTS {
        let mut arr = hooks
            .get(*event)
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        arr.retain(|item| !entry_is_ours(item, &marker));
        let mut cmd = json!({
            "type": "command",
            "command": exe_path,
            "args": ["claude-code"],
            "timeout": if *is_blocking { 1800 } else { 10 }
        });
        if *event == "SessionEnd" {
            cmd["timeout"] = json!(1);
        }
        let rule = if matches!(*event, "PermissionRequest" | "PreToolUse" | "PostToolUse") {
            json!({ "matcher": "*", "hooks": [cmd] })
        } else {
            json!({ "hooks": [cmd] })
        };
        arr.push(rule);
        hooks.insert((*event).into(), Value::Array(arr));
    }
    root.insert("hooks".into(), Value::Object(hooks));
    Value::Object(root)
}

pub fn merge_codex_hooks(existing: &Value, exe_path: &str) -> Value {
    let mut root = existing.as_object().cloned().unwrap_or_default();
    let mut hooks = root
        .get("hooks")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    let marker = hook_marker(exe_path);
    let ps_cmd = format!("& '{exe_path}' codex");

    for (event, timeout) in CODEX_EVENTS {
        let mut arr = hooks
            .get(*event)
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        arr.retain(|item| !entry_is_ours(item, &marker));
        let cmd = json!({
            "type": "command",
            "command": format!("\"{exe_path}\" codex"),
            "commandWindows": ps_cmd,
            "timeout": *timeout
        });
        let rule = if matches!(*event, "PermissionRequest" | "PreToolUse") {
            json!({ "matcher": "*", "hooks": [cmd] })
        } else {
            json!({ "hooks": [cmd] })
        };
        arr.push(rule);
        hooks.insert((*event).into(), Value::Array(arr));
    }
    root.insert("hooks".into(), Value::Object(hooks));
    Value::Object(root)
}

pub fn remove_our_hooks(existing: &Value, exe_path: &str) -> Value {
    let mut root = existing.as_object().cloned().unwrap_or_default();
    let marker = hook_marker(exe_path);
    if let Some(hooks) = root.get_mut("hooks").and_then(Value::as_object_mut) {
        let keys: Vec<String> = hooks.keys().cloned().collect();
        for key in keys {
            if let Some(arr) = hooks.get_mut(&key).and_then(Value::as_array_mut) {
                arr.retain(|item| !entry_is_ours(item, &marker));
            }
            if hooks.get(&key).and_then(Value::as_array).map(|a| a.is_empty()).unwrap_or(false) {
                hooks.remove(&key);
            }
        }
    }
    Value::Object(root)
}

pub fn inspect_hook_status(existing: &Value, exe_path: &str) -> &'static str {
    let Some(hooks) = existing.get("hooks").and_then(Value::as_object) else {
        return "not-installed";
    };
    let expected = hook_marker(exe_path);
    let mut found_any = false;
    let mut found_exact = false;
    for arr in hooks.values().filter_map(Value::as_array) {
        for item in arr {
            let text = item.to_string().replace("\\\\", "/").replace('\\', "/").to_lowercase();
            if text.contains("pulse-island-hook.exe") {
                found_any = true;
                if text.contains(&expected) {
                    found_exact = true;
                }
            }
        }
    }
    if !found_any {
        "not-installed"
    } else if found_exact {
        "installed"
    } else {
        "needs-update"
    }
}

#[cfg(test)]
mod tests {
    use super::{inspect_hook_status, merge_claude_settings, merge_codex_hooks, remove_our_hooks};
    use serde_json::json;

    #[test]
    fn merge_and_remove_preserve_existing_user_settings_and_hooks() {
        let initial = json!({
            "theme": "dark",
            "hooks": {
                "Stop": [{ "hooks": [{ "type": "command", "command": "other-tool.exe" }] }]
            }
        });
        let merged = merge_claude_settings(&initial, "C:\\Apps\\PulseIsland\\pulse-island-hook.exe");
        assert_eq!(merged["theme"], "dark");
        assert_eq!(inspect_hook_status(&merged, "C:\\Apps\\PulseIsland\\pulse-island-hook.exe"), "installed");
        assert_eq!(inspect_hook_status(&merged, "D:\\Moved\\pulse-island-hook.exe"), "needs-update");
        assert_eq!(merged["hooks"]["Stop"].as_array().unwrap().len(), 2);

        let cleaned = remove_our_hooks(&merged, "C:\\Apps\\PulseIsland\\pulse-island-hook.exe");
        assert_eq!(cleaned["theme"], "dark");
        assert_eq!(cleaned["hooks"]["Stop"].as_array().unwrap().len(), 1);
        assert_eq!(inspect_hook_status(&cleaned, "C:\\Apps\\PulseIsland\\pulse-island-hook.exe"), "not-installed");
    }

    #[test]
    fn codex_sets_command_windows_and_short_timeouts() {
        let merged = merge_codex_hooks(&json!({}), "C:\\Program Files\\PulseIsland\\pulse-island-hook.exe");
        let interrupt = &merged["hooks"]["Interrupt"][0]["hooks"][0];
        assert_eq!(interrupt["timeout"], 3);
        assert!(interrupt["commandWindows"].as_str().unwrap().starts_with("& 'C:\\Program Files"));
    }
}
