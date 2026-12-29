// Maps AI agent hook events and tool calls into concise Indonesian activity labels.

use serde_json::Value;
use std::path::Path;

const MAX_LABEL_CHARS: usize = 64;

pub fn format_agent_activity(
    event_name: &str,
    tool_name: Option<&str>,
    tool_input: Option<&Value>,
    invocation_num: Option<u64>,
) -> String {
    let ev = event_name.trim().to_ascii_lowercase();
    if let Some(tool) = tool_name.map(str::trim).filter(|t| !t.is_empty()) {
        return format_tool_action(tool, tool_input, ev == "posttooluse");
    }
    match ev.as_str() {
        "preinvocation" if invocation_num.unwrap_or(0) > 0 => String::new(),
        "preinvocation" | "userpromptsubmit" | "beforesubmitprompt" => "Berpikir...".into(),
        "postinvocation" | "afteragentresponse" => "Menyusun jawaban...".into(),
        "posttooluse" => String::new(),
        "subagentstart" => "Menjalankan subagent...".into(),
        "subagentstop" => "Subagent selesai".into(),
        "sessionstart" => "Sesi dimulai".into(),
        "stop" => "Selesai".into(),
        "stopfailure" => "Terjadi error".into(),
        "stopcancelled" | "interrupt" => "Dihentikan".into(),
        "posttoolusefailure" => "Tool gagal, mencoba lagi...".into(),
        _ => "Memproses...".into(),
    }
}

fn format_tool_action(tool: &str, tool_input: Option<&Value>, is_post: bool) -> String {
    let obj = tool_input.and_then(Value::as_object);
    let raw = tool.rsplit(':').next().unwrap_or(tool).to_ascii_lowercase();
    let key = raw.strip_prefix("cortex_step_type_").unwrap_or(&raw);
    match key {
        "update_focus" => pick_str(obj, &["focus"])
            .map(|s| clamp(s, MAX_LABEL_CHARS))
            .unwrap_or_else(|| "Memfokuskan tugas".into()),
        "update_steps" => active_step_title(obj)
            .map(|s| clamp(s, MAX_LABEL_CHARS))
            .unwrap_or_else(|| "Memperbarui langkah".into()),
        "read_file" | "read" | "view_file" | "view_file_outline" | "view_code_item" => {
            let (verb, fallback) = if is_post {
                ("Menganalisa", "Menganalisa file")
            } else {
                ("Membaca", "Membaca file")
            };
            with_basename(obj, &["Path", "file_path", "path", "AbsolutePath"], verb, fallback)
        }
        "edit_file" | "edit" | "multiedit" | "replace_file_content" | "multi_replace_file_content" => {
            with_basename(obj, &["Path", "file_path", "path", "TargetFile"], "Mengedit", "Mengedit file")
        }
        "write_file" | "write" | "write_to_file" => {
            with_basename(obj, &["Path", "file_path", "path", "TargetFile"], "Menulis", "Menulis file")
        }
        "run_command" | "run_terminal_command" | "bash" | "shell" | "execute_command" | "command_status" => {
            if let Some(summary) = pick_str(obj, &["toolSummary", "description"]) {
                return clamp(summary, MAX_LABEL_CHARS);
            }
            if let Some(cmd) = pick_str(obj, &["CommandLine", "command"]) {
                return clamp(&format!("Jalankan {cmd}"), MAX_LABEL_CHARS);
            }
            "Menjalankan perintah".into()
        }
        "search_web" | "websearch" | "web_search" | "read_url_content" | "webfetch" => {
            pick_str(obj, &["query", "Query", "url", "Url"])
                .map(|q| clamp(&format!("Cari: {q}"), MAX_LABEL_CHARS))
                .unwrap_or_else(|| "Mencari di web".into())
        }
        "grep" | "grep_search" | "ripgrep" | "glob" | "find_by_name" | "list_dir" => {
            pick_str(obj, &["pattern", "Pattern", "Query", "query"])
                .map(|q| clamp(&format!("Cari {q}"), MAX_LABEL_CHARS))
                .unwrap_or_else(|| "Menjelajah kode".into())
        }
        "invoke_subagent" | "agent" | "task" => {
            pick_str(obj, &["Role", "description", "TypeName"])
                .map(|r| clamp(&format!("Subagent: {r}"), MAX_LABEL_CHARS))
                .unwrap_or_else(|| "Menjalankan subagent".into())
        }
        "call_mcp_tool" => pick_str(obj, &["ToolName", "tool_name"])
            .map(|t| clamp(&format!("MCP: {t}"), MAX_LABEL_CHARS))
            .unwrap_or_else(|| "Memanggil MCP".into()),
        "enter_plan_mode" => "Menyusun rencana...".into(),
        "exit_plan_mode" => "Menjalankan rencana".into(),
        "manage_task" => "Memeriksa tugas latar".into(),
        "ask_question" | "askuserquestion" | "request_user_input" => "Menunggu jawaban".into(),
        _ => clamp(&format!("Menjalankan {}", humanize_tool(key)), MAX_LABEL_CHARS),
    }
}

