use serde::Serialize;
use serde_json::Value;
use std::time::Duration;

#[derive(Debug, Clone)]
pub struct UsageEvent {
    pub app_id: String,
    pub app_name: String,
    pub model: String,
    pub ts_ms: i64,
    pub input: u64,
    pub cache_write: u64,
    pub cache_read: u64,
    pub output: u64,
    pub exact_cost_usd: Option<f64>,
}

#[derive(Debug, Clone)]
pub struct ToolMeta {
    pub id: String,
    pub name: String,
    pub plan: String,
    pub detected: bool,
    pub window_a_label: String,
    pub window_b_label: String,
    pub live_windows: Option<Vec<QuotaWindow>>,
    pub quota_source: String,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct QuotaWindow {
    pub label: String,
    pub used_pct: f64,
    pub tokens: u64,
    pub reset_label: String,
    pub is_live_quota: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolUsageCard {
    pub id: String,
    pub name: String,
    pub plan: String,
    pub detected: bool,
    pub quota_source: String,
    pub windows: Vec<QuotaWindow>,
    pub today_tokens: u64,
    pub today_cost: f64,
    pub week_tokens: u64,
    pub week_cost: f64,
    pub month_tokens: u64,
    pub month_cost: f64,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UsageRow {
    pub app_id: String,
    pub app: String,
    pub model: String,
    pub date: Option<String>,
    pub input: u64,
    pub cache_write: u64,
    pub cache_read: u64,
    pub output: u64,
    pub total: u64,
    pub cost_usd: f64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AiUsageSnapshot {
    pub updated_at_ms: i64,
    pub cards: Vec<ToolUsageCard>,
    pub today_rows: Vec<UsageRow>,
    pub week_rows: Vec<UsageRow>,
    pub month_rows: Vec<UsageRow>,
    pub daily_rows: Vec<UsageRow>,
}

pub fn http_client() -> Option<reqwest::blocking::Client> {
    reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(8))
        .user_agent("PulseIsland/0.1")
        .build()
        .ok()
}

const ID_MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "Mei", "Jun", "Jul", "Agu", "Sep", "Okt", "Nov", "Des",
];

pub fn format_countdown_ms(rem_ms: i64) -> String {
    if rem_ms <= 0 {
        return "segera".into();
    }
    let hours = rem_ms / 3_600_000;
    let mins = (rem_ms % 3_600_000) / 60_000;
    if hours >= 24 {
        format!("{}h {}j", hours / 24, hours % 24)
    } else if hours > 0 {
        format!("{}j {}m", hours, mins)
    } else {
        format!("{}m", mins.max(1))
    }
}

pub fn format_reset_label(reset_ms: i64, now_ms: i64) -> String {
    use chrono::{Datelike, Local, TimeZone, Timelike};
    let rem_ms = reset_ms - now_ms;
    if rem_ms <= 0 {
        return "Reset segera".into();
    }
    let cd = format_countdown_ms(rem_ms);
    let Some(dt) = Local.timestamp_millis_opt(reset_ms).single() else {
        return format!("Reset dlm {cd}");
    };
    if rem_ms < 24 * 3_600_000 {
        format!("Reset {:02}:{:02} ({cd})", dt.hour(), dt.minute())
    } else {
        let mon = ID_MONTHS[(dt.month().saturating_sub(1) as usize).min(11)];
        format!("Reset {} {} {:02}:{:02} ({cd})", dt.day(), mon, dt.hour(), dt.minute())
    }
}

pub fn parse_ts_flexible(val: &Value) -> Option<i64> {
    if let Some(s) = val.as_str() {
        if let Some(ms) = parse_rfc3339_ms(s) {
            return Some(ms);
        }
        if let Ok(n) = s.trim().parse::<i64>() {
            return Some(if n > 1_000_000_000_000 { n } else { n * 1000 });
        }
    }
    if let Some(n) = val.as_i64() {
        return Some(if n > 1_000_000_000_000 { n } else { n * 1000 });
    }
    None
}

/// Estimated USD per 1M tokens: (input, cache_write, cache_read, output).
pub fn model_pricing(model: &str) -> (f64, f64, f64, f64) {
    let m = model.to_ascii_lowercase();
    if m.contains("opus") { return (15.0, 18.75, 1.5, 75.0); }
    if m.contains("sonnet") { return (3.0, 3.75, 0.3, 15.0); }
    if m.contains("haiku") { return (0.8, 1.0, 0.08, 4.0); }
    if m.contains("gpt-5") || m.contains("codex") || m.contains("o3") { return (2.5, 2.5, 0.25, 10.0); }
    if m.contains("gpt-4o-mini") || m.contains("o4-mini") || m.contains("-mini") { return (0.6, 0.6, 0.15, 2.4); }
    if m.contains("neon") || m.contains("gemini-3-pro") || m.contains("gemini-2.5-pro") { return (1.25, 1.25, 0.31, 10.0); }
    if m.contains("flash") || m.contains("helium") || m.contains("carbon") { return (0.3, 0.3, 0.075, 2.5); }
    if m.contains("grok") { return (3.0, 3.0, 0.75, 15.0); }
    (1.5, 1.5, 0.3, 6.0)
}

pub fn estimate_cost_usd(
    model: &str,
    input: u64,
    cache_write: u64,
    cache_read: u64,
    output: u64,
) -> f64 {
    let (p_in, p_cw, p_cr, p_out) = model_pricing(model);
    let usd = (input as f64 * p_in
        + cache_write as f64 * p_cw
        + cache_read as f64 * p_cr
        + output as f64 * p_out)
        / 1_000_000.0;
    (usd * 100.0).round() / 100.0
}

pub fn parse_rfc3339_ms(raw: &str) -> Option<i64> {
    chrono::DateTime::parse_from_rfc3339(raw)
        .ok()
        .map(|dt| dt.timestamp_millis())
}

pub fn file_modified_recent(path: &std::path::Path, cutoff_secs: u64) -> bool {
    let Ok(meta) = std::fs::metadata(path) else {
        return false;
    };
    let Ok(mtime) = meta.modified() else {
        return true;
    };
    mtime
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() >= cutoff_secs)
        .unwrap_or(true)
}
