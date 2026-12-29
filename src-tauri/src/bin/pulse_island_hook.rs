#![windows_subsystem = "windows"]

use std::env;
use std::io::{self, Read};
use std::time::Duration;

const DEFAULT_HOOK_PORT: &str = "17321";
const HOOK_TIMEOUT_MS: u64 = 800;

fn main() {
    let agent = env::args().nth(1).unwrap_or_else(|| "cursor".into());
    let mut stdin = String::new();
    let _ = io::stdin().read_to_string(&mut stdin);
    let payload = build_payload(&agent, &stdin);
    let port = env::var("PULSE_HOOK_PORT").unwrap_or_else(|_| DEFAULT_HOOK_PORT.into());
    let url = format!("http://127.0.0.1:{port}/agent-event");
    let _ = reqwest::blocking::Client::new()
        .post(url)
        .json(&payload)
        .timeout(Duration::from_millis(HOOK_TIMEOUT_MS))
        .send();
}

fn build_payload(agent: &str, stdin: &str) -> serde_json::Value {
    let parsed: serde_json::Value = serde_json::from_str(stdin).unwrap_or(serde_json::json!({}));
    let event_name = parsed
        .get("hook_event_name")
        .or_else(|| parsed.get("hookEventName"))
        .or_else(|| parsed.get("event"))
        .and_then(|value| value.as_str())
        .unwrap_or("unknown");
    let session_id = parsed
        .get("session_id")
        .or_else(|| parsed.get("sessionId"))
        .or_else(|| parsed.get("conversation_id"))
        .and_then(|value| value.as_str())
        .unwrap_or("unknown-session");
    let project = read_project_path(&parsed);
    serde_json::json!({
        "agent": agent,
        "sessionId": session_id,
        "project": project_name(project),
        "status": map_status(event_name),
        "summary": event_name
    })
}

fn read_project_path(parsed: &serde_json::Value) -> &str {
    parsed
        .get("cwd")
        .or_else(|| parsed.get("workspace"))
        .and_then(|value| value.as_str())
        .or_else(|| {
            parsed
                .get("workspace_roots")
                .and_then(|roots| roots.as_array())
                .and_then(|roots| roots.first())
                .and_then(|value| value.as_str())
        })
        .unwrap_or("proyek tidak diketahui")
}

fn map_status(event_name: &str) -> &'static str {
    let lowered = event_name.to_lowercase();
    if lowered.contains("error") || lowered.contains("fail") {
        return "error";
    }
    if lowered.contains("stop") || lowered.contains("end") {
        return "done";
    }
    "running"
}

fn project_name(path: &str) -> String {
    std::path::Path::new(path)
        .file_name()
        .and_then(|value| value.to_str())
        .unwrap_or(path)
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::build_payload;

    fn assert_excludes_content(payload: &serde_json::Value, secrets: &[&str]) {
        let serialized = payload.to_string();
        for secret in secrets {
            assert!(!serialized.contains(secret), "payload leaked: {secret}");
        }
        assert!(payload.get("prompt").is_none());
        assert!(payload.get("response").is_none());
        assert!(payload.get("answer").is_none());
    }

    #[test]
    fn parses_cursor_without_prompt_or_response() {
        let input = r#"{
            "conversation_id": "cur-101",
            "hook_event_name": "beforeSubmitPrompt",
            "workspace_roots": ["D:\\Proyek\\pulse-island"],
            "prompt": "rahasia prompt cursor",
            "response": "rahasia jawaban cursor"
        }"#;
        let payload = build_payload("cursor", input);
        assert_eq!(payload["agent"], "cursor");
        assert_eq!(payload["sessionId"], "cur-101");
        assert_eq!(payload["project"], "pulse-island");
        assert_eq!(payload["status"], "running");
        assert_eq!(payload["summary"], "beforeSubmitPrompt");
        assert_excludes_content(&payload, &["rahasia prompt cursor", "rahasia jawaban cursor"]);
    }

    #[test]
    fn parses_claude_code_done_and_failure_without_content() {
        let input = r#"{
            "session_id": "cc-202",
            "hook_event_name": "StopFailure",
            "cwd": "D:\\Proyek\\pulse-island",
            "prompt": "rahasia prompt claude",
            "last_assistant_message": "rahasia jawaban claude",
            "transcript": "isi transkrip rahasia"
        }"#;
        let payload = build_payload("claude-code", input);
        assert_eq!(payload["agent"], "claude-code");
        assert_eq!(payload["sessionId"], "cc-202");
        assert_eq!(payload["project"], "pulse-island");
        assert_eq!(payload["status"], "error");
        assert_eq!(payload["summary"], "StopFailure");
        assert_excludes_content(
            &payload,
            &["rahasia prompt claude", "rahasia jawaban claude", "isi transkrip rahasia"],
        );
    }

    #[test]
    fn parses_kiro_without_prompt_or_answer() {
        let input = r#"{
            "sessionId": "kiro-303",
            "hookEventName": "Stop",
            "workspace": "D:\\Proyek\\pulse-island",
            "prompt": "rahasia prompt kiro",
            "answer": "rahasia jawaban kiro"
        }"#;
        let payload = build_payload("kiro", input);
        assert_eq!(payload["agent"], "kiro");
        assert_eq!(payload["sessionId"], "kiro-303");
        assert_eq!(payload["project"], "pulse-island");
        assert_eq!(payload["status"], "done");
        assert_eq!(payload["summary"], "Stop");
        assert_excludes_content(&payload, &["rahasia prompt kiro", "rahasia jawaban kiro"]);
    }

    #[test]
    fn parses_codex_without_prompt_or_assistant_message() {
        let input = r#"{
            "session_id": "codex-404",
            "event": "SessionStart",
            "cwd": "D:\\Proyek\\pulse-island",
            "prompt": "rahasia prompt codex",
            "last_assistant_message": "rahasia jawaban codex"
        }"#;
        let payload = build_payload("codex", input);
        assert_eq!(payload["agent"], "codex");
        assert_eq!(payload["sessionId"], "codex-404");
        assert_eq!(payload["project"], "pulse-island");
        assert_eq!(payload["status"], "running");
        assert_eq!(payload["summary"], "SessionStart");
        assert_excludes_content(
            &payload,
            &["rahasia prompt codex", "rahasia jawaban codex"],
        );
    }

    #[test]
    fn falls_back_safely_on_malformed_stdin() {
        let payload = build_payload("cursor", "{bukan-json");
        assert_eq!(payload["agent"], "cursor");
        assert_eq!(payload["sessionId"], "unknown-session");
        assert_eq!(payload["project"], "proyek tidak diketahui");
        assert_eq!(payload["status"], "running");
        assert_eq!(payload["summary"], "unknown");
    }
}
