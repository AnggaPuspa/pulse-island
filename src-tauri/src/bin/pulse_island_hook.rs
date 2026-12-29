#![windows_subsystem = "windows"]

use std::env;
use std::io::{self, Read, Write};
use std::path::Path;

const MAX_PAYLOAD_BYTES: usize = 256 * 1024;

fn main() {
    let tool = env::args().nth(1).unwrap_or_else(|| "claude-code".into());
    let mut stdin = String::new();
    let _ = io::stdin().take(MAX_PAYLOAD_BYTES as u64).read_to_string(&mut stdin);
    let sanitized = build_pipe_message(&tool, &stdin);
    let line = format!("{sanitized}\n");

    if let Some(reply) = send_via_pipe(line.as_bytes()) {
        let trimmed = reply.trim();
        if !trimmed.is_empty() {
            let mut out = io::stdout().lock();
            let _ = out.write_all(trimmed.as_bytes());
            let _ = out.write_all(b"\n");
            let _ = out.flush();
        }
    }
}

fn pipe_name() -> String {
    let user = env::var("USERNAME")
        .or_else(|_| env::var("USER"))
        .unwrap_or_else(|_| "default".into());
    let clean: String = user
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect();
    format!(r"\\.\pipe\pulseisland-agent-{clean}")
}

#[cfg(windows)]
fn send_via_pipe(payload: &[u8]) -> Option<String> {
    use std::ffi::c_void;
    use std::fs::OpenOptions;
    use std::os::windows::ffi::OsStrExt;
    use std::os::windows::fs::OpenOptionsExt;

    extern "system" {
        fn WaitNamedPipeW(lpNamedPipeName: *const u16, nTimeOut: u32) -> i32;
    }

    let name = pipe_name();
    let wide: Vec<u16> = std::ffi::OsStr::new(&name).encode_wide().chain(Some(0)).collect();
    let ready = unsafe { WaitNamedPipeW(wide.as_ptr(), 300) };
    if ready == 0 {
        return None;
    }
    let _ = std::ptr::null::<c_void>();
    let mut file = OpenOptions::new()
        .read(true)
        .write(true)
        .custom_flags(0)
        .open(&name)
        .ok()?;
    file.write_all(payload).ok()?;
    file.flush().ok()?;

    let mut resp = Vec::new();
    let mut buf = [0u8; 4096];
    loop {
        match file.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => {
                resp.extend_from_slice(&buf[..n]);
                if resp.len() > 64 * 1024 {
                    break;
                }
            }
            Err(_) => break,
        }
    }
    String::from_utf8(resp).ok()
}

#[cfg(not(windows))]
fn send_via_pipe(_payload: &[u8]) -> Option<String> {
    None
}

fn build_pipe_message(tool: &str, stdin: &str) -> serde_json::Value {
    let parsed: serde_json::Value = serde_json::from_str(stdin).unwrap_or(serde_json::json!({}));
    let event_name = parsed
        .get("hook_event_name")
        .or_else(|| parsed.get("hookEventName"))
        .or_else(|| parsed.get("event"))
        .and_then(|v| v.as_str())
        .unwrap_or("unknown");
    let session_id = parsed
        .get("session_id")
        .or_else(|| parsed.get("sessionId"))
        .or_else(|| parsed.get("conversation_id"))
        .and_then(|v| v.as_str())
        .unwrap_or("unknown-session");
    let project = project_name(read_project_path(&parsed));
    let mut msg = serde_json::json!({
        "agent": normalize_agent(tool),
        "sessionId": session_id,
        "project": project,
        "eventName": event_name,
    });
    for field in ["notification_type", "tool_name", "tool_input", "permission_suggestions", "transcript_path", "permission_mode"] {
        if let Some(val) = parsed.get(field) {
            msg[field] = val.clone();
        }
    }
    msg
}

fn normalize_agent(tool: &str) -> String {
    match tool.trim().to_lowercase().as_str() {
        "claude" | "claude-code" => "claude-code".into(),
        "codex" => "codex".into(),
        "cursor" => "cursor".into(),
        "kiro" => "kiro".into(),
        other => other.to_string(),
    }
}

fn read_project_path(parsed: &serde_json::Value) -> &str {
    parsed
        .get("cwd")
        .or_else(|| parsed.get("workspace"))
        .and_then(|v| v.as_str())
        .or_else(|| {
            parsed
                .get("workspace_roots")
                .and_then(|r| r.as_array())
                .and_then(|r| r.first())
                .and_then(|v| v.as_str())
        })
        .unwrap_or("proyek tidak diketahui")
}

fn project_name(path: &str) -> String {
    Path::new(path)
        .file_name()
        .and_then(|v| v.to_str())
        .unwrap_or(path)
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::build_pipe_message;

    #[test]
    fn strips_prompt_response_and_assistant_text() {
        let input = r#"{
            "session_id": "cc-1",
            "hook_event_name": "PermissionRequest",
            "cwd": "D:\\Proyek\\pulse-island",
            "tool_name": "Bash",
            "tool_input": { "command": "npm test" },
            "prompt": "rahasia prompt",
            "response": "rahasia jawaban",
            "last_assistant_message": "rahasia pesan"
        }"#;
        let msg = build_pipe_message("claude", input);
        assert_eq!(msg["agent"], "claude-code");
        assert_eq!(msg["sessionId"], "cc-1");
        assert_eq!(msg["project"], "pulse-island");
        assert_eq!(msg["eventName"], "PermissionRequest");
        assert_eq!(msg["tool_name"], "Bash");
        let serialized = msg.to_string();
        assert!(!serialized.contains("rahasia prompt"));
        assert!(!serialized.contains("rahasia jawaban"));
        assert!(!serialized.contains("rahasia pesan"));
    }

    #[test]
    fn handles_malformed_stdin_safely() {
        let msg = build_pipe_message("codex", "{bukan-json");
        assert_eq!(msg["agent"], "codex");
        assert_eq!(msg["sessionId"], "unknown-session");
        assert_eq!(msg["eventName"], "unknown");
    }
}
