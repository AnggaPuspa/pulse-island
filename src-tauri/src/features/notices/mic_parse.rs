// Pure helpers for parsing Windows microphone CapabilityAccessManager entries.

use serde::Serialize;

const FILETIME_EPOCH_DIFF_TICKS: u64 = 116_444_736_000_000_000;

const IGNORED_SUBKEYS: &[&str] = &[
    "windowsshellexperiencehost",
    "searchhost",
    "cortana",
    "lockapp",
    "speechruntime",
    "svchost",
    "pulse-island",
    "pulseisland",
];

const KNOWN_APPS: &[(&str, &str)] = &[
    ("whatsapp", "WhatsApp"),
    ("discord", "Discord"),
    ("telegram", "Telegram"),
    ("msteams", "Teams"),
    ("teams", "Teams"),
    ("zoom", "Zoom"),
    ("yourphone", "Phone Link"),
    ("phonelink", "Phone Link"),
    ("slack", "Slack"),
    ("skype", "Skype"),
    ("chrome", "Chrome"),
    ("msedge", "Edge"),
    ("brave", "Brave"),
    ("firefox", "Firefox"),
    ("obs64", "OBS"),
    ("obs32", "OBS"),
];

const CALL_APP_KEYWORDS: &[&str] = &[
    "whatsapp",
    "discord",
    "telegram",
    "teams",
    "zoom",
    "phone link",
    "yourphone",
    "phonelink",
    "slack",
    "skype",
    "messenger",
    "meet",
    "webex",
    "viber",
    "line",
    "chrome",
    "edge",
    "msedge",
    "brave",
    "firefox",
];

#[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LiveCallSnapshot {
    pub active: bool,
    pub app_name: String,
    pub app_key: String,
    pub started_at_ms: i64,
    pub is_call_app: bool,
}

pub fn filetime_u64_to_unix_ms(ft: u64) -> i64 {
    if ft < FILETIME_EPOCH_DIFF_TICKS {
        return 0;
    }
    ((ft - FILETIME_EPOCH_DIFF_TICKS) / 10_000) as i64
}

pub fn is_ignored_mic_app(subkey: &str) -> bool {
    let lower = subkey.to_lowercase();
    IGNORED_SUBKEYS.iter().any(|ignored| lower.contains(ignored))
}

pub fn parse_mic_app_name(subkey: &str, non_packaged: bool) -> String {
    let lower = subkey.to_lowercase();
    for (needle, label) in KNOWN_APPS {
        if lower.contains(needle) {
            return (*label).to_string();
        }
    }
    let raw = if non_packaged {
        let last = subkey.rsplit('#').next().unwrap_or(subkey);
        let lower_last = last.to_lowercase();
        if lower_last.ends_with(".exe") {
            &last[..last.len() - 4]
        } else {
            last
        }
    } else {
        let head = subkey.split('_').next().unwrap_or(subkey);
        head.rsplit('.').next().unwrap_or(head)
    };
    capitalize(raw)
}

pub fn is_likely_call_app(app_name: &str, subkey: &str) -> bool {
    let combined = format!("{app_name} {subkey}").to_lowercase();
    CALL_APP_KEYWORDS.iter().any(|kw| combined.contains(kw))
}

pub fn pick_active_mic_session(entries: &[(String, bool, u64, u64)]) -> LiveCallSnapshot {
    let mut best: Option<(bool, u64, LiveCallSnapshot)> = None;
    for (key, non_packaged, start, stop) in entries {
        if *stop != 0 || *start == 0 || is_ignored_mic_app(key) {
            continue;
        }
        let app_name = parse_mic_app_name(key, *non_packaged);
        let is_call_app = is_likely_call_app(&app_name, key);
        let replace = match &best {
            None => true,
            Some((best_call, best_start, _)) => {
                (is_call_app && !*best_call) || (is_call_app == *best_call && *start > *best_start)
            }
        };
        if replace {
            best = Some((
                is_call_app,
                *start,
                LiveCallSnapshot {
                    active: true,
                    app_name,
                    app_key: key.clone(),
                    started_at_ms: filetime_u64_to_unix_ms(*start),
                    is_call_app,
                },
            ));
        }
    }
    best.map(|(_, _, snap)| snap).unwrap_or_default()
}

fn capitalize(text: &str) -> String {
    let trimmed = text.trim();
    let mut chars = trimmed.chars();
    let Some(first) = chars.next() else {
        return "Aplikasi".into();
    };
    format!("{}{}", first.to_uppercase(), chars.as_str())
}

#[cfg(test)]
mod tests {
    use super::{
        filetime_u64_to_unix_ms, is_ignored_mic_app, parse_mic_app_name, pick_active_mic_session,
    };

    #[test]
    fn parses_packaged_and_non_packaged_names() {
        assert_eq!(parse_mic_app_name("5319275A.WhatsAppDesktop_cv1g1gvanyjgm", false), "WhatsApp");
        assert_eq!(
            parse_mic_app_name("C:#Users#User#AppData#Local#Discord#app-1.0#Discord.exe", true),
            "Discord"
        );
        assert_eq!(parse_mic_app_name("C:#Apps#myrecorder.exe", true), "Myrecorder");
        assert_eq!(parse_mic_app_name("Vendor.CustomMicApp_12345", false), "CustomMicApp");
    }

    #[test]
    fn ignores_windows_hosts_and_prefers_call_apps() {
        assert!(is_ignored_mic_app("Microsoft.Windows.SearchHost_cw5n1h2txyewy"));
        assert!(is_ignored_mic_app("D:#Proyek#pulse-island.exe"));
        let start = 133_000_000_000_000_000u64;
        assert!(filetime_u64_to_unix_ms(start) > 0);
        let picked = pick_active_mic_session(&[
            ("Microsoft.Windows.SearchHost_abc".into(), false, start + 50, 0),
            ("C:#Tools#audacity.exe".into(), true, start + 100, 0),
            ("5319275A.WhatsAppDesktop_cv1".into(), false, start, 0),
            ("C:#Apps#Zoom.exe".into(), true, start + 200, start + 300),
        ]);
        assert!(picked.active);
        assert_eq!(picked.app_name, "WhatsApp");
        assert!(picked.is_call_app);
    }
}
