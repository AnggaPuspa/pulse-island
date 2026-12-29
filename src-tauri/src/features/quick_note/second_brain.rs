use crate::app_error::{AppError, AppResult};
use serde_json::json;
use std::time::Duration;

const CONNECT_TIMEOUT_SECS: u64 = 4;
const REQUEST_TIMEOUT_SECS: u64 = 6;

fn build_http_client() -> AppResult<reqwest::blocking::Client> {
    reqwest::blocking::Client::builder()
        .connect_timeout(Duration::from_secs(CONNECT_TIMEOUT_SECS))
        .timeout(Duration::from_secs(REQUEST_TIMEOUT_SECS))
        .build()
        .map_err(|err| AppError::new(format!("gagal membuat klien HTTP: {err}")))
}

pub fn retain_note(api_url: &str, token: &str, bank_id: &str, content: &str) -> AppResult<()> {
    if api_url.trim().is_empty() {
        return Err(AppError::new("Alamat Second Brain belum diatur."));
    }
    if content.trim().is_empty() || content.chars().count() > 4000 {
        return Err(AppError::new("Catatan harus berisi 1-4000 karakter."));
    }
    let url = format!(
        "{}/v1/default/banks/{}/memories",
        api_url.trim_end_matches('/'),
        urlencoding_bank(bank_id)
    );
    let client = build_http_client()?;
    let response = client
        .post(url)
        .bearer_auth(token)
        .json(&json!({
            "items": [{
                "content": content.trim(),
                "context": "pulse-island",
                "tags": ["pulse-island"],
                "update_mode": "append"
            }],
            "async": true
        }))
        .send()
        .map_err(|err| AppError::new(format!("Second Brain tidak terjangkau: {err}")))?;
    if !response.status().is_success() {
        return Err(AppError::new(format!(
            "Second Brain menolak catatan dengan HTTP {}.",
            response.status().as_u16()
        )));
    }
    Ok(())
}

pub fn list_banks(api_url: &str, token: &str) -> AppResult<Vec<String>> {
    if api_url.trim().is_empty() {
        return Ok(vec!["personal".into()]);
    }
    let url = format!("{}/v1/default/banks?limit=100", api_url.trim_end_matches('/'));
    let client = build_http_client()?;
    let response = client
        .get(url)
        .bearer_auth(token)
        .send()
        .map_err(|err| AppError::new(format!("daftar bank gagal dimuat: {err}")))?;
    if !response.status().is_success() {
        return Err(AppError::new(format!(
            "daftar bank gagal, HTTP {}.",
            response.status().as_u16()
        )));
    }
    let payload: serde_json::Value = response
        .json()
        .map_err(|err| AppError::new(format!("respons bank tidak valid: {err}")))?;
    Ok(read_bank_ids(&payload))
}

fn read_bank_ids(payload: &serde_json::Value) -> Vec<String> {
    payload
        .get("banks")
        .and_then(|value| value.as_array())
        .map(|banks| {
            banks
                .iter()
                .filter_map(|bank| bank.get("bank_id").and_then(|id| id.as_str()).map(str::to_string))
                .collect()
        })
        .unwrap_or_default()
}

fn urlencoding_bank(bank_id: &str) -> String {
    bank_id
        .chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() || ch == '-' || ch == '_' || ch == '.' {
                ch.to_string()
            } else {
                format!("%{:02X}", ch as u8)
            }
        })
        .collect()
}
