use serde::Serialize;
use std::time::Duration;

const PROBE_CONNECT_TIMEOUT_SECS: u64 = 4;
const PROBE_REQUEST_TIMEOUT_SECS: u64 = 4;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ServiceStatus {
    pub id: String,
    pub label: String,
    pub health: String,
}

pub fn check_services(second_brain: &str, drive: &str, reminder: &str) -> Vec<ServiceStatus> {
    vec![
        probe("second-brain", "Second Brain", second_brain),
        probe("drive", "Drive", drive),
        probe("reminder", "Bot pengingat", reminder),
    ]
}

fn probe(id: &str, label: &str, url: &str) -> ServiceStatus {
    if url.trim().is_empty() {
        return ServiceStatus {
            id: id.into(),
            label: label.into(),
            health: "unknown".into(),
        };
    }
    let health = match reqwest::blocking::Client::builder()
        .connect_timeout(Duration::from_secs(PROBE_CONNECT_TIMEOUT_SECS))
        .timeout(Duration::from_secs(PROBE_REQUEST_TIMEOUT_SECS))
        .build()
        .ok()
        .and_then(|client| client.get(url).send().ok())
    {
        Some(response) if response.status().is_success() => "ok",
        _ => "down",
    };
    ServiceStatus {
        id: id.into(),
        label: label.into(),
        health: health.into(),
    }
}
