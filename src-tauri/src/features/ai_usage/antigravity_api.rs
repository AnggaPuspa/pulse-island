// Live quota collector using the official Antigravity CLI (`agy usage --json`).

use super::model::{format_reset_label, parse_rfc3339_ms, QuotaWindow};
use serde_json::Value;
use std::path::PathBuf;
use std::process::Command;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

pub fn fetch_live(now_ms: i64) -> Vec<QuotaWindow> {
    for bin in candidate_binaries() {
        let mut cmd = Command::new(&bin);
        cmd.args(["usage", "--json"]);
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(CREATE_NO_WINDOW);
        }
        let Ok(output) = cmd.output() else { continue };
        if !output.status.success() {
            continue;
        }
        let stdout = String::from_utf8_lossy(&output.stdout);
        let parsed = parse_agy_usage_json(&stdout, now_ms);
        if !parsed.is_empty() {
            return parsed;
        }
    }
    Vec::new()
}

fn candidate_binaries() -> Vec<String> {
    let mut out = Vec::new();
    let push_if_exists = |list: &mut Vec<String>, path: PathBuf| {
        if path.exists() {
            list.push(path.to_string_lossy().to_string());
        }
    };
    if let Some(local) = std::env::var_os("LOCALAPPDATA").map(PathBuf::from) {
        push_if_exists(&mut out, local.join("agy").join("bin").join("agy.exe"));
    }
    if let Some(home) = std::env::var_os("USERPROFILE").map(PathBuf::from) {
        push_if_exists(&mut out, home.join(".local").join("bin").join("agy.exe"));
        push_if_exists(&mut out, home.join(".antigravity").join("bin").join("agy.exe"));
    }
    out.push("agy".into());
    out
}

pub fn parse_agy_usage_json(stdout: &str, now_ms: i64) -> Vec<QuotaWindow> {
    let Ok(val) = serde_json::from_str::<Value>(stdout.trim()) else {
        return Vec::new();
    };
    let Some(groups) = val.pointer("/command/data/groups").and_then(Value::as_array) else {
        return Vec::new();
    };
    let mut keyed: Vec<(u8, QuotaWindow)> = Vec::new();
    for group in groups {
        let gname = group.get("name").and_then(Value::as_str).unwrap_or("");
        let Some(buckets) = group.get("buckets").and_then(Value::as_array) else { continue };
        for bucket in buckets {
            let id = bucket.get("id").and_then(Value::as_str).unwrap_or("");
            let window_kind = bucket.get("window").and_then(Value::as_str).unwrap_or("");
            let Some((order, label, always_show)) = map_bucket(id, gname, window_kind) else {
                continue;
            };
            let Some(remaining) = bucket.get("remaining_fraction").and_then(Value::as_f64) else {
                continue;
            };
            let used_pct = ((1.0 - remaining) * 100.0).clamp(0.0, 100.0).round();
            if !always_show && used_pct <= 0.0 {
                continue;
            }
            let reset_label = bucket
                .get("reset_time")
                .and_then(Value::as_str)
                .filter(|s| !s.trim().is_empty())
                .and_then(parse_rfc3339_ms)
                .map(|ms| format_reset_label(ms, now_ms))
                .unwrap_or_else(|| "—".into());
            keyed.push((
                order,
                QuotaWindow {
                    label: label.into(),
                    used_pct,
                    tokens: 0,
                    reset_label,
                    is_live_quota: true,
                },
            ));
        }
    }
    keyed.sort_by_key(|(order, _)| *order);
    keyed.into_iter().map(|(_, w)| w).collect()
}

fn map_bucket(id: &str, group_name: &str, window_kind: &str) -> Option<(u8, &'static str, bool)> {
    match id {
        "gemini-5h" => Some((0, "Gemini 5 jam", true)),
        "gemini-weekly" => Some((1, "Gemini mingguan", true)),
        "3p-5h" => Some((2, "Claude/GPT 5 jam", false)),
        "3p-weekly" => Some((3, "Claude/GPT mingguan", false)),
        _ => {
            let g = group_name.to_ascii_lowercase();
            if g.contains("gemini") && window_kind == "5h" {
                Some((0, "Gemini 5 jam", true))
            } else if g.contains("gemini") && window_kind == "weekly" {
                Some((1, "Gemini mingguan", true))
            } else if (g.contains("claude") || g.contains("gpt")) && window_kind == "5h" {
                Some((2, "Claude/GPT 5 jam", false))
            } else if (g.contains("claude") || g.contains("gpt")) && window_kind == "weekly" {
                Some((3, "Claude/GPT mingguan", false))
            } else {
                None
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::parse_agy_usage_json;

    #[test]
    fn parses_agy_usage_json_with_real_reset_timestamps() {
        let now = chrono::DateTime::parse_from_rfc3339("2026-12-29T16:00:00Z")
            .unwrap()
            .timestamp_millis();
        let sample = r#"{
            "status": "SUCCESS",
            "command": {
                "name": "usage",
                "data": {
                    "groups": [
                        {
                            "name": "Gemini Models",
                            "buckets": [
                                { "id": "gemini-weekly", "window": "weekly", "remaining_fraction": 0.5023, "reset_time": "2027-01-05T01:19:51Z" },
                                { "id": "gemini-5h", "window": "5h", "remaining_fraction": 0.6053, "reset_time": "2026-12-29T16:19:51Z" }
                            ]
                        },
                        {
                            "name": "Claude and GPT models",
                            "buckets": [
                                { "id": "3p-weekly", "window": "weekly", "remaining_fraction": 1 },
                                { "id": "3p-5h", "window": "5h", "remaining_fraction": 0.8, "reset_time": "2026-12-29T19:00:00Z" }
                            ]
                        }
                    ]
                }
            }
        }"#;
        let wins = parse_agy_usage_json(sample, now);
        assert_eq!(wins.len(), 3);
        assert_eq!(wins[0].label, "Gemini 5 jam");
        assert_eq!(wins[0].used_pct, 39.0);
        assert!(wins[0].is_live_quota);
        assert!(wins[0].reset_label.starts_with("Reset "));
        assert!(wins[0].reset_label.contains("(19m)"));
        assert_eq!(wins[1].label, "Gemini mingguan");
        assert_eq!(wins[1].used_pct, 50.0);
        assert!(wins[1].reset_label.starts_with("Reset "));
        assert!(wins[1].reset_label.contains("(6h 9j)"));
        assert_eq!(wins[2].label, "Claude/GPT 5 jam");
        assert_eq!(wins[2].used_pct, 20.0);
    }
}