fn with_basename(
    obj: Option<&serde_json::Map<String, Value>>,
    keys: &[&str],
    verb: &str,
    fallback: &str,
) -> String {
    let Some(raw) = pick_str(obj, keys) else {
        return fallback.into();
    };
    let name = Path::new(raw)
        .file_name()
        .and_then(|n| n.to_str())
        .filter(|n| !n.is_empty())
        .unwrap_or(raw);
    clamp(&format!("{verb} {name}"), MAX_LABEL_CHARS)
}

fn active_step_title(obj: Option<&serde_json::Map<String, Value>>) -> Option<&str> {
    let steps = obj?.get("steps")?.as_array()?;
    for step in steps {
        if step.get("status").and_then(Value::as_str) == Some("in_progress") {
            if let Some(title) = step.get("title").and_then(Value::as_str).map(str::trim) {
                if !title.is_empty() {
                    return Some(title);
                }
            }
        }
    }
    None
}

fn pick_str<'a>(obj: Option<&'a serde_json::Map<String, Value>>, keys: &[&str]) -> Option<&'a str> {
    let map = obj?;
    for key in keys {
        if let Some(val) = map.get(*key).and_then(Value::as_str) {
            let trimmed = val.trim();
            if !trimmed.is_empty() {
                return Some(trimmed);
            }
        }
    }
    None
}

fn humanize_tool(tool: &str) -> String {
    tool.replace(['_', '-'], " ")
}

fn clamp(text: &str, max_chars: usize) -> String {
    let clean: String = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut chars = clean.chars();
    let head: String = chars.by_ref().take(max_chars).collect();
    if chars.next().is_some() {
        format!("{head}…")
    } else {
        head
    }
}

#[cfg(test)]
mod tests {
    use super::format_agent_activity;
    use serde_json::json;

    #[test]
    fn formats_antigravity_tools_and_lifecycle_events() {
        assert_eq!(format_agent_activity("PreToolUse", Some("read_file"), Some(&json!({ "Path": "/mnt/d/app/pill-shell.css" })), None), "Membaca pill-shell.css");
        assert_eq!(format_agent_activity("PreToolUse", Some("default_api:read_file"), Some(&json!({ "Path": "D:\\ui\\UsageDetailTable.tsx" })), None), "Membaca UsageDetailTable.tsx");
        assert_eq!(format_agent_activity("PostToolUse", Some("read_file"), Some(&json!({ "Path": "D:\\ui\\UsageDetailTable.tsx" })), None), "Menganalisa UsageDetailTable.tsx");
        assert_eq!(format_agent_activity("PreToolUse", Some("edit_file"), Some(&json!({ "Path": "D:\\Proyek\\appbar.rs" })), None), "Mengedit appbar.rs");
        assert_eq!(format_agent_activity("PreToolUse", Some("run_command"), Some(&json!({ "toolSummary": "Run unit tests", "CommandLine": "cargo test" })), None), "Run unit tests");
        assert_eq!(format_agent_activity("PreToolUse", Some("update_focus"), Some(&json!({ "focus": "Inspecting live logs" })), None), "Inspecting live logs");
        assert_eq!(format_agent_activity("PreToolUse", Some("update_steps"), Some(&json!({ "steps": [{ "title": "Build NSIS", "status": "in_progress" }] })), None), "Build NSIS");
        assert_eq!(format_agent_activity("PreInvocation", None, None, Some(0)), "Berpikir...");
        assert_eq!(format_agent_activity("PreInvocation", None, None, Some(1)), "");
        assert_eq!(format_agent_activity("PreInvocation", None, None, None), "Berpikir...");
        assert_eq!(format_agent_activity("PostToolUse", None, None, None), "");
        assert_eq!(format_agent_activity("PreToolUse", Some("enter_plan_mode"), None, None), "Menyusun rencana...");
        assert_eq!(format_agent_activity("PreToolUse", Some("manage_task"), None, None), "Memeriksa tugas latar");
    }

    #[test]
    fn formats_claude_and_cursor_tools() {
        assert_eq!(format_agent_activity("PreToolUse", Some("Read"), Some(&json!({ "file_path": "/src/main.rs" })), None), "Membaca main.rs");
        assert_eq!(format_agent_activity("PreToolUse", Some("Bash"), Some(&json!({ "command": "npm test" })), None), "Jalankan npm test");
        assert_eq!(format_agent_activity("PreToolUse", Some("Grep"), Some(&json!({ "pattern": "PreInvocation" })), None), "Cari PreInvocation");
    }
}
