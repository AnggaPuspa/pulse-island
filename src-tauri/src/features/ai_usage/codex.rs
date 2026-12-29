use super::codex_api;
use super::model::{file_modified_recent, parse_rfc3339_ms, ToolMeta, UsageEvent};
use rusqlite::{Connection, OpenFlags};
use serde_json::Value;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};

pub fn collect(now_ms: i64) -> (ToolMeta, Vec<UsageEvent>) {
    let base = codex_dir();
    let wsl_dirs: Vec<PathBuf> = crate::features::agent_activity::wsl::discover_wsl_homes()
        .iter()
        .map(|h| h.root.join(".codex"))
        .filter(|p| p.exists())
        .collect();
    let detected = base.as_ref().map(|p| p.exists()).unwrap_or(false) || !wsl_dirs.is_empty();
    let mut plan = base
        .as_deref()
        .and_then(read_codex_plan)
        .unwrap_or_else(|| "Lokal".into());
    let mut live_windows = None;
    let mut quota_source = String::from("Lokal");

    if let Some(ref root) = base {
        if let Some(online) = codex_api::fetch_live(root, now_ms) {
            if let Some(p) = online.plan {
                plan = p;
            }
            if !online.windows.is_empty() {
                live_windows = Some(online.windows);
                quota_source = "Live".into();
            }
        }
    }

    let meta = ToolMeta {
        id: "codex".into(),
        name: "Codex".into(),
        plan,
        detected,
        window_a_label: "5 jam".into(),
        window_b_label: "Mingguan".into(),
        live_windows,
        quota_source,
        note: None,
    };
    let cutoff_ms = now_ms - 31 * 86_400_000;
    let cutoff_secs = (cutoff_ms.max(0) / 1000) as u64;
    let mut files = Vec::new();
    if let Some(ref root) = base {
        collect_jsonl(&root.join("sessions"), cutoff_secs, &mut files);
    }
    for wd in &wsl_dirs {
        collect_jsonl(&wd.join("sessions"), cutoff_secs, &mut files);
    }
    let mut events = Vec::new();
    for path in &files {
        parse_rollout_jsonl(path, cutoff_ms, &mut events);
    }
    if events.is_empty() {
        if let Some(ref root) = base {
            read_state_sqlite(&root.join("state_5.sqlite"), cutoff_ms, &mut events);
        }
        for wd in &wsl_dirs {
            read_state_sqlite(&wd.join("state_5.sqlite"), cutoff_ms, &mut events);
        }
    }
    (meta, events)
}

fn codex_dir() -> Option<PathBuf> {
    if let Ok(custom) = std::env::var("CODEX_HOME") {
        if !custom.trim().is_empty() {
            return Some(PathBuf::from(custom));
        }
    }
    std::env::var_os("USERPROFILE").map(|h| PathBuf::from(h).join(".codex"))
}

fn read_codex_plan(root: &Path) -> Option<String> {
    let raw = std::fs::read_to_string(root.join("config.toml")).ok()?;
    let lower = raw.to_ascii_lowercase();
    if lower.contains("chatgpt_plus") || lower.contains("plus") {
        return Some("Plus".into());
    }
    if lower.contains("pro") {
        return Some("Pro".into());
    }
    None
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

fn parse_rollout_jsonl(path: &Path, cutoff_ms: i64, out: &mut Vec<UsageEvent>) {
    let Ok(file) = File::open(path) else { return };
    let mut current_model = String::from("gpt-5-codex");
    for line in BufReader::new(file).lines().map_while(Result::ok) {
        if line.contains("\"turn_context\"") {
            if let Ok(val) = serde_json::from_str::<Value>(&line) {
                if let Some(m) = val.pointer("/payload/model").and_then(|v| v.as_str()) {
                    if !m.is_empty() {
                        current_model = m.to_string();
                    }
                }
            }
            continue;
        }
        if !line.contains("\"token_count\"") {
            continue;
        }
        let Ok(val) = serde_json::from_str::<Value>(&line) else { continue };
        let Some(ts_ms) = val.get("timestamp").and_then(|v| v.as_str()).and_then(parse_rfc3339_ms) else {
            continue;
        };
        if ts_ms < cutoff_ms { continue; }
        let Some(usage) = val.pointer("/payload/info/last_token_usage") else { continue };
        let raw_in = usage.get("input_tokens").and_then(|v| v.as_u64()).unwrap_or(0);
        let cache_read = usage.get("cached_input_tokens").and_then(|v| v.as_u64()).unwrap_or(0);
        let input = raw_in.saturating_sub(cache_read);
        let output = usage.get("output_tokens").and_then(|v| v.as_u64()).unwrap_or(0);
        if input + cache_read + output == 0 { continue; }
        out.push(UsageEvent {
            app_id: "codex".into(),
            app_name: "Codex".into(),
            model: current_model.clone(),
            ts_ms,
            input,
            cache_write: 0,
            cache_read,
            output,
            exact_cost_usd: None,
        });
    }
}

fn read_state_sqlite(path: &Path, cutoff_ms: i64, out: &mut Vec<UsageEvent>) {
    if !path.exists() { return; }
    let flags = OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX;
    let Ok(con) = Connection::open_with_flags(path, flags) else { return };
    let _ = con.busy_timeout(std::time::Duration::from_millis(150));
    let Ok(mut stmt) = con.prepare(
        "SELECT updated_at, model_provider, tokens_used FROM threads WHERE tokens_used > 0",
    ) else { return };
    let Ok(rows) = stmt.query_map([], |r| {
        Ok((r.get::<_, i64>(0)?, r.get::<_, Option<String>>(1)?, r.get::<_, i64>(2)?))
    }) else { return };
    for row in rows.flatten() {
        let ts_ms = if row.0 > 1_000_000_000_000 { row.0 } else { row.0 * 1000 };
        if ts_ms < cutoff_ms || row.2 <= 0 { continue; }
        let model = row.1.filter(|s| !s.is_empty()).unwrap_or_else(|| "codex".into());
        out.push(UsageEvent {
            app_id: "codex".into(),
            app_name: "Codex".into(),
            model,
            ts_ms,
            input: row.2 as u64,
            cache_write: 0,
            cache_read: 0,
            output: 0,
            exact_cost_usd: None,
        });
    }
}
