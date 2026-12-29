use super::claude_api;
use super::model::{file_modified_recent, parse_rfc3339_ms, ToolMeta, UsageEvent};
use serde_json::Value;
use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};

pub fn collect(now_ms: i64) -> (ToolMeta, Vec<UsageEvent>) {
    let base = claude_dir();
    let wsl_dirs: Vec<PathBuf> = crate::features::agent_activity::wsl::discover_wsl_homes()
        .iter()
        .map(|h| h.root.join(".claude"))
        .filter(|p| p.exists())
        .collect();
    let detected = base.as_ref().map(|p| p.exists()).unwrap_or(false) || !wsl_dirs.is_empty();
    let mut plan = base
        .as_deref()
        .and_then(read_plan_label)
        .unwrap_or_else(|| "Lokal".into());
    let mut live_windows = None;
    let mut quota_source = String::from("Lokal");
    let mut note = None;

    if let Some(ref root) = base {
        if let Some(online) = claude_api::fetch_live(root, now_ms) {
            if let Some(p) = online.plan {
                plan = p;
            }
            if !online.windows.is_empty() {
                live_windows = Some(online.windows);
                quota_source = "Live".into();
            } else if online.rate_limited {
                note = Some("Batas permintaan API tercapai, menampilkan lokal".into());
            }
        }
    }

    let meta = ToolMeta {
        id: "claude".into(),
        name: "Claude".into(),
        plan,
        detected,
        window_a_label: "5 jam".into(),
        window_b_label: "Mingguan".into(),
        live_windows,
        quota_source,
        note,
    };
    let cutoff_ms = now_ms - 31 * 86_400_000;
    let cutoff_secs = (cutoff_ms.max(0) / 1000) as u64;
    let mut files = Vec::new();
    if let Some(ref root) = base {
        collect_jsonl(&root.join("projects"), cutoff_secs, &mut files);
    }
    for wd in &wsl_dirs {
        collect_jsonl(&wd.join("projects"), cutoff_secs, &mut files);
    }
    let mut dedup: HashMap<String, UsageEvent> = HashMap::new();
    let mut fallback_idx: u64 = 0;
    for path in files {
        parse_claude_jsonl(&path, cutoff_ms, &mut dedup, &mut fallback_idx);
    }
    (meta, dedup.into_values().collect())
}

fn claude_dir() -> Option<PathBuf> {
    if let Ok(custom) = std::env::var("CLAUDE_CONFIG_DIR") {
        if !custom.trim().is_empty() {
            return Some(PathBuf::from(custom));
        }
    }
    std::env::var_os("USERPROFILE").map(|h| PathBuf::from(h).join(".claude"))
}

fn read_plan_label(root: &Path) -> Option<String> {
    let raw = std::fs::read_to_string(root.join(".credentials.json")).ok()?;
    let val: Value = serde_json::from_str(&raw).ok()?;
    let sub = val
        .get("claudeAiOauth")
        .and_then(|v| v.get("subscriptionType"))
        .and_then(|v| v.as_str())?;
    Some(match sub.to_ascii_lowercase().as_str() {
        "max" => "Max".into(),
        "pro" => "Pro".into(),
        "team" => "Team".into(),
        "enterprise" => "Enterprise".into(),
        _ => "Lokal".into(),
    })
}

fn collect_jsonl(dir: &Path, cutoff_secs: u64, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_jsonl(&path, cutoff_secs, out);
        } else if path.extension().and_then(|e| e.to_str()) == Some("jsonl")
            && file_modified_recent(&path, cutoff_secs)
        {
            out.push(path);
        }
    }
}

pub fn parse_claude_line(line: &str) -> Option<(Option<String>, UsageEvent)> {
    if !line.contains("\"usage\"") {
        return None;
    }
    let val: Value = serde_json::from_str(line).ok()?;
    let msg = val.get("message")?;
    let usage = msg.get("usage")?;
    let ts_ms = val.get("timestamp").and_then(|v| v.as_str()).and_then(parse_rfc3339_ms)?;
    let model = msg
        .get("model")
        .and_then(|v| v.as_str())
        .filter(|s| !s.is_empty())
        .unwrap_or("claude")
        .to_string();
    let input = usage.get("input_tokens").and_then(|v| v.as_u64()).unwrap_or(0);
    let cache_write = usage.get("cache_creation_input_tokens").and_then(|v| v.as_u64()).unwrap_or(0);
    let cache_read = usage.get("cache_read_input_tokens").and_then(|v| v.as_u64()).unwrap_or(0);
    let output = usage.get("output_tokens").and_then(|v| v.as_u64()).unwrap_or(0);
    if input + cache_write + cache_read + output == 0 {
        return None;
    }
    let msg_id = msg.get("id").and_then(|v| v.as_str()).map(|s| s.to_string());
    Some((
        msg_id,
        UsageEvent {
            app_id: "claude".into(),
            app_name: "Claude".into(),
            model,
            ts_ms,
            input,
            cache_write,
            cache_read,
            output,
            exact_cost_usd: None,
        },
    ))
}

fn parse_claude_jsonl(
    path: &Path,
    cutoff_ms: i64,
    dedup: &mut HashMap<String, UsageEvent>,
    fallback_idx: &mut u64,
) {
    let Ok(file) = File::open(path) else { return };
    for line in BufReader::new(file).lines().map_while(Result::ok) {
        let Some((msg_id, ev)) = parse_claude_line(&line) else { continue };
        if ev.ts_ms < cutoff_ms { continue; }
        let key = msg_id.unwrap_or_else(|| {
            *fallback_idx += 1;
            format!("no-id-{}", *fallback_idx)
        });
        dedup.insert(key, ev);
    }
}
