use super::model::{format_reset_label, http_client, parse_ts_flexible, QuotaWindow};
use serde_json::Value;
use std::path::Path;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

const USAGE_URL: &str = "https://api.anthropic.com/api/oauth/usage";
const BETA_HEADER: &str = "oauth-2025-04-20";
const DEFAULT_BACKOFF_SECS: u64 = 120;

pub struct ClaudeOnline {
    pub plan: Option<String>,
    pub windows: Vec<QuotaWindow>,
    pub rate_limited: bool,
}

fn backoff_until() -> &'static Mutex<Option<Instant>> {
    static BACKOFF: OnceLock<Mutex<Option<Instant>>> = OnceLock::new();
    BACKOFF.get_or_init(|| Mutex::new(None))
}

fn is_backed_off() -> bool {
    if let Ok(guard) = backoff_until().lock() {
        if let Some(until) = *guard {
            return Instant::now() < until;
        }
    }
    false
}

fn set_backoff(secs: u64) {
    if let Ok(mut guard) = backoff_until().lock() {
        *guard = Some(Instant::now() + Duration::from_secs(secs.max(30)));
    }
}

pub fn fetch_live(root: &Path, now_ms: i64) -> Option<ClaudeOnline> {
    if is_backed_off() {
        return Some(ClaudeOnline { plan: None, windows: Vec::new(), rate_limited: true });
    }
    let raw = std::fs::read_to_string(root.join(".credentials.json")).ok()?;
    let val: Value = serde_json::from_str(&raw).ok()?;
    let oauth = val.get("claudeAiOauth")?;
    let token = oauth.get("accessToken").and_then(|v| v.as_str()).filter(|s| !s.is_empty())?;
    let plan = oauth
        .get("subscriptionType")
        .and_then(|v| v.as_str())
        .map(map_plan)
        .filter(|s| !s.is_empty());

    let client = http_client()?;
    let resp = client
        .get(USAGE_URL)
        .bearer_auth(token)
        .header("anthropic-beta", BETA_HEADER)
        .send()
        .ok()?;

    if resp.status().as_u16() == 429 {
        let retry = resp
            .headers()
            .get("retry-after")
            .and_then(|v| v.to_str().ok())
            .and_then(|s| s.parse::<u64>().ok())
            .unwrap_or(DEFAULT_BACKOFF_SECS);
        set_backoff(retry);
        return Some(ClaudeOnline { plan, windows: Vec::new(), rate_limited: true });
    }
    if !resp.status().is_success() {
        return None;
    }
    let body: Value = resp.json().ok()?;
    let windows = parse_claude_usage_json(&body, now_ms);
    if windows.is_empty() {
        return None;
    }
    Some(ClaudeOnline { plan, windows, rate_limited: false })
}

pub fn parse_claude_usage_json(val: &Value, now_ms: i64) -> Vec<QuotaWindow> {
    let mut windows = Vec::new();
    for (key, label) in [("five_hour", "5 jam"), ("seven_day", "Mingguan")] {
        let Some(entry) = val.get(key) else { continue };
        let Some(pct) = entry.get("utilization").and_then(|v| v.as_f64()) else { continue };
        let reset_label = entry
            .get("resets_at")
            .and_then(parse_ts_flexible)
            .map(|ms| format_reset_label(ms, now_ms))
            .unwrap_or_else(|| "—".into());
        windows.push(QuotaWindow {
            label: label.into(),
            used_pct: pct.clamp(0.0, 100.0).round(),
            tokens: 0,
            reset_label,
            is_live_quota: true,
        });
    }
    windows
}

fn map_plan(raw: &str) -> String {
    match raw.trim().to_ascii_lowercase().as_str() {
        "max" => "Max".into(),
        "pro" => "Pro".into(),
        "team" => "Team".into(),
        "enterprise" => "Enterprise".into(),
        _ => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::parse_claude_usage_json;
    use serde_json::json;

    #[test]
    fn parses_claude_oauth_usage_response() {
        let now = chrono::DateTime::parse_from_rfc3339("2026-12-29T10:00:00Z")
            .unwrap()
            .timestamp_millis();
        let body = json!({
            "five_hour": { "utilization": 34.2, "resets_at": "2026-12-29T12:13:00Z" },
            "seven_day": { "utilization": 58.0, "resets_at": "2027-01-01T15:00:00Z" }
        });
        let wins = parse_claude_usage_json(&body, now);
        assert_eq!(wins.len(), 2);
        assert_eq!(wins[0].label, "5 jam");
        assert_eq!(wins[0].used_pct, 34.0);
        assert!(wins[0].is_live_quota);
        assert!(wins[0].reset_label.starts_with("Reset "));
        assert!(wins[0].reset_label.contains("(2j 13m)"));
        assert_eq!(wins[1].label, "Mingguan");
        assert_eq!(wins[1].used_pct, 58.0);
    }
}
