use super::event_reader::AgentEvent;
use super::pending::PendingRequest;
use serde::Serialize;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

const STALE_MS: i64 = 30 * 60 * 1000;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentSession {
    pub key: String,
    pub agent: String,
    pub session_id: String,
    pub project: String,
    pub status: String,
    pub summary: String,
    pub started_at_ms: i64,
    pub updated_at_ms: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pending: Option<PendingRequest>,
}

pub struct SessionStore {
    inner: Mutex<Vec<AgentSession>>,
}

impl SessionStore {
    pub fn new() -> Self {
        Self {
            inner: Mutex::new(Vec::new()),
        }
    }

    pub fn apply(&self, event: AgentEvent) {
        self.apply_with_pending(event, None);
    }

    pub fn apply_with_pending(&self, event: AgentEvent, pending: Option<PendingRequest>) {
        let now = now_ms();
        let key = format!("{}:{}", event.agent, event.session_id);
        let mut sessions = self.inner.lock().expect("session store");
        if event.status == "closed" {
            sessions.retain(|item| {
                item.key != key && !is_shared_compat_session(item, &event.agent, &event.session_id)
            });
            return;
        }
        let existing_idx = sessions
            .iter()
            .position(|item| item.key == key)
            .or_else(|| {
                sessions
                    .iter()
                    .position(|item| is_shared_compat_session(item, &event.agent, &event.session_id))
            });
        if let Some(idx) = existing_idx {
            let existing = &mut sessions[idx];
            if is_shared_compat_session(existing, &event.agent, &event.session_id) {
                let primary = if existing.agent == "grok" || event.agent == "grok" { "grok" } else { "cursor" };
                existing.agent = primary.into();
                existing.key = format!("{primary}:{}", event.session_id);
            }
            existing.status = event.status;
            if !event.summary.is_empty() {
                existing.summary = event.summary;
            } else if existing.status == "working" && is_non_work_summary(&existing.summary) {
                existing.summary = "Berpikir...".into();
            }
            existing.project = event.project;
            existing.updated_at_ms = now;
            existing.pending = pending;
            return;
        }
        let summary = if event.summary.is_empty() && event.status == "working" {
            "Berpikir...".into()
        } else {
            event.summary
        };
        sessions.insert(
            0,
            AgentSession {
                key,
                agent: event.agent,
                session_id: event.session_id,
                project: event.project,
                status: event.status,
                summary,
                started_at_ms: now,
                updated_at_ms: now,
                pending,
            },
        );
        sessions.truncate(24);
    }

    pub fn clear_pending(&self, session_key: &str, next_status: &str) {
        let mut sessions = self.inner.lock().expect("session store");
        if let Some(existing) = sessions.iter_mut().find(|item| item.key == session_key) {
            existing.pending = None;
            if matches!(existing.status.as_str(), "approval" | "question") {
                existing.status = next_status.into();
            }
            existing.updated_at_ms = now_ms();
        }
    }

    pub fn snapshot(&self) -> Vec<AgentSession> {
        let now = now_ms();
        let mut sessions = self.inner.lock().expect("session store");
        for session in sessions.iter_mut() {
            let active = matches!(session.status.as_str(), "running" | "working");
            if active && now - session.updated_at_ms > STALE_MS {
                session.status = "inactive".into();
                session.summary = "Tidak ada kabar dari agent.".into();
            }
        }
        sessions.clone()
    }
}

fn is_non_work_summary(summary: &str) -> bool {
    matches!(
        summary.trim(),
        "" | "Selesai" | "Sesi dimulai" | "Dihentikan" | "Terjadi error" | "Tidak ada kabar dari agent."
    )
}

fn is_shared_compat_session(existing: &AgentSession, incoming_agent: &str, session_id: &str) -> bool {
    if session_id == "unknown-session" || existing.session_id != session_id {
        return false;
    }
    matches!(
        (existing.agent.as_str(), incoming_agent),
        ("cursor", "claude-code") | ("claude-code", "cursor") | ("grok", "claude-code") | ("claude-code", "grok")
    )
}

pub fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis() as i64)
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::SessionStore;
    use crate::features::agent_activity::event_reader::AgentEvent;

    fn ev(agent: &str, sid: &str, status: &str) -> AgentEvent {
        AgentEvent {
            agent: agent.into(),
            session_id: sid.into(),
            project: "Calorify".into(),
            status: status.into(),
            summary: "git status".into(),
        }
    }

    #[test]
    fn merges_shared_session_between_cursor_and_claude_code() {
        let store = SessionStore::new();
        store.apply(ev("claude-code", "shared-1", "working"));
        store.apply(ev("cursor", "shared-1", "working"));
        let snap = store.snapshot();
        assert_eq!(snap.len(), 1);
        assert_eq!(snap[0].agent, "cursor");
        assert_eq!(snap[0].key, "cursor:shared-1");

        store.apply(ev("claude-code", "shared-1", "closed"));
        assert!(store.snapshot().is_empty());
    }

    #[test]
    fn keeps_distinct_sessions_separate() {
        let store = SessionStore::new();
        store.apply(ev("claude-code", "cc-10", "working"));
        store.apply(ev("cursor", "cur-20", "working"));
        assert_eq!(store.snapshot().len(), 2);
    }

    #[test]
    fn keeps_tool_summary_across_followup_preinvocation() {
        let store = SessionStore::new();
        store.apply(AgentEvent { agent: "antigravity".into(), session_id: "agy-1".into(), project: "pulse-island".into(), status: "working".into(), summary: "Membaca UsageDetailTable.tsx".into() });
        store.apply(AgentEvent { agent: "antigravity".into(), session_id: "agy-1".into(), project: "pulse-island".into(), status: "working".into(), summary: String::new() });
        assert_eq!(store.snapshot()[0].summary, "Membaca UsageDetailTable.tsx");

        store.apply(AgentEvent { agent: "antigravity".into(), session_id: "agy-1".into(), project: "pulse-island".into(), status: "done".into(), summary: "Selesai".into() });
        store.apply(AgentEvent { agent: "antigravity".into(), session_id: "agy-1".into(), project: "pulse-island".into(), status: "working".into(), summary: String::new() });
        assert_eq!(store.snapshot()[0].summary, "Berpikir...");
    }
}
