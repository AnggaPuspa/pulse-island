use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::sync::{mpsc, Mutex};
use std::time::Duration;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PendingOption {
    pub key: String,
    pub label: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PendingRequest {
    pub id: String,
    pub kind: String, // "approval" | "question"
    pub tool_name: String,
    pub detail: String,
    pub options: Vec<PendingOption>,
    pub mode: String, // "answer" | "notify"
    pub expires_at: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub questions: Option<Value>,
}

#[derive(Debug, Clone)]
pub struct PendingAnswer {
    pub key: String,
    pub answers: Option<Value>,
}

struct WaitingEntry {
    session_key: String,
    event_name: String,
    tool: String,
    permission_suggestions: Option<Value>,
    sender: mpsc::Sender<Option<PendingAnswer>>,
    public: PendingRequest,
}

pub struct PendingBroker {
    entries: Mutex<HashMap<String, WaitingEntry>>,
}

impl PendingBroker {
    pub fn new() -> Self {
        Self {
            entries: Mutex::new(HashMap::new()),
        }
    }

    pub fn register(
        &self,
        session_key: String,
        tool: String,
        event_name: String,
        public: PendingRequest,
        permission_suggestions: Option<Value>,
    ) -> mpsc::Receiver<Option<PendingAnswer>> {
        let (tx, rx) = mpsc::channel();
        let id = public.id.clone();
        if let Ok(mut map) = self.entries.lock() {
            map.insert(
                id,
                WaitingEntry {
                    session_key,
                    event_name,
                    tool,
                    permission_suggestions,
                    sender: tx,
                    public,
                },
            );
        }
        rx
    }

    pub fn take_metadata(&self, request_id: &str) -> Option<(String, String, String, Option<Value>)> {
        let map = self.entries.lock().ok()?;
        let entry = map.get(request_id)?;
        Some((
            entry.tool.clone(),
            entry.event_name.clone(),
            entry.session_key.clone(),
            entry.permission_suggestions.clone(),
        ))
    }

    pub fn resolve(&self, request_id: &str, answer: Option<PendingAnswer>) -> Option<String> {
        let entry = self.entries.lock().ok()?.remove(request_id)?;
        let _ = entry.sender.send(answer);
        Some(entry.session_key)
    }

    pub fn cancel_for_session(&self, session_key: &str) -> usize {
        let Ok(mut map) = self.entries.lock() else {
            return 0;
        };
        let ids: Vec<String> = map
            .iter()
            .filter(|(_, e)| e.session_key == session_key)
            .map(|(id, _)| id.clone())
            .collect();
        let count = ids.len();
        for id in ids {
            if let Some(entry) = map.remove(&id) {
                let _ = entry.sender.send(None);
            }
        }
        count
    }

    pub fn cancel_all(&self) {
        if let Ok(mut map) = self.entries.lock() {
            for (_, entry) in map.drain() {
                let _ = entry.sender.send(None);
            }
        }
    }

    pub fn remove_silent(&self, request_id: &str) {
        if let Ok(mut map) = self.entries.lock() {
            map.remove(request_id);
        }
    }

    pub fn wait_with_timeout(
        &self,
        request_id: &str,
        rx: mpsc::Receiver<Option<PendingAnswer>>,
        timeout: Duration,
    ) -> Option<PendingAnswer> {
        let res = rx.recv_timeout(timeout).ok().flatten();
        self.remove_silent(request_id);
        res
    }

    pub fn request_for_session(&self, session_key: &str) -> Option<PendingRequest> {
        let map = self.entries.lock().ok()?;
        map.values()
            .find(|e| e.session_key == session_key)
            .map(|e| e.public.clone())
    }
}
