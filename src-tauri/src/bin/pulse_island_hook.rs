#![windows_subsystem = "windows"]

use std::env;
use std::io::{self, Read, Write};
use std::path::Path;

const MAX_PAYLOAD_BYTES: usize = 256 * 1024;

fn main() {
    let tool = normalize_agent(&env::args().nth(1).unwrap_or_else(|| "claude-code".into()));
    let mut stdin = String::new();
    let _ = io::stdin().take(MAX_PAYLOAD_BYTES as u64).read_to_string(&mut stdin);
    let sanitized = build_pipe_message(&tool, &stdin);
    let resolved_agent = sanitized.get("agent").and_then(|v| v.as_str()).unwrap_or(&tool);
    let event_name = sanitized.get("eventName").and_then(|v| v.as_str()).unwrap_or("");
    let line = format!("{sanitized}\n");

    let reply = send_via_pipe(line.as_bytes()).unwrap_or_default();
    let output = resolve_stdout(resolved_agent, event_name, &reply);
    if !output.is_empty() {
        let mut out = io::stdout().lock();
        let _ = out.write_all(output.as_bytes());
        let _ = out.write_all(b"\n");
        let _ = out.flush();
    }
}

fn resolve_stdout(tool: &str, event_name: &str, pipe_reply: &str) -> String {
    let trimmed = pipe_reply.trim();
    if !trimmed.is_empty() {
        return trimmed.to_string();
    }
    if tool == "cursor" && event_name.eq_ignore_ascii_case("beforeSubmitPrompt") {
        return "{\"continue\":true}".into();
    }
    if tool == "antigravity" {
        return "{}".into();
    }
    String::new()
}

fn pipe_name() -> String {
    let user = env::var("USERNAME").or_else(|_| env::var("USER")).unwrap_or_else(|_| "default".into());
    let clean: String = user.chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '_' }).collect();
    format!(r"\\.\pipe\pulseisland-agent-{clean}")
}

#[cfg(windows)]
fn send_via_pipe(payload: &[u8]) -> Option<String> {
    use std::fs::OpenOptions;
    use std::os::windows::ffi::OsStrExt;
    use std::os::windows::fs::OpenOptionsExt;
    extern "system" { fn WaitNamedPipeW(lpNamedPipeName: *const u16, nTimeOut: u32) -> i32; }
    let name = pipe_name();
    let wide: Vec<u16> = std::ffi::OsStr::new(&name).encode_wide().chain(Some(0)).collect();
    if unsafe { WaitNamedPipeW(wide.as_ptr(), 300) } == 0 { return None; }
    let mut file = OpenOptions::new().read(true).write(true).custom_flags(0).open(&name).ok()?;
    file.write_all(payload).ok()?;
    file.flush().ok()?;
    let (mut resp, mut buf) = (Vec::new(), [0u8; 4096]);
    loop {
        match file.read(&mut buf) {
            Ok(0) | Err(_) => break,
            Ok(n) => {
                resp.extend_from_slice(&buf[..n]);
                if resp.len() > 64 * 1024 { break; }
            }
        }
    }
    String::from_utf8(resp).ok()
}

#[cfg(not(windows))]
fn send_via_pipe(_payload: &[u8]) -> Option<String> {
    None
}

fn is_cursor_payload(parsed: &serde_json::Value) -> bool {
    ["cursor_version", "conversation_id", "generation_id", "workspace_roots"]
        .iter()
        .any(|key| parsed.get(*key).is_some())
}

fn build_pipe_message(tool: &str, stdin: &str) -> serde_json::Value {
    let parsed: serde_json::Value = serde_json::from_str(stdin).unwrap_or(serde_json::json!({}));
    let mut agent = normalize_agent(tool);
    if agent == "claude-code" && env::var_os("GROK_WORKSPACE_ROOT").is_some() {
        agent = "grok".into();
    } else if agent == "claude-code" && is_cursor_payload(&parsed) {
        agent = "cursor".into();
    }
    let event_name = parsed.get("hook_event_name")
        .or_else(|| parsed.get("hookEventName")).or_else(|| parsed.get("event"))
        .and_then(|v| v.as_str()).unwrap_or("unknown");
    let session_id = parsed.get("session_id").or_else(|| parsed.get("sessionId"))
        .or_else(|| parsed.get("conversation_id")).or_else(|| parsed.get("conversationId"))
        .and_then(|v| v.as_str()).unwrap_or("unknown-session");
    let project = project_name(read_project_path(&parsed));
    let mut msg = serde_json::json!({
        "agent": agent, "sessionId": session_id, "project": project, "eventName": event_name,
    });
    for field in ["notification_type", "tool_name", "tool_input", "permission_suggestions", "transcript_path", "permission_mode"] {
        if let Some(val) = parsed.get(field) { msg[field] = val.clone(); }
    }
    if let Some(v) = parsed.get("fullyIdle").or_else(|| parsed.get("fully_idle")) { msg["fullyIdle"] = v.clone(); }
    if let Some(v) = parsed.get("terminationReason").or_else(|| parsed.get("termination_reason")) { msg["terminationReason"] = v.clone(); }
    if let Some(v) = parsed.get("invocationNum").or_else(|| parsed.get("invocation_num")) { msg["invocationNum"] = v.clone(); }
    let tc = parsed.get("toolCall").or_else(|| parsed.get("tool_call"));
    if msg.get("tool_name").is_none() {
        if let Some(n) = parsed.get("toolName").or_else(|| tc.and_then(|v| v.get("name"))) { msg["tool_name"] = n.clone(); }
    }
    if msg.get("tool_input").is_none() {
        let args = tc.and_then(|v| v.get("args").or_else(|| v.get("arguments")).or_else(|| v.get("input")));
        if let Some(a) = parsed.get("toolInput").or(args) { msg["tool_input"] = parse_json_if_str(a); }
    } else if let Some(existing) = msg.get("tool_input").cloned() {
        msg["tool_input"] = parse_json_if_str(&existing);
    }
    msg
}

