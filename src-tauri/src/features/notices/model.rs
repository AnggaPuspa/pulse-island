use serde::{Deserialize, Serialize};

fn default_notice_kind() -> String {
    "general".into()
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct NoticeItem {
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub windows_id: Option<u32>,
    pub app_id: String,
    pub app_name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon_png: Option<String>,
    pub title: String,
    pub body: String,
    pub received_at: i64,
    pub read: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub otp: Option<String>,
    pub source: String,
    #[serde(default = "default_notice_kind")]
    pub kind: String,
    #[serde(default)]
    pub missed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct NoticeAccessInfo {
    pub status: String, // "allowed" | "denied" | "unspecified" | "unavailable"
    pub live_push: bool,
    pub mode: String, // "push" | "on-open"
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

impl Default for NoticeAccessInfo {
    fn default() -> Self {
        Self {
            status: "unspecified".into(),
            live_push: false,
            mode: "on-open".into(),
            reason: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NoticesSnapshot {
    pub items: Vec<NoticeItem>,
    pub unread_count: usize,
    pub access: NoticeAccessInfo,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NoticeEvent {
    Delivered(u32),
    Cleared(u32),
}

pub fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}
