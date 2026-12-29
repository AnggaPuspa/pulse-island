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
            sessions.retain(|item| item.key != key);
            return;
        }
        if let Some(existing) = sessions.iter_mut().find(|item| item.key == key) {
            existing.status = event.status;
            existing.summary = event.summary;
            existing.project = event.project;
            existing.updated_at_ms = now;
            existing.pending = pending;
            return;
        }
        sessions.insert(
            0,
            AgentSession {
                key,
                agent: event.agent,
                session_id: event.session_id,
                project: event.project,
                status: event.status,
                summary: event.summary,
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

pub fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis() as i64)
        .unwrap_or(0)
}
