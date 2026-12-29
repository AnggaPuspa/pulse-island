use crate::app_error::{AppError, AppResult};
use serde::{Deserialize, Serialize};
use std::fs;
use std::time::Duration;
use tauri::{AppHandle, Manager};

const CONNECT_TIMEOUT_SECS: u64 = 4;
const REQUEST_TIMEOUT_SECS: u64 = 6;

fn build_http_client() -> AppResult<reqwest::blocking::Client> {
    reqwest::blocking::Client::builder()
        .connect_timeout(Duration::from_secs(CONNECT_TIMEOUT_SECS))
        .timeout(Duration::from_secs(REQUEST_TIMEOUT_SECS))
        .build()
        .map_err(|err| AppError::new(err.to_string()))
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoutineItem {
    pub id: String,
    pub title: String,
    pub kind: String,
    pub done: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoutineSnapshot {
    pub items: Vec<RoutineItem>,
    pub offline: bool,
}

pub fn load_routines(app: &AppHandle, api_url: &str, token: &str) -> RoutineSnapshot {
    match fetch_routines(api_url, token) {
        Ok(items) => {
            let _ = save_cache(app, &items);
            RoutineSnapshot { items, offline: false }
        }
        Err(_) => RoutineSnapshot {
            items: load_cache(app),
            offline: true,
        },
    }
}

pub fn complete_item(api_url: &str, token: &str, item: &RoutineItem) -> AppResult<()> {
    post_action(api_url, token, item, "complete")
}

pub fn snooze_item(api_url: &str, token: &str, item: &RoutineItem) -> AppResult<()> {
    post_action(api_url, token, item, "snooze")
}

fn fetch_routines(api_url: &str, token: &str) -> AppResult<Vec<RoutineItem>> {
    if api_url.trim().is_empty() {
        return Err(AppError::new("URL API pengingat belum diatur"));
    }
    let client = build_http_client()?;
    let mut items = get_list(&client, api_url, token, "/routines/today", "routine")?;
    items.extend(get_list(&client, api_url, token, "/todos", "todo")?);
    Ok(items)
}

fn get_list(
    client: &reqwest::blocking::Client,
    api_url: &str,
    token: &str,
    path: &str,
    kind: &str,
) -> AppResult<Vec<RoutineItem>> {
    let url = format!("{}{path}", api_url.trim_end_matches('/'));
    let response = client
        .get(url)
        .bearer_auth(token)
        .send()
        .map_err(|err| AppError::new(err.to_string()))?;
    if !response.status().is_success() {
        return Err(AppError::new(format!("HTTP {}", response.status().as_u16())));
    }
    let payload: serde_json::Value = response.json().map_err(|err| AppError::new(err.to_string()))?;
    Ok(parse_items(&payload, kind))
}

fn parse_items(payload: &serde_json::Value, kind: &str) -> Vec<RoutineItem> {
    let rows = payload
        .get("items")
        .and_then(|value| value.as_array())
        .cloned()
        .or_else(|| payload.as_array().cloned())
        .unwrap_or_default();
    rows.iter()
        .filter_map(|row| {
            Some(RoutineItem {
                id: row.get("id")?.to_string().trim_matches('"').to_string(),
                title: row.get("title").or_else(|| row.get("name"))?.as_str()?.to_string(),
                kind: kind.into(),
                done: row.get("done").and_then(|value| value.as_bool()).unwrap_or(false),
            })
        })
        .collect()
}

fn post_action(api_url: &str, token: &str, item: &RoutineItem, action: &str) -> AppResult<()> {
    if api_url.trim().is_empty() {
        return Err(AppError::new("URL API pengingat belum diatur"));
    }
    let collection = if item.kind == "todo" { "todos" } else { "routines" };
    let url = format!(
        "{}/{}/{}/{}",
        api_url.trim_end_matches('/'),
        collection,
        item.id,
        action
    );
    let response = build_http_client()?
        .post(url)
        .bearer_auth(token)
        .send()
        .map_err(|err| AppError::new(err.to_string()))?;
    if response.status().is_success() {
        Ok(())
    } else {
        Err(AppError::new(format!("HTTP {}", response.status().as_u16())))
    }
}

fn cache_path(app: &AppHandle) -> AppResult<std::path::PathBuf> {
    let dir = app.path().app_data_dir().map_err(|err| AppError::new(err.to_string()))?;
    fs::create_dir_all(&dir).map_err(|err| AppError::new(err.to_string()))?;
    Ok(dir.join("routines-cache.json"))
}

fn save_cache(app: &AppHandle, items: &[RoutineItem]) -> AppResult<()> {
    let raw = serde_json::to_string(items).map_err(|err| AppError::new(err.to_string()))?;
    fs::write(cache_path(app)?, raw).map_err(|err| AppError::new(err.to_string()))
}

fn load_cache(app: &AppHandle) -> Vec<RoutineItem> {
    cache_path(app)
        .ok()
        .and_then(|path| fs::read_to_string(path).ok())
        .and_then(|raw| serde_json::from_str(&raw).ok())
        .unwrap_or_default()
}