fn parse_json_if_str(val: &serde_json::Value) -> serde_json::Value {
    match val {
        serde_json::Value::String(s) => serde_json::from_str(s).unwrap_or_else(|_| val.clone()),
        other => other.clone(),
    }
}

fn normalize_agent(tool: &str) -> String {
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

fn read_project_path(parsed: &serde_json::Value) -> &str {
    parsed.get("cwd").or_else(|| parsed.get("workspace")).and_then(|v| v.as_str())
        .or_else(|| first_array_str(parsed, "workspace_roots"))
        .or_else(|| first_array_str(parsed, "workspacePaths"))
        .unwrap_or("proyek tidak diketahui")
}

fn first_array_str<'a>(parsed: &'a serde_json::Value, key: &str) -> Option<&'a str> {
    parsed.get(key)?.as_array()?.first()?.as_str()
}

fn project_name(path: &str) -> String {
    Path::new(path).file_name().and_then(|v| v.to_str()).unwrap_or(path).to_string()
}

#[cfg(test)]
mod tests {
    use super::{build_pipe_message, resolve_stdout};

    #[test]
    fn strips_prompt_response_and_assistant_text() {
        let input = r#"{"session_id":"cc-1","hook_event_name":"PermissionRequest","cwd":"D:\\Proyek\\pulse-island","tool_name":"Bash","tool_input":{"command":"npm test"},"prompt":"rahasia prompt","response":"rahasia jawaban","last_assistant_message":"rahasia pesan"}"#;
        let msg = build_pipe_message("claude", input);
        assert_eq!(msg["agent"], "claude-code");
        let s = msg.to_string();
        assert!(!s.contains("rahasia prompt") && !s.contains("rahasia jawaban") && !s.contains("rahasia pesan"));
    }

    #[test]
    fn reclassifies_cursor_payload_loaded_via_claude_settings() {
        let input = r#"{"cursor_version":"0.50","conversation_id":"cur-42","hook_event_name":"beforeSubmitPrompt","workspace_roots":["D:\\Proyek\\Calorify"]}"#;
        let msg = build_pipe_message("claude-code", input);
        assert_eq!((msg["agent"].as_str(), msg["sessionId"].as_str()), (Some("cursor"), Some("cur-42")));
        assert_eq!(resolve_stdout("cursor", "beforeSubmitPrompt", ""), "{\"continue\":true}");
    }

    #[test]
    fn parses_antigravity_camelcase_payload() {
        let agy_in = r#"{"conversationId":"agy-9","hookEventName":"PreToolUse","invocationNum":2,"workspacePaths":["D:\\Proyek\\pulse-island"],"lastUserInput":"rahasia user","toolCall":{"name":"run_command","args":"{\"CommandLine\":\"npm test\"}"}}"#;
        let msg = build_pipe_message("antigravity", agy_in);
        assert_eq!((msg["agent"].as_str(), msg["sessionId"].as_str(), msg["tool_name"].as_str()), (Some("antigravity"), Some("agy-9"), Some("run_command")));
        assert_eq!((msg["invocationNum"].as_u64(), msg["tool_input"]["CommandLine"].as_str()), (Some(2), Some("npm test")));
        assert!(!msg.to_string().contains("rahasia user"));
        let direct = build_pipe_message("antigravity", r#"{"toolName":"read_file","toolInput":{"Path":"a.rs"}}"#);
        assert_eq!((direct["tool_name"].as_str(), direct["tool_input"]["Path"].as_str()), (Some("read_file"), Some("a.rs")));
        let stop = build_pipe_message("antigravity", r#"{"hookEventName":"Stop","fullyIdle":false,"terminationReason":"NO_TOOL_CALL"}"#);
        assert_eq!((stop["fullyIdle"].as_bool(), stop["terminationReason"].as_str()), (Some(false), Some("NO_TOOL_CALL")));
        assert_eq!(build_pipe_message("grok-build", r#"{"hook_event_name":"PreToolUse"}"#)["agent"], "grok");
        assert_eq!(resolve_stdout("antigravity", "PreInvocation", ""), "{}");
    }
}
