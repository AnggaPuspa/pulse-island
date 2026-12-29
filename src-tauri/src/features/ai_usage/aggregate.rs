use super::model::{
    estimate_cost_usd, format_reset_label, AiUsageSnapshot, QuotaWindow, ToolMeta, ToolUsageCard,
    UsageEvent, UsageRow,
};
use chrono::{Local, TimeZone};
use std::collections::HashMap;

const HOUR_MS: i64 = 3_600_000;
const DAY_MS: i64 = 86_400_000;

pub fn aggregate_usage(
    metas: Vec<ToolMeta>,
    events: &[UsageEvent],
    now_ms: i64,
) -> AiUsageSnapshot {
    let today_start = local_midnight_ms(now_ms);
    let week_start = now_ms - 7 * DAY_MS;
    let month_start = now_ms - 30 * DAY_MS;
    let win5h_start = now_ms - 5 * HOUR_MS;
    let cards = metas
        .into_iter()
        .map(|m| build_card(m, events, today_start, week_start, month_start, win5h_start, now_ms))
        .collect();
    AiUsageSnapshot {
        updated_at_ms: now_ms,
        cards,
        today_rows: group_rows(events, today_start, false),
        week_rows: group_rows(events, week_start, false),
        month_rows: group_rows(events, month_start, false),
        daily_rows: group_rows(events, month_start, true),
    }
}

fn build_card(
    meta: ToolMeta,
    events: &[UsageEvent],
    today_start: i64,
    week_start: i64,
    month_start: i64,
    win5h_start: i64,
    now_ms: i64,
) -> ToolUsageCard {
    let (mut today_tok, mut today_cost) = (0u64, 0.0);
    let (mut week_tok, mut week_cost) = (0u64, 0.0);
    let (mut month_tok, mut month_cost) = (0u64, 0.0);
    let (mut win5h_tok, mut cur_models, mut other_models) = (0u64, 0u64, 0u64);
    let (mut oldest_5h, mut oldest_week) = (i64::MAX, i64::MAX);

    for ev in events.iter().filter(|e| e.app_id == meta.id) {
        let tot = ev.input + ev.cache_write + ev.cache_read + ev.output;
        let cost = ev.exact_cost_usd.unwrap_or_else(|| {
            estimate_cost_usd(&ev.model, ev.input, ev.cache_write, ev.cache_read, ev.output)
        });
        if ev.ts_ms >= month_start {
            month_tok += tot;
            month_cost += cost;
            if is_cursor_model(&ev.model) { cur_models += tot; } else { other_models += tot; }
        }
        if ev.ts_ms >= week_start {
            week_tok += tot;
            week_cost += cost;
            oldest_week = oldest_week.min(ev.ts_ms);
        }
        if ev.ts_ms >= win5h_start {
            win5h_tok += tot;
            oldest_5h = oldest_5h.min(ev.ts_ms);
        }
        if ev.ts_ms >= today_start {
            today_tok += tot;
            today_cost += cost;
        }
    }

    let windows = match meta.live_windows {
        Some(w) if !w.is_empty() => w,
        _ if meta.id == "cursor" => vec![
            local_win(meta.window_a_label, cur_models, "30 hari".into()),
            local_win(meta.window_b_label, other_models, "30 hari".into()),
        ],
        _ => vec![
            local_win(meta.window_a_label, win5h_tok, eta_opt(oldest_5h, 5 * HOUR_MS, now_ms)),
            local_win(meta.window_b_label, week_tok, eta_opt(oldest_week, 7 * DAY_MS, now_ms)),
        ],
    };

    ToolUsageCard {
        id: meta.id, name: meta.name, plan: meta.plan, detected: meta.detected,
        quota_source: meta.quota_source, windows,
        today_tokens: today_tok, today_cost: round2(today_cost),
        week_tokens: week_tok, week_cost: round2(week_cost),
        month_tokens: month_tok, month_cost: round2(month_cost),
        note: meta.note,
    }
}

fn local_win(label: String, tokens: u64, reset_label: String) -> QuotaWindow {
    QuotaWindow { label, used_pct: 0.0, tokens, reset_label, is_live_quota: false }
}

fn is_cursor_model(model: &str) -> bool {
    let m = model.to_ascii_lowercase();
    m.contains("cursor") || m.contains("auto") || m.contains("grok") || m.contains("composer")
}

fn round2(val: f64) -> f64 {
    (val * 100.0).round() / 100.0
}

fn eta_opt(oldest_ms: i64, window_ms: i64, now_ms: i64) -> String {
    if oldest_ms == i64::MAX { return "—".into(); }
    format_reset_label(oldest_ms + window_ms, now_ms)
}

fn local_midnight_ms(now_ms: i64) -> i64 {
    let Some(dt) = Local.timestamp_millis_opt(now_ms).single() else { return now_ms - DAY_MS; };
    let naive = dt.date_naive().and_hms_opt(0, 0, 0).expect("midnight");
    Local.from_local_datetime(&naive).earliest().map(|d| d.timestamp_millis()).unwrap_or(now_ms - DAY_MS)
}

fn local_date_str(ts_ms: i64) -> String {
    Local.timestamp_millis_opt(ts_ms).single().map(|d| d.format("%Y-%m-%d").to_string()).unwrap_or_else(|| "—".into())
}

fn group_rows(events: &[UsageEvent], cutoff_ms: i64, by_date: bool) -> Vec<UsageRow> {
    let mut map: HashMap<(Option<String>, String, String), UsageRow> = HashMap::new();
    for ev in events.iter().filter(|e| e.ts_ms >= cutoff_ms) {
        let date = if by_date { Some(local_date_str(ev.ts_ms)) } else { None };
        let key = (date.clone(), ev.app_id.clone(), ev.model.clone());
        let cost = ev.exact_cost_usd.unwrap_or_else(|| {
            estimate_cost_usd(&ev.model, ev.input, ev.cache_write, ev.cache_read, ev.output)
        });
        let entry = map.entry(key).or_insert_with(|| UsageRow {
            app_id: ev.app_id.clone(), app: ev.app_name.clone(), model: ev.model.clone(), date,
            input: 0, cache_write: 0, cache_read: 0, output: 0, total: 0, cost_usd: 0.0,
        });
        entry.input += ev.input;
        entry.cache_write += ev.cache_write;
        entry.cache_read += ev.cache_read;
        entry.output += ev.output;
        entry.total += ev.input + ev.cache_write + ev.cache_read + ev.output;
        entry.cost_usd += cost;
    }
    let mut rows: Vec<UsageRow> = map
        .into_values()
        .map(|mut r| { r.cost_usd = round2(r.cost_usd); r })
        .collect();
    rows.sort_by(|a, b| b.date.cmp(&a.date).then_with(|| b.total.cmp(&a.total)));
    rows
}
