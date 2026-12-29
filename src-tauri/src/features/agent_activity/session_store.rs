use super::event_reader::AgentEvent;
use serde::Serialize;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

const STALE_MS: i64 = 8 * 60 * 1000;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentSession {
    pub agent: String,
    pub session_id: String,
    pub project: String,
    pub status: String,
    pub summary: String,
    pub started_at_ms: i64,
    pub updated_at_ms: i64,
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
        let now = now_ms();
        let mut sessions = self.inner.lock().expect("session store");
        if let Some(existing) = sessions.iter_mut().find(|item| item.session_id == event.session_id) {
            existing.status = event.status;
            existing.summary = event.summary;
            existing.project = event.project;
            existing.updated_at_ms = now;
            return;
        }
        sessions.insert(
            0,
            AgentSession {
                agent: event.agent,
                session_id: event.session_id,
                project: event.project,
                status: event.status,
                summary: event.summary,
                started_at_ms: now,
                updated_at_ms: now,
            },
        );
        sessions.truncate(20);
    }

    pub fn snapshot(&self) -> Vec<AgentSession> {
        let now = now_ms();
        let mut sessions = self.inner.lock().expect("session store");
        for session in sessions.iter_mut() {
            if session.status == "running" && now - session.updated_at_ms > STALE_MS {
                session.status = "inactive".into();
                session.summary = "Tidak ada kabar dari agent.".into();
            }
        }
        sessions.clone()
    }
}

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis() as i64)
        .unwrap_or(0)
}
