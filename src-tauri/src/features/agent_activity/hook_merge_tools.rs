use super::hook_merge::{entry_is_ours, hook_marker};
use serde_json::{json, Value};

const CURSOR_EVENTS: &[&str] = &[
    "sessionStart", "beforeSubmitPrompt", "preToolUse", "postToolUse",
    "subagentStart", "subagentStop", "stop", "sessionEnd",
];
const CURSOR_LEGACY_KEYS: &[&str] = &["SessionStart", "SessionEnd", "Stop"];
const KIRO_TRIGGERS: &[(&str, &str)] = &[
    ("pulse-island-start", "SessionStart"),
    ("pulse-island-prompt", "UserPromptSubmit"),
    ("pulse-island-pre-tool", "PreToolUse"),
    ("pulse-island-post-tool", "PostToolUse"),
    ("pulse-island-stop", "Stop"),
];
const AGY_FLAT_EVENTS: &[&str] = &["SessionStart", "PreInvocation", "Stop"];
const AGY_GROUPED_EVENTS: &[&str] = &["PreToolUse", "PostToolUse"];

pub fn merge_cursor_hooks(existing: &Value, exe_path: &str) -> Value {
    let mut root = existing.as_object().cloned().unwrap_or_default();
    let mut hooks = root.get("hooks").and_then(Value::as_object).cloned().unwrap_or_default();
    let marker = hook_marker(exe_path);
    for legacy in CURSOR_LEGACY_KEYS { strip_key_entries(&mut hooks, legacy, &marker); }
    let flat_entry = json!({ "command": format!("\"{exe_path}\" cursor") });
    for event in CURSOR_EVENTS {
        let mut arr = hooks.get(*event).and_then(Value::as_array).cloned().unwrap_or_default();
        arr.retain(|item| !entry_is_ours(item, &marker));
        arr.push(flat_entry.clone());
        hooks.insert((*event).into(), Value::Array(arr));
    }
    root.insert("version".into(), json!(1));
    root.insert("hooks".into(), Value::Object(hooks));
    Value::Object(root)
}

pub fn remove_cursor_hooks(existing: &Value, exe_path: &str) -> Value {
    let mut root = existing.as_object().cloned().unwrap_or_default();
    let marker = hook_marker(exe_path);
    if let Some(hooks) = root.get_mut("hooks").and_then(Value::as_object_mut) {
        let keys: Vec<String> = hooks.keys().cloned().collect();
        for key in keys { strip_key_entries(hooks, &key, &marker); }
    }
    Value::Object(root)
}

pub fn inspect_cursor_status(existing: &Value, exe_path: &str) -> &'static str {
    let Some(hooks) = existing.get("hooks").and_then(Value::as_object) else { return "not-installed"; };
    let expected = hook_marker(exe_path);
    let has_v1 = existing.get("version").and_then(Value::as_u64) == Some(1);
    let (mut found_any, mut found_nested, mut found_exact_flat) = (false, false, false);
    for (key, val) in hooks {
        let Some(arr) = val.as_array() else { continue };
        for item in arr {
            if !entry_is_ours(item, &expected) { continue; }
            found_any = true;
            let text = item.to_string().replace("\\\\", "/").replace('\\', "/").to_lowercase();
            if item.get("hooks").is_some() || CURSOR_LEGACY_KEYS.contains(&key.as_str()) {
                found_nested = true;
            } else if text.contains(&expected) && item.get("command").and_then(Value::as_str).is_some() {
                found_exact_flat = true;
            }
        }
    }
    if !found_any { "not-installed" } else if has_v1 && !found_nested && found_exact_flat { "installed" } else { "needs-update" }
}

pub fn merge_kiro_hooks(existing: &Value, exe_path: &str) -> Value {
    let mut root = existing.as_object().cloned().unwrap_or_default();
    let mut arr = root.get("hooks").and_then(Value::as_array).cloned().unwrap_or_default();
    let marker = hook_marker(exe_path);
    arr.retain(|item| !entry_is_ours(item, &marker));
    for (name, trigger) in KIRO_TRIGGERS {
        arr.push(json!({ "name": name, "trigger": trigger, "action": { "type": "command", "command": format!("\"{exe_path}\" kiro") } }));
    }
    root.insert("version".into(), json!("v1"));
    root.insert("hooks".into(), Value::Array(arr));
    Value::Object(root)
}

pub fn remove_kiro_hooks(existing: &Value, exe_path: &str) -> Value {
    let mut root = existing.as_object().cloned().unwrap_or_default();
    let marker = hook_marker(exe_path);
    if let Some(arr) = root.get_mut("hooks").and_then(Value::as_array_mut) { arr.retain(|item| !entry_is_ours(item, &marker)); }
    Value::Object(root)
}

