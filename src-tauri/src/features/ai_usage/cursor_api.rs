use super::model::{format_reset_label, http_client, parse_ts_flexible, QuotaWindow, UsageEvent};
use serde_json::{json, Value};

const PERIOD_URL: &str = "https://api2.cursor.sh/aiserver.v1.DashboardService/GetCurrentPeriodUsage";
const EVENTS_URL: &str = "https://api2.cursor.sh/aiserver.v1.DashboardService/GetFilteredUsageEvents";

pub struct CursorOnline {
    pub plan: Option<String>,
    pub windows: Vec<QuotaWindow>,
    pub events: Vec<UsageEvent>,
}

pub fn fetch_live(token: &str, now_ms: i64) -> Option<CursorOnline> {
    let client = http_client()?;
    let quota_resp = client
        .post(PERIOD_URL)
        .bearer_auth(token)
        .header("Connect-Protocol-Version", "1")
        .json(&json!({}))
        .send()
        .ok()?;
    if !quota_resp.status().is_success() {
        return None;
    }
    let quota_json: Value = quota_resp.json().ok()?;
    let (plan, windows) = parse_cursor_quota_json(&quota_json, now_ms);
    let events = fetch_events(&client, token, now_ms);
    if windows.is_empty() && events.is_empty() {
        return None;
    }
    Some(CursorOnline { plan, windows, events })
}

fn fetch_events(client: &reqwest::blocking::Client, token: &str, now_ms: i64) -> Vec<UsageEvent> {
    let start_ms = now_ms - 30 * 86_400_000;
    let mut events = Vec::new();
    for page in 1..=3 {
        let Ok(resp) = client
            .post(EVENTS_URL)
            .bearer_auth(token)
            .header("Connect-Protocol-Version", "1")
            .json(&json!({
                "startDate": start_ms.to_string(),
                "endDate": now_ms.to_string(),
                "page": page,
                "pageSize": 1000
            }))
            .send()
        else {
            break;
        };
        if !resp.status().is_success() {
            break;
        }
        let Ok(body) = resp.json::<Value>() else { break };
        let Some(items) = body.get("usageEventsDisplay").and_then(|v| v.as_array()) else {
            break;
        };
        let count = items.len();
        for item in items {
            if let Some(ev) = parse_cursor_event(item) {
                events.push(ev);
            }
        }
        if count < 1000 {
            break;
        }
    }
    events
}

pub fn parse_cursor_quota_json(val: &Value, now_ms: i64) -> (Option<String>, Vec<QuotaWindow>) {
    let plan = val
        .get("membershipType")
        .and_then(|v| v.as_str())
        .map(map_plan)
        .filter(|s| !s.is_empty());
    let reset_label = val
        .get("billingCycleEnd")
        .and_then(parse_ts_flexible)
        .map(|ms| format_reset_label(ms, now_ms))
        .unwrap_or_else(|| "—".into());

    let usage = val.pointer("/individualUsage/plan").or_else(|| val.get("planUsage"));
    let mut windows = Vec::new();
    if let Some(u) = usage {
        if let Some(auto_pct) = as_num(u.get("autoPercentUsed")) {
            windows.push(win("Model Cursor", auto_pct, &reset_label));
        }
        if let Some(api_pct) = as_num(u.get("apiPercentUsed")) {
            windows.push(win("Model lain", api_pct, &reset_label));
        }
        if windows.is_empty() {
            if let Some(tot_pct) = as_num(u.get("totalPercentUsed")) {
                windows.push(win("Kuota siklus", tot_pct, &reset_label));
            }
        }
    }
    (plan, windows)
}

pub fn parse_cursor_event(item: &Value) -> Option<UsageEvent> {
    let usage = item.get("tokenUsage")?;
    let ts_ms = item.get("timestamp").and_then(parse_ts_flexible)?;
    let model = item
        .get("model")
        .and_then(|v| v.as_str())
        .filter(|s| !s.is_empty())
        .unwrap_or("auto")
        .to_string();
    let input = usage.get("inputTokens").and_then(|v| v.as_u64()).unwrap_or(0);
    let cache_write = usage.get("cacheWriteTokens").and_then(|v| v.as_u64()).unwrap_or(0);
    let cache_read = usage.get("cacheReadTokens").and_then(|v| v.as_u64()).unwrap_or(0);
    let output = usage.get("outputTokens").and_then(|v| v.as_u64()).unwrap_or(0);
    if input + cache_write + cache_read + output == 0 {
        return None;
    }
    let exact_cost_usd = usage
        .get("totalCents")
        .and_then(|v| v.as_f64())
        .filter(|c| *c >= 0.0)
        .map(|c| ((c / 100.0) * 100.0).round() / 100.0);
    Some(UsageEvent {
        app_id: "cursor".into(),
        app_name: "Cursor".into(),
        model,
        ts_ms,
        input,
        cache_write,
        cache_read,
        output,
        exact_cost_usd,
    })
}

fn win(label: &str, pct: f64, reset_label: &str) -> QuotaWindow {
    QuotaWindow {
        label: label.into(),
        used_pct: pct.clamp(0.0, 100.0).round(),
        tokens: 0,
        reset_label: reset_label.into(),
        is_live_quota: true,
    }
}

fn as_num(v: Option<&Value>) -> Option<f64> {
    let val = v?;
    val.as_f64().or_else(|| val.as_str().and_then(|s| s.parse::<f64>().ok()))
}

fn map_plan(raw: &str) -> String {
    match raw.trim().to_ascii_lowercase().as_str() {
        "premium" | "pro" => "Pro".into(),
        "pro_plus" => "Pro+".into(),
        "ultra" => "Ultra".into(),
        "enterprise" | "business" => "Team".into(),
        "free" => "Free".into(),
        _ => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::{parse_cursor_event, parse_cursor_quota_json};
    use serde_json::json;

    #[test]
    fn parses_cursor_period_usage_and_events() {
        let now = 1_786_320_000_000i64;
        let q = json!({
            "membershipType": "pro",
            "billingCycleEnd": "1787356800000",
            "individualUsage": { "plan": { "autoPercentUsed": "76.4", "apiPercentUsed": 18.0 } }
        });
        let (plan, wins) = parse_cursor_quota_json(&q, now);
        assert_eq!(plan.as_deref(), Some("Pro"));
        assert_eq!(wins.len(), 2);
        assert_eq!(wins[0].used_pct, 76.0);
        assert_eq!(wins[1].used_pct, 18.0);
        assert!(wins[0].is_live_quota);

        let ev = json!({
            "timestamp": "2026-12-29T05:00:00Z",
            "model": "auto",
            "tokenUsage": { "inputTokens": 500, "cacheReadTokens": 1200, "outputTokens": 100, "totalCents": 12.4 }
        });
        let parsed = parse_cursor_event(&ev).expect("cursor event");
        assert_eq!(parsed.total_eq_check(), 1800);
        assert_eq!(parsed.exact_cost_usd, Some(0.12));
    }

    trait TotalCheck { fn total_eq_check(&self) -> u64; }
    impl TotalCheck for super::UsageEvent {
        fn total_eq_check(&self) -> u64 { self.input + self.cache_write + self.cache_read + self.output }
    }
}
