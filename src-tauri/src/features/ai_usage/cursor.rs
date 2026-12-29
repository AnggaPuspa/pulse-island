use super::cursor_api;
use super::model::{ToolMeta, UsageEvent};
use rusqlite::{Connection, OpenFlags};
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::time::Duration;

pub fn collect(now_ms: i64) -> (ToolMeta, Vec<UsageEvent>) {
    let db_path = cursor_state_db();
    let home_dir = std::env::var_os("USERPROFILE").map(|h| PathBuf::from(h).join(".cursor"));
    let detected = db_path.as_ref().map(|p| p.exists()).unwrap_or(false)
        || home_dir.as_ref().map(|p| p.exists()).unwrap_or(false);
    let mut plan = String::from("Lokal");
    let mut events = Vec::new();
    let mut live_windows = None;
    let mut quota_source = String::from("Lokal");
    let cutoff_ms = now_ms - 31 * 86_400_000;

    if let Some(ref db) = db_path {
        if db.exists() {
            let (db_plan, access_token) = read_plan_and_token(db);
            if let Some(p) = db_plan {
                plan = p;
            }
            if let Some(tok) = access_token {
                if let Some(online) = cursor_api::fetch_live(&tok, now_ms) {
                    if let Some(p) = online.plan {
                        plan = p;
                    }
                    if !online.windows.is_empty() {
                        live_windows = Some(online.windows);
                        quota_source = "Live".into();
                    }
                    events = online.events;
                }
            }
            if events.is_empty() {
                read_local_composers(db, cutoff_ms, &mut events);
            }
        }
    }

    let note = if detected && live_windows.is_none() && events.is_empty() {
        Some("Data token per-turn lokal terbatas".into())
    } else {
        None
    };

    let meta = ToolMeta {
        id: "cursor".into(),
        name: "Cursor".into(),
        plan,
        detected,
        window_a_label: "Model Cursor".into(),
        window_b_label: "Model lain".into(),
        live_windows,
        quota_source,
        note,
    };
    (meta, events)
}

fn cursor_state_db() -> Option<PathBuf> {
    std::env::var_os("APPDATA")
        .map(|a| PathBuf::from(a).join("Cursor").join("User").join("globalStorage").join("state.vscdb"))
}

fn open_ro(path: &Path) -> Option<Connection> {
    let flags = OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX;
    let con = Connection::open_with_flags(path, flags).ok()?;
    let _ = con.busy_timeout(Duration::from_millis(150));
    Some(con)
}

fn read_plan_and_token(path: &Path) -> (Option<String>, Option<String>) {
    let Some(con) = open_ro(path) else { return (None, None) };
    let plan = con
        .query_row(
            "SELECT value FROM ItemTable WHERE key = 'cursorAuth/stripeMembershipType'",
            [],
            |r| r.get::<_, String>(0),
        )
        .ok()
        .map(|raw| map_cursor_plan(&raw));
    let token = con
        .query_row(
            "SELECT value FROM ItemTable WHERE key = 'cursorAuth/accessToken'",
            [],
            |r| r.get::<_, String>(0),
        )
        .ok()
        .filter(|s| !s.trim().is_empty());
    (plan, token)
}

fn read_local_composers(path: &Path, cutoff_ms: i64, out: &mut Vec<UsageEvent>) {
    let Some(con) = open_ro(path) else { return };
    let Ok(mut stmt) = con.prepare(
        "SELECT composerId, COALESCE(lastUpdatedAt, recency, createdAt) AS ts \
         FROM composerHeaders \
         WHERE COALESCE(lastUpdatedAt, recency, createdAt) >= ?1 \
         ORDER BY ts DESC LIMIT 60",
    ) else { return };
    let Ok(rows) = stmt.query_map([cutoff_ms], |r| {
        Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?))
    }) else { return };
    let Ok(mut data_stmt) = con.prepare("SELECT value FROM cursorDiskKV WHERE key = ?1") else {
        return;
    };
    for (cid, ts_ms) in rows.flatten() {
        if cid.starts_with("draft-") { continue; }
        let Ok(raw) = data_stmt.query_row([format!("composerData:{cid}")], |r| r.get::<_, String>(0)) else {
            continue;
        };
        parse_composer_usage(&raw, ts_ms, out);
    }
}

fn map_cursor_plan(raw: &str) -> String {
    match raw.trim().to_ascii_lowercase().as_str() {
        "premium" | "pro" => "Pro".into(),
        "pro_plus" => "Pro+".into(),
        "ultra" => "Ultra".into(),
        "enterprise" | "business" => "Team".into(),
        "free" => "Free".into(),
        _ => "Lokal".into(),
    }
}

fn parse_composer_usage(raw: &str, fallback_ts_ms: i64, out: &mut Vec<UsageEvent>) {
    let Ok(val) = serde_json::from_str::<Value>(raw) else { return };
    let ts_ms = val
        .get("lastUpdatedAt")
        .or_else(|| val.get("createdAt"))
        .and_then(|v| v.as_i64())
        .unwrap_or(fallback_ts_ms);
    let default_model = val
        .pointer("/modelConfig/modelName")
        .and_then(|v| v.as_str())
        .filter(|s| !s.is_empty())
        .unwrap_or("auto")
        .to_string();
    if let Some(map) = val.get("usageData").and_then(|v| v.as_object()) {
        for (model_key, entry) in map {
            let input = entry.get("inputTokens").and_then(|v| v.as_u64()).unwrap_or(0);
            let output = entry.get("outputTokens").and_then(|v| v.as_u64()).unwrap_or(0);
            let cache_read = entry.get("cacheReadTokens").and_then(|v| v.as_u64()).unwrap_or(0);
            let cache_write = entry.get("cacheWriteTokens").and_then(|v| v.as_u64()).unwrap_or(0);
            if input + output + cache_read + cache_write == 0 { continue; }
            out.push(UsageEvent {
                app_id: "cursor".into(),
                app_name: "Cursor".into(),
                model: if model_key.is_empty() { default_model.clone() } else { model_key.clone() },
                ts_ms,
                input,
                cache_write,
                cache_read,
                output,
                exact_cost_usd: None,
            });
        }
    }
}
