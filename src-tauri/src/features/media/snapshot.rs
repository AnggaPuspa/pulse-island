use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaSnapshot {
    pub title: String,
    pub artist: String,
    pub cover_data_url: Option<String>,
    pub playing: bool,
    pub position_ms: u64,
    pub duration_ms: u64,
    pub has_session: bool,
}

impl MediaSnapshot {
    pub fn empty() -> Self {
        Self {
            title: String::new(),
            artist: String::new(),
            cover_data_url: None,
            playing: false,
            position_ms: 0,
            duration_ms: 0,
            has_session: false,
        }
    }
}