pub fn inspect_kiro_status(existing: &Value, exe_path: &str) -> &'static str {
    let Some(arr) = existing.get("hooks").and_then(Value::as_array) else { return "not-installed"; };
    let has_v1 = existing.get("version").and_then(Value::as_str) == Some("v1");
    let expected = hook_marker(exe_path);
    let (mut found_any, mut found_exact) = (false, false);
    for item in arr {
        if entry_is_ours(item, &expected) {
            found_any = true;
            let text = item.to_string().replace("\\\\", "/").replace('\\', "/").to_lowercase();
            if text.contains(&expected) && item.get("trigger").is_some() && item.get("action").is_some() { found_exact = true; }
        }
    }
    if !found_any { "not-installed" } else if has_v1 && found_exact { "installed" } else { "needs-update" }
}

pub fn merge_antigravity_hooks(existing: &Value, exe_path: &str) -> Value {
    let mut root = existing.as_object().cloned().unwrap_or_default();
    let handler = json!({ "type": "command", "command": format!("\"{exe_path}\" antigravity"), "timeout": 10 });
    let mut spec = serde_json::Map::new();
    spec.insert("enabled".into(), json!(true));
    for ev in AGY_FLAT_EVENTS { spec.insert((*ev).into(), json!([handler.clone()])); }
    for ev in AGY_GROUPED_EVENTS { spec.insert((*ev).into(), json!([{ "matcher": "*", "hooks": [handler.clone()] }])); }
    root.insert("pulse-island".into(), Value::Object(spec));
    Value::Object(root)
}

pub fn remove_antigravity_hooks(existing: &Value) -> Value {
    let mut root = existing.as_object().cloned().unwrap_or_default();
    root.remove("pulse-island");
    Value::Object(root)
}

pub fn inspect_antigravity_status(existing: &Value, exe_path: &str) -> &'static str {
    let Some(spec) = existing.get("pulse-island") else { return "not-installed"; };
    let expected = hook_marker(exe_path);
    let text = spec.to_string().replace("\\\\", "/").replace('\\', "/").to_lowercase();
    if text.contains(&expected) && spec.get("PreInvocation").is_some() { "installed" } else { "needs-update" }
}

fn strip_key_entries(hooks: &mut serde_json::Map<String, Value>, key: &str, marker: &str) {
    if let Some(arr) = hooks.get_mut(key).and_then(Value::as_array_mut) { arr.retain(|item| !entry_is_ours(item, marker)); }
    if hooks.get(key).and_then(Value::as_array).map(|a| a.is_empty()).unwrap_or(false) { hooks.remove(key); }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn migrates_legacy_nested_cursor_hooks_to_v1_flat() {
        let legacy = json!({
            "hooks": {
                "SessionStart": [{ "hooks": [{ "type": "command", "command": "\"C:\\Apps\\pulse-island-hook.exe\" cursor" }] }],
                "beforeSubmitPrompt": [{ "command": "other-hook.exe" }]
            }
        });
        let exe = "C:\\Apps\\pulse-island-hook.exe";
        assert_eq!(inspect_cursor_status(&legacy, exe), "needs-update");
        let migrated = merge_cursor_hooks(&legacy, exe);
        assert_eq!(migrated["version"], 1);
        assert!(migrated["hooks"].get("SessionStart").is_none());
        assert_eq!(migrated["hooks"]["beforeSubmitPrompt"].as_array().unwrap().len(), 2);
        assert_eq!(inspect_cursor_status(&migrated, exe), "installed");
        let cleaned = remove_cursor_hooks(&migrated, exe);
        assert_eq!(cleaned["hooks"]["beforeSubmitPrompt"].as_array().unwrap().len(), 1);
        assert_eq!(inspect_cursor_status(&cleaned, exe), "not-installed");
    }

    #[test]
    fn builds_and_removes_kiro_v1_and_antigravity_hooks() {
        let exe = "C:\\Apps\\pulse-island-hook.exe";
        let kiro = merge_kiro_hooks(&json!({}), exe);
        assert_eq!(kiro["version"], "v1");
        assert_eq!(inspect_kiro_status(&kiro, exe), "installed");
        assert_eq!(inspect_kiro_status(&remove_kiro_hooks(&kiro, exe), exe), "not-installed");
        let agy = merge_antigravity_hooks(&json!({ "other": { "enabled": true } }), exe);
        assert_eq!(inspect_antigravity_status(&agy, exe), "installed");
        let cleaned = remove_antigravity_hooks(&agy);
        assert!(cleaned.get("other").is_some());
        assert_eq!(inspect_antigravity_status(&cleaned, exe), "not-installed");
    }
}
