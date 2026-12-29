use serde::{Deserialize, Serialize};
use std::sync::Mutex;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClipboardItem {
    pub id: String,
    pub kind: String,
    pub preview: String,
    pub payload: String,
    pub created_at_ms: i64,
}

pub struct ClipboardStore {
    inner: Mutex<Vec<ClipboardItem>>,
    paused: Mutex<bool>,
}

impl ClipboardStore {
    pub fn new() -> Self {
        Self {
            inner: Mutex::new(Vec::new()),
            paused: Mutex::new(false),
        }
    }

    pub fn items(&self) -> Vec<ClipboardItem> {
        self.inner.lock().expect("clipboard").clone()
    }

    pub fn set_paused(&self, paused: bool) {
        *self.paused.lock().expect("clipboard pause") = paused;
    }

    pub fn is_paused(&self) -> bool {
        *self.paused.lock().expect("clipboard pause")
    }

    pub fn push(&self, item: ClipboardItem) -> bool {
        if self.is_paused() {
            return false;
        }
        let mut items = self.inner.lock().expect("clipboard");
        if items.first().map(|current| current.payload.as_str()) == Some(item.payload.as_str()) {
            return false;
        }
        items.insert(0, item);
        items.truncate(80);
        true
    }

    pub fn remove(&self, id: &str) {
        self.inner.lock().expect("clipboard").retain(|item| item.id != id);
    }

    pub fn clear(&self) {
        self.inner.lock().expect("clipboard").clear();
    }
}
