// Reads exact per-turn token and USD usage from ~/.grok/sessions/*/*/usage.json.

use super::model::{file_modified_recent, parse_rfc3339_ms, ToolMeta, UsageEvent};
use serde_json::Value;
use std::path::PathBuf;

const COST_TICKS_PER_USD: f64 = 10_000_000_000.0;

pub fn collect(now_ms: i64) -> (ToolMeta, Vec<UsageEvent>) {
    let dirs = grok_dirs();
    let detected = !dirs.is_empty();
    let is_build = dirs.iter().any(|d| d.join("build-desktop").exists());
    let cutoff_ms = now_ms - 31 * 86_400_000;
    let cutoff_secs = (cutoff_ms.max(0) / 1000) as u64;
    let mut events = Vec::new();

    for root in &dirs {
        let sessions = root.join("sessions");
        let Ok(workspaces) = std::fs::read_dir(sessions) else { continue };
        for ws in workspaces.flatten() {
            let Ok(sess_dirs) = std::fs::read_dir(ws.path()) else { continue };
            for sd in sess_dirs.flatten() {
                let usage_file = sd.path().join("usage.json");
                if usage_file.exists() && file_modified_recent(&usage_file, cutoff_secs) {
                    if let Ok(raw) = std::fs::read_to_string(&usage_file) {
                        parse_grok_usage_json(&raw, cutoff_ms, &mut events);
                    }
                }
            }
        }
    }

    let note = if detected {
        Some("Token & biaya asli dari sesi ~/.grok".into())
    } else {
        None
    };

    let plan = read_grok_plan(&dirs)
        .unwrap_or_else(|| if is_build { "Build".into() } else { "Lokal".into() });
    let meta = ToolMeta {
        id: "grok".into(),
        name: "Grok".into(),
        plan,
        detected,
        window_a_label: "Grok 5 jam".into(),
        window_b_label: "Grok mingguan".into(),
        live_windows: None,
        quota_source: "Lokal".into(),
        note,
    };
    (meta, events)
}

fn read_grok_plan(dirs: &[PathBuf]) -> Option<String> {
    for dir in dirs {
        if let Ok(raw) = std::fs::read_to_string(dir.join("settings_cache.json")) {
            if let Some(plan) = parse_grok_plan_json(&raw) {
                return Some(plan);
            }
        }
    }
    None
}

pub fn parse_grok_plan_json(raw: &str) -> Option<String> {
    let outer: Value = serde_json::from_str(raw).ok()?;
    let payload_str = outer.get("payload")?.as_str()?;
    let inner: Value = serde_json::from_str(payload_str).ok()?;
    let settings = inner.get("settings")?;
    for key in ["subscription_tier_display", "subscription_tier"] {
        if let Some(s) = settings.get(key).and_then(Value::as_str).map(str::trim) {
            if !s.is_empty() {
                return Some(s.to_string());
            }
        }
    }
    None
}

fn grok_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    let push_if = |out: &mut Vec<PathBuf>, p: PathBuf| {
        if p.exists() && !out.contains(&p) {
            out.push(p);
        }
    };
    if let Some(home) = std::env::var_os("USERPROFILE").map(PathBuf::from) {
        push_if(&mut dirs, home.join(".grok"));
    }
    for w in crate::features::agent_activity::wsl::discover_wsl_homes() {
        push_if(&mut dirs, w.root.join(".grok"));
    }
    dirs
}

pub fn parse_grok_usage_json(raw: &str, cutoff_ms: i64, out: &mut Vec<UsageEvent>) {
    let Ok(val) = serde_json::from_str::<Value>(raw) else { return };
    let updated_ms = val
        .get("updatedAt")
        .and_then(Value::as_str)
        .and_then(parse_rfc3339_ms)
        .unwrap_or(0);

    if let Some(turns) = val.get("turns").and_then(Value::as_array).filter(|a| !a.is_empty()) {
        for turn in turns {
            let ts_ms = turn
                .get("endedAt")
                .and_then(Value::as_str)
                .and_then(parse_rfc3339_ms)
                .unwrap_or(updated_ms);
            if ts_ms < cutoff_ms {
                continue;
            }
            push_stats_container(turn, ts_ms, out);
        }
        return;
    }

    if updated_ms >= cutoff_ms {
        if let Some(session) = val.get("session") {
            push_stats_container(session, updated_ms, out);
        }
    }
}

