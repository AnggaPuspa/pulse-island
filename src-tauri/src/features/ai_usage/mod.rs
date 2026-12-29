pub mod aggregate;
pub mod antigravity;
pub mod antigravity_api;
pub mod claude;
pub mod claude_api;
pub mod codex;
pub mod codex_api;
pub mod cursor;
pub mod cursor_api;
pub mod grok;
pub mod model;

use aggregate::aggregate_usage;
use model::AiUsageSnapshot;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

const CACHE_TTL: Duration = Duration::from_secs(60);

fn cache() -> &'static Mutex<Option<(Instant, AiUsageSnapshot)>> {
    static CACHE: OnceLock<Mutex<Option<(Instant, AiUsageSnapshot)>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(None))
}

fn collect_now() -> AiUsageSnapshot {
    let now_ms = chrono::Utc::now().timestamp_millis();
    let (res_claude, res_codex, res_cursor, res_grok, res_ag) = std::thread::scope(|s| {
        let t_cl = s.spawn(|| claude::collect(now_ms));
        let t_cx = s.spawn(|| codex::collect(now_ms));
        let t_cu = s.spawn(|| cursor::collect(now_ms));
        let t_gr = s.spawn(|| grok::collect(now_ms));
        let t_ag = s.spawn(|| antigravity::collect(now_ms));
        (
            t_cl.join().expect("claude collector"),
            t_cx.join().expect("codex collector"),
            t_cu.join().expect("cursor collector"),
            t_gr.join().expect("grok collector"),
            t_ag.join().expect("antigravity collector"),
        )
    });

    let (m_claude, e_claude) = res_claude;
    let (m_codex, e_codex) = res_codex;
    let (m_cursor, e_cursor) = res_cursor;
    let (m_grok, e_grok) = res_grok;
    let (m_ag, e_ag) = res_ag;

    let mut events = Vec::with_capacity(
        e_claude.len() + e_codex.len() + e_cursor.len() + e_grok.len() + e_ag.len(),
    );
    events.extend(e_claude);
    events.extend(e_codex);
    events.extend(e_cursor);
    events.extend(e_grok);
    events.extend(e_ag);

    aggregate_usage(vec![m_claude, m_codex, m_cursor, m_grok, m_ag], &events, now_ms)
}

#[tauri::command]
pub async fn ai_usage_get_snapshot(force: Option<bool>) -> Result<AiUsageSnapshot, String> {
    let bypass = force.unwrap_or(false);
    if !bypass {
        if let Ok(guard) = cache().lock() {
            if let Some((at, snap)) = guard.as_ref() {
                if at.elapsed() < CACHE_TTL {
                    return Ok(snap.clone());
                }
            }
        }
    }
    let snap = tauri::async_runtime::spawn_blocking(collect_now)
        .await
        .map_err(|e| format!("ai_usage task error: {e}"))?;
    if let Ok(mut guard) = cache().lock() {
        *guard = Some((Instant::now(), snap.clone()));
    }
    Ok(snap)
}

#[cfg(test)]
mod tests {
    use super::aggregate::aggregate_usage;
    use super::antigravity::parse_antigravity_line;
    use super::claude::parse_claude_line;
    use super::model::{estimate_cost_usd, ToolMeta, UsageEvent};

    #[test]
    fn parses_claude_and_antigravity_lines() {
        let cl = r#"{"timestamp":"2026-12-29T06:00:00Z","message":{"id":"m1","model":"claude-sonnet-5-5","usage":{"input_tokens":100,"cache_creation_input_tokens":200,"cache_read_input_tokens":300,"output_tokens":50}}}"#;
        let (id, ev) = parse_claude_line(cl).expect("claude line");
        assert_eq!(id.as_deref(), Some("m1"));
        assert_eq!((ev.input, ev.cache_write, ev.cache_read, ev.output), (100, 200, 300, 50));

        let ag = r#"{"created_at":"2026-12-29T06:10:00Z","model":"gemini-4-neon-high","input_tokens":1000,"cache_read_tokens":500,"output_tokens":200}"#;
        let ev2 = parse_antigravity_line(ag).expect("ag line");
        assert_eq!(ev2.model, "gemini-4-neon-high");
        assert_eq!((ev2.input, ev2.cache_read, ev2.output), (1000, 500, 200));
    }

    #[test]
    fn estimates_pricing_and_aggregates_windows() {
        assert!((estimate_cost_usd("claude-opus-5", 1_000_000, 0, 0, 0) - 15.0).abs() < 0.01);
        assert!((estimate_cost_usd("gemini-4-neon-high", 1_000_000, 0, 0, 0) - 1.25).abs() < 0.01);

        let now = chrono::Utc::now().timestamp_millis();
        let meta = |id: &str, name: &str| ToolMeta {
            id: id.into(), name: name.into(), plan: "Pro".into(), detected: true,
            window_a_label: "5 jam".into(), window_b_label: "Mingguan".into(),
            live_windows: None, quota_source: "Lokal".into(), note: None,
        };
        let events = vec![
            UsageEvent {
                app_id: "claude".into(), app_name: "Claude".into(), model: "claude-sonnet-5".into(),
                ts_ms: now - 10_000, input: 1000, cache_write: 500, cache_read: 2000, output: 100,
                exact_cost_usd: None,
            },
            UsageEvent {
                app_id: "claude".into(), app_name: "Claude".into(), model: "claude-sonnet-5".into(),
                ts_ms: now - 2 * 86_400_000, input: 400, cache_write: 0, cache_read: 0, output: 100,
                exact_cost_usd: Some(0.5),
            },
        ];
        let snap = aggregate_usage(vec![meta("claude", "Claude")], &events, now);
        assert_eq!(snap.cards[0].today_tokens, 3600);
        assert_eq!(snap.cards[0].week_tokens, 4100);
        assert_eq!(snap.cards[0].windows[0].tokens, 3600);
        assert!(!snap.cards[0].windows[0].is_live_quota);
        assert_eq!(snap.week_rows.len(), 1);
        assert_eq!(snap.daily_rows.len(), 2);
    }
}
