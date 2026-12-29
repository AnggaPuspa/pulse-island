// Hook merger and inspector for Grok Build / Grok CLI (~/.grok/hooks/pulse-island.json).

use super::hook_merge::{entry_is_ours, hook_marker};
use serde_json::{json, Value};

const GROK_PLAIN_EVENTS: &[&str] = &[
    "SessionStart",
    "UserPromptSubmit",
    "SubagentStart",
    "SubagentStop",
    "Notification",
    "Stop",
    "StopFailure",
    "StopCancelled",
];

const GROK_MATCHER_EVENTS: &[&str] = &[
    "PreToolUse",
    "PostToolUse",
    "PostToolUseFailure",
];

pub fn merge_grok_hooks(existing: &Value, exe_path: &str) -> Value {
    let mut root = existing.as_object().cloned().unwrap_or_default();
    let mut hooks = root.get("hooks").and_then(Value::as_object).cloned().unwrap_or_default();
    let marker = hook_marker(exe_path);
    let cmd = format!("\"{exe_path}\" grok");

    let handler = json!({ "type": "command", "command": cmd, "timeout": 10 });
    for ev in GROK_PLAIN_EVENTS {
        upsert_group(&mut hooks, ev, &marker, json!({ "hooks": [handler.clone()] }));
    }
    for ev in GROK_MATCHER_EVENTS {
        upsert_group(&mut hooks, ev, &marker, json!({ "hooks": [handler.clone()] }));
    }
    let end_handler = json!({ "type": "command", "command": cmd, "timeout": 3 });
    upsert_group(&mut hooks, "SessionEnd", &marker, json!({ "hooks": [end_handler] }));

    root.insert("hooks".into(), Value::Object(hooks));
    Value::Object(root)
}

pub fn remove_grok_hooks(existing: &Value, exe_path: &str) -> Value {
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

pub fn inspect_grok_status(existing: &Value, exe_path: &str) -> &'static str {
    let Some(hooks) = existing.get("hooks").and_then(Value::as_object) else {
        return "not-installed";
    };
    let expected = hook_marker(exe_path);
    let mut found_any = false;
    let mut has_pre = false;
    let mut has_stop_cancel = false;
    let mut has_star_matcher = false;
    for (ev, val) in hooks {
        let Some(arr) = val.as_array() else { continue };
        for item in arr {
            if !entry_is_ours(item, &expected) { continue; }
            found_any = true;
            if ev == "PreToolUse" { has_pre = true; }
            if ev == "StopCancelled" { has_stop_cancel = true; }
            if GROK_MATCHER_EVENTS.contains(&ev.as_str())
                && item.get("matcher").and_then(Value::as_str) == Some("*")
            {
                has_star_matcher = true;
            }
        }
    }
    if !found_any {
        "not-installed"
    } else if has_pre && has_stop_cancel && !has_star_matcher {
        "installed"
    } else {
        "needs-update"
    }
}

fn upsert_group(
    hooks: &mut serde_json::Map<String, Value>,
    event: &str,
    marker: &str,
    group: Value,
) {
    let mut arr = hooks.get(event).and_then(Value::as_array).cloned().unwrap_or_default();
    arr.retain(|item| !entry_is_ours(item, marker));
    arr.push(group);
    hooks.insert(event.into(), Value::Array(arr));
}

#[cfg(test)]
mod tests {
    use super::{inspect_grok_status, merge_grok_hooks, remove_grok_hooks};
    use serde_json::json;

    #[test]
    fn merges_inspects_and_removes_grok_hooks_cleanly() {
        let exe = r"C:\Apps\pulse-island-hook.exe";
        let existing = json!({
            "hooks": {
                "Stop": [{ "hooks": [{ "type": "command", "command": "other.exe" }] }]
            }
        });
        let merged = merge_grok_hooks(&existing, exe);
        assert_eq!(inspect_grok_status(&merged, exe), "installed");
        assert_eq!(merged["hooks"]["Stop"].as_array().unwrap().len(), 2);
        assert!(merged["hooks"]["PreToolUse"][0].get("matcher").is_none());
        assert_eq!(merged["hooks"]["SessionEnd"][0]["hooks"][0]["timeout"], 3);

        let mut legacy = merged.clone();
        legacy["hooks"]["PreToolUse"][0]["matcher"] = json!("*");
        assert_eq!(inspect_grok_status(&legacy, exe), "needs-update");

        let cleaned = remove_grok_hooks(&merged, exe);
        assert_eq!(cleaned["hooks"]["Stop"].as_array().unwrap().len(), 1);
        assert!(cleaned["hooks"].get("PreToolUse").is_none());
        assert_eq!(inspect_grok_status(&cleaned, exe), "not-installed");
    }
}
