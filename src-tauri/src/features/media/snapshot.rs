use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaSnapshot {
    pub title: String,
    pub artist: String,
    pub source_app: String,
    pub cover_data_url: Option<String>,
    pub playing: bool,
    pub position_ms: u64,
    pub duration_ms: u64,
    pub playback_rate: f64,
    pub position_updated_at_ms: i64,
    pub has_session: bool,
}

impl MediaSnapshot {
    pub fn empty() -> Self {
        Self {
            title: String::new(),
            artist: String::new(),
            source_app: String::new(),
            cover_data_url: None,
            playing: false,
            position_ms: 0,
            duration_ms: 0,
            playback_rate: 1.0,
            position_updated_at_ms: 0,
            has_session: false,
        }
    }
}
