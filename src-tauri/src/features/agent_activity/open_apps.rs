use super::session_store::{now_ms, AgentSession, SessionStore};
use std::collections::{HashMap, HashSet};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};
use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System};

const CACHE_TTL: Duration = Duration::from_secs(5);

struct OpenAppsCache {
    last_scan: Option<Instant>,
    first_seen: HashMap<&'static str, i64>,
    open_order: Vec<&'static str>,
}

fn cache() -> &'static Mutex<OpenAppsCache> {
    static CACHE: OnceLock<Mutex<OpenAppsCache>> = OnceLock::new();
    CACHE.get_or_init(|| {
        Mutex::new(OpenAppsCache {
            last_scan: None,
            first_seen: HashMap::new(),
            open_order: Vec::new(),
        })
    })
}

pub fn match_open_ai_process(name: &str) -> Option<&'static str> {
    let lower = name.trim().to_ascii_lowercase();
    let stem = lower.strip_suffix(".exe").unwrap_or(&lower);
    match stem {
        "antigravity" | "agy" => Some("antigravity"),
        "grok" | "grok bot" | "grok build" => Some("grok"),
        "cursor" => Some("cursor"),
        "kiro" => Some("kiro"),
        "claude" | "claude code" => Some("claude-code"),
        "codex" => Some("codex"),
        _ => None,
    }
}

pub fn merge_open_apps(
    mut sessions: Vec<AgentSession>,
    open_tools: &[(&'static str, i64)],
    now: i64,
) -> Vec<AgentSession> {
    for (agent, started_at_ms) in open_tools {
        if sessions.iter().any(|s| s.agent == *agent) {
            continue;
        }
        sessions.push(AgentSession {
            key: format!("open-app:{agent}"),
            agent: (*agent).into(),
            session_id: format!("open-app-{agent}"),
            project: "Aplikasi terbuka".into(),
            status: "idle".into(),
            summary: "Terdeteksi berjalan — menunggu aktivitas".into(),
            started_at_ms: *started_at_ms,
            updated_at_ms: now,
            pending: None,
        });
    }
    sessions
}

pub fn snapshot_with_open_apps(store: &SessionStore) -> Vec<AgentSession> {
    let sessions = store.snapshot();
    let now = now_ms();
    let open = detect_open_ai_apps(now);
    merge_open_apps(sessions, &open, now)
}

fn detect_open_ai_apps(now: i64) -> Vec<(&'static str, i64)> {
    let Ok(mut guard) = cache().lock() else {
        return Vec::new();
    };
    let fresh = guard
        .last_scan
        .map(|t| t.elapsed() < CACHE_TTL)
        .unwrap_or(false);
    if !fresh {
        let found = scan_running_ai_tools();
        guard.first_seen.retain(|k, _| found.contains(k));
        let mut order: Vec<&'static str> = found.into_iter().collect();
        order.sort_unstable();
        for tool in &order {
            guard.first_seen.entry(*tool).or_insert(now);
        }
        guard.open_order = order;
        guard.last_scan = Some(Instant::now());
    }
    guard
        .open_order
        .iter()
        .map(|t| (*t, *guard.first_seen.get(t).unwrap_or(&now)))
        .collect()
}

fn scan_running_ai_tools() -> HashSet<&'static str> {
    let mut sys = System::new();
    sys.refresh_processes_specifics(ProcessesToUpdate::All, true, ProcessRefreshKind::nothing());
    let mut found = HashSet::new();
    for proc_info in sys.processes().values() {
        let name = proc_info.name().to_string_lossy();
        if let Some(tool) = match_open_ai_process(&name) {
            found.insert(tool);
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::{match_open_ai_process, merge_open_apps};
    use crate::features::agent_activity::session_store::AgentSession;

    #[test]
    fn matches_known_ai_apps_and_ignores_others() {
        assert_eq!(match_open_ai_process("Antigravity.exe"), Some("antigravity"));
        assert_eq!(match_open_ai_process("Grok Bot.exe"), Some("grok"));
        assert_eq!(match_open_ai_process("Cursor.exe"), Some("cursor"));
        assert_eq!(match_open_ai_process("Kiro.exe"), Some("kiro"));
        assert_eq!(match_open_ai_process("claude.exe"), Some("claude-code"));
        assert_eq!(match_open_ai_process("codex.exe"), Some("codex"));
        assert_eq!(match_open_ai_process("pulse-island-hook.exe"), None);
        assert_eq!(match_open_ai_process("brave.exe"), None);
    }

    #[test]
    fn merges_open_apps_without_duplicating_active_hook_sessions() {
        let active = AgentSession {
            key: "antigravity:s1".into(),
            agent: "antigravity".into(),
            session_id: "s1".into(),
            project: "pulse-island".into(),
            status: "working".into(),
            summary: "Membaca file".into(),
            started_at_ms: 100,
            updated_at_ms: 200,
            pending: None,
        };
        let merged = merge_open_apps(vec![active], &[("antigravity", 50), ("grok", 150)], 300);
        assert_eq!(merged.len(), 2);
        assert_eq!(merged[0].status, "working");
        assert_eq!(merged[1].agent, "grok");
        assert_eq!(merged[1].status, "idle");
        assert_eq!(merged[1].started_at_ms, 150);
    }
}