fn push_stats_container(container: &Value, ts_ms: i64, out: &mut Vec<UsageEvent>) {
    let fallback_model = container
        .get("primaryModelId")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .unwrap_or("grok");

    if let Some(map) = container.get("modelUsage").and_then(Value::as_object) {
        if !map.is_empty() {
            for (model_id, stats) in map {
                let model = if model_id.is_empty() { fallback_model } else { model_id.as_str() };
                push_model_stats(model, stats, ts_ms, out);
            }
            return;
        }
    }
    push_model_stats(fallback_model, container, ts_ms, out);
}

fn push_model_stats(model: &str, stats: &Value, ts_ms: i64, out: &mut Vec<UsageEvent>) {
    let raw_in = stats.get("inputTokens").and_then(Value::as_u64).unwrap_or(0);
    let cache_read = stats.get("cachedReadTokens").and_then(Value::as_u64).unwrap_or(0);
    let cache_write = stats.get("cacheCreationTokens").and_then(Value::as_u64).unwrap_or(0);
    let output = stats.get("outputTokens").and_then(Value::as_u64).unwrap_or(0);
    // Grok's inputTokens already includes cachedReadTokens; subtract to prevent double-counting.
    let input = raw_in.saturating_sub(cache_read);
    if input + cache_write + cache_read + output == 0 {
        return;
    }
    let exact_cost_usd = stats
        .get("costUsdTicks")
        .and_then(Value::as_u64)
        .map(|ticks| (ticks as f64) / COST_TICKS_PER_USD);
    out.push(UsageEvent {
        app_id: "grok".into(),
        app_name: "Grok".into(),
        model: model.to_string(),
        ts_ms,
        input,
        cache_write,
        cache_read,
        output,
        exact_cost_usd,
    });
}

#[cfg(test)]
mod tests {
    use super::{parse_grok_plan_json, parse_grok_usage_json};

    #[test]
    fn parses_grok_session_usage_json_with_exact_ticks_and_no_double_count() {
        let sample = r#"{"sessionId":"s1","updatedAt":"2026-12-29T00:50:14.828575300+00:00","turns":[
            {"turnNumber":1,"endedAt":"2026-12-29T00:37:34.786473500+00:00","primaryModelId":"grok-4.7-build",
             "modelUsage":{"grok-4.7-build":{"inputTokens":425575,"outputTokens":17556,"cachedReadTokens":371584,"cacheCreationTokens":0,"costUsdTicks":3991100000}}},
            {"turnNumber":2,"endedAt":"2026-12-29T00:50:14.828575300+00:00","primaryModelId":"grok-4.7-build",
             "modelUsage":{"grok-4.7-build":{"inputTokens":1635508,"outputTokens":32039,"cachedReadTokens":1495552,"cacheCreationTokens":0,"costUsdTicks":12199220000}}}
        ]}"#;
        let mut events = Vec::new();
        parse_grok_usage_json(sample, 0, &mut events);
        assert_eq!(events.len(), 2);
        let total: u64 = events.iter().map(|e| e.input + e.cache_write + e.cache_read + e.output).sum();
        let cost: f64 = events.iter().filter_map(|e| e.exact_cost_usd).sum();
        assert_eq!((total, events[0].app_id.as_str(), events[0].model.as_str()), (2_110_678, "grok", "grok-4.7-build"));
        assert!((cost - 1.619032).abs() < 0.0001);

        let cache = r#"{"payload":"{\"settings\":{\"subscription_tier\":null,\"subscription_tier_display\":\"SuperGrok\"}}"}"#;
        assert_eq!(parse_grok_plan_json(cache).as_deref(), Some("SuperGrok"));
        let fallback = r#"{"payload":"{\"settings\":{\"subscription_tier\":\"SuperGrok Heavy\",\"subscription_tier_display\":\"\"}}"}"#;
        assert_eq!(parse_grok_plan_json(fallback).as_deref(), Some("SuperGrok Heavy"));
        let empty = r#"{"payload":"{\"settings\":{\"subscription_tier\":null,\"subscription_tier_display\":null}}"}"#;
        assert_eq!(parse_grok_plan_json(empty), None);
    }
}
