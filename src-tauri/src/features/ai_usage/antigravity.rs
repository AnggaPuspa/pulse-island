use super::model::{file_modified_recent, parse_rfc3339_ms, QuotaWindow, ToolMeta, UsageEvent};
use serde_json::Value;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

pub fn collect(now_ms: i64) -> (ToolMeta, Vec<UsageEvent>) {
    let dirs = antigravity_dirs();
    let detected = dirs.iter().any(|p| p.exists());
    let cli_windows = if detected { fetch_agy_cli_windows() } else { Vec::new() };
    let quota_source = if cli_windows.is_empty() { "Lokal" } else { "Live" }.into();
    let live_windows = if cli_windows.is_empty() { None } else { Some(cli_windows) };

    let meta = ToolMeta {
        id: "antigravity".into(),
        name: "Antigravity".into(),
        plan: if detected { "Pro".into() } else { "Lokal".into() },
        detected,
        window_a_label: "Gemini 5 jam".into(),
        window_b_label: "Gemini mingguan".into(),
        live_windows,
        quota_source,
        note: None,
    };
    let cutoff_ms = now_ms - 31 * 86_400_000;
    let cutoff_secs = (cutoff_ms.max(0) / 1000) as u64;
    let mut events = Vec::new();
    for root in dirs {
        let brain = root.join("brain");
        let Ok(entries) = std::fs::read_dir(brain) else { continue };
        for entry in entries.flatten() {
            let log = entry
                .path()
                .join(".system_generated")
                .join("logs")
                .join("transcript.jsonl");
            if log.exists() && file_modified_recent(&log, cutoff_secs) {
                parse_transcript(&log, cutoff_ms, &mut events);
            }
        }
    }
    (meta, events)
}

fn antigravity_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    let push_gemini = |out: &mut Vec<PathBuf>, root: &Path| {
        for sub in ["antigravity", "antigravity-cli", "antigravity-ide"] {
            let p = root.join(".gemini").join(sub);
            if p.exists() {
                out.push(p);
            }
        }
    };
    if let Some(home) = std::env::var_os("USERPROFILE").map(PathBuf::from) {
        push_gemini(&mut dirs, &home);
    }
    for w in crate::features::agent_activity::wsl::discover_wsl_homes() {
        push_gemini(&mut dirs, &w.root);
    }
    dirs
}

fn fetch_agy_cli_windows() -> Vec<QuotaWindow> {
    let mut cmd = std::process::Command::new("agy");
    cmd.args(["-p", "/usage"]);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    let Ok(output) = cmd.output() else { return Vec::new() };
    if !output.status.success() {
        return Vec::new();
    }
    let stdout = String::from_utf8_lossy(&output.stdout);
    parse_agy_usage_text(&stdout)
}

pub fn parse_agy_usage_text(stdout: &str) -> Vec<QuotaWindow> {
    let mut windows = Vec::new();
    for line in stdout.lines() {
        let Some(pct_pos) = line.find('%') else { continue };
        let before = line[..pct_pos].trim_end();
        let num_str: String = before
            .chars()
            .rev()
            .take_while(|c| c.is_ascii_digit() || *c == '.')
            .collect::<String>()
            .chars()
            .rev()
            .collect();
        let Ok(pct) = num_str.parse::<f64>() else { continue };
        let lower = line.to_ascii_lowercase();
        let label = if lower.contains("5h") || lower.contains("5-hour") || lower.contains("5 hour") {
            "Gemini 5 jam"
        } else if lower.contains("week") {
            "Gemini mingguan"
        } else {
            continue;
        };
        if windows.iter().any(|w: &QuotaWindow| w.label == label) {
            continue;
        }
        windows.push(QuotaWindow {
            label: label.into(),
            used_pct: pct.clamp(0.0, 100.0).round(),
            tokens: 0,
            reset_label: "—".into(),
            is_live_quota: true,
        });
    }
    windows
}

pub fn parse_antigravity_line(line: &str) -> Option<UsageEvent> {
    if !line.contains("\"input_tokens\"") && !line.contains("\"output_tokens\"") {
        return None;
    }
    let val: Value = serde_json::from_str(line).ok()?;
    let ts_ms = val.get("created_at").and_then(|v| v.as_str()).and_then(parse_rfc3339_ms)?;
    let model = val
        .get("model")
        .and_then(|v| v.as_str())
        .filter(|s| !s.is_empty())
        .unwrap_or("gemini")
        .to_string();
    let input = val.get("input_tokens").and_then(|v| v.as_u64()).unwrap_or(0);
    let cache_write = val.get("cache_write_tokens").and_then(|v| v.as_u64()).unwrap_or(0);
    let cache_read = val.get("cache_read_tokens").and_then(|v| v.as_u64()).unwrap_or(0);
    let output = val.get("output_tokens").and_then(|v| v.as_u64()).unwrap_or(0);
    if input + cache_write + cache_read + output == 0 {
        return None;
    }
    Some(UsageEvent {
        app_id: "antigravity".into(),
        app_name: "Antigravity".into(),
        model,
        ts_ms,
        input,
        cache_write,
        cache_read,
        output,
        exact_cost_usd: None,
    })
}

fn parse_transcript(path: &Path, cutoff_ms: i64, out: &mut Vec<UsageEvent>) {
    let Ok(file) = File::open(path) else { return };
    for line in BufReader::new(file).lines().map_while(Result::ok) {
        let Some(ev) = parse_antigravity_line(&line) else { continue };
        if ev.ts_ms >= cutoff_ms {
            out.push(ev);
        }
    }
}
