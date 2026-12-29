use super::model::{format_reset_label, http_client, parse_ts_flexible, QuotaWindow};
use serde_json::Value;
use std::path::Path;

const USAGE_URL: &str = "https://chatgpt.com/backend-api/wham/usage";

pub struct CodexOnline {
    pub plan: Option<String>,
    pub windows: Vec<QuotaWindow>,
}

pub fn fetch_live(root: &Path, now_ms: i64) -> Option<CodexOnline> {
    let raw = std::fs::read_to_string(root.join("auth.json")).ok()?;
    let val: Value = serde_json::from_str(&raw).ok()?;
    let tokens = val.get("tokens")?;
    let access_token = tokens.get("access_token").and_then(|v| v.as_str()).filter(|s| !s.is_empty())?;
    let account_id = tokens.get("account_id").and_then(|v| v.as_str()).filter(|s| !s.is_empty());

    let client = http_client()?;
    let mut req = client.get(USAGE_URL).bearer_auth(access_token);
    if let Some(acc) = account_id {
        req = req.header("ChatGPT-Account-Id", acc);
    }
    let resp = req.send().ok()?;
    if !resp.status().is_success() {
        return None;
    }
    let body: Value = resp.json().ok()?;
    parse_codex_usage_json(&body, now_ms)
}

pub fn parse_codex_usage_json(val: &Value, now_ms: i64) -> Option<CodexOnline> {
    let plan = val
        .get("plan_type")
        .and_then(|v| v.as_str())
        .map(map_plan)
        .filter(|s| !s.is_empty());
    let rate = val.get("rate_limit")?;
    let mut windows = Vec::new();
    for key in ["primary_window", "secondary_window"] {
        let Some(entry) = rate.get(key).filter(|v| v.is_object()) else { continue };
        let Some(pct) = entry.get("used_percent").and_then(|v| v.as_f64()) else { continue };
        let secs = entry.get("limit_window_seconds").and_then(|v| v.as_i64()).unwrap_or(0);
        let label = if secs > 0 && secs <= 21_600 {
            "5 jam"
        } else if secs >= 500_000 {
            "Mingguan"
        } else {
            "Kuota"
        };
        let reset_label = if let Some(after) = entry.get("reset_after_seconds").and_then(|v| v.as_i64()) {
            format_reset_label(now_ms + after * 1000, now_ms)
        } else if let Some(at_ms) = entry.get("reset_at").and_then(parse_ts_flexible) {
            format_reset_label(at_ms, now_ms)
        } else {
            "—".into()
        };
        windows.push(QuotaWindow {
            label: label.into(),
            used_pct: pct.clamp(0.0, 100.0).round(),
            tokens: 0,
            reset_label,
            is_live_quota: true,
        });
    }
    if windows.is_empty() {
        return None;
    }
    Some(CodexOnline { plan, windows })
}

fn map_plan(raw: &str) -> String {
    match raw.trim().to_ascii_lowercase().as_str() {
        "plus" => "Plus".into(),
        "pro" => "Pro".into(),
        "team" => "Team".into(),
        "enterprise" => "Enterprise".into(),
        "free" => "Free".into(),
        _ => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::parse_codex_usage_json;
    use serde_json::json;

    #[test]
    fn parses_codex_wham_usage_response() {
        let body = json!({
            "plan_type": "plus",
            "rate_limit": {
                "primary_window": { "used_percent": 42, "limit_window_seconds": 18000, "reset_after_seconds": 1800 },
                "secondary_window": { "used_percent": 16, "limit_window_seconds": 604800, "reset_after_seconds": 360000 }
            }
        });
        let parsed = parse_codex_usage_json(&body, 0).expect("codex usage");
        assert_eq!(parsed.plan.as_deref(), Some("Plus"));
        assert_eq!(parsed.windows.len(), 2);
        assert_eq!(parsed.windows[0].label, "5 jam");
        assert_eq!(parsed.windows[0].used_pct, 42.0);
        assert!(parsed.windows[0].reset_label.starts_with("Reset "));
        assert!(parsed.windows[0].reset_label.contains("(30m)"));
        assert_eq!(parsed.windows[1].label, "Mingguan");
        assert_eq!(parsed.windows[1].used_pct, 16.0);
    }
}
