// Pure Z-order decision logic and rate-limited logger for the topmost guard.

use std::collections::HashMap;

pub const MAX_WALK_WINDOWS: usize = 32;
pub const LOG_COOLDOWN_MS: u64 = 10_000;
const LOG_MAX_ENTRIES: usize = 32;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AboveWindowInfo {
    pub is_topmost: bool,
    pub is_taskbar: bool,
    pub is_menu: bool,
    pub covers_island: bool,
    pub process_name: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TopmostDecision {
    Keep,
    Restore { cause: &'static str, process: String },
    LeaveAsIs { cause: &'static str, process: String },
}

pub fn evaluate_z_order(has_topmost_bit: bool, above: &[AboveWindowInfo]) -> TopmostDecision {
    if !has_topmost_bit {
        return TopmostDecision::Restore {
            cause: "topmost flag lost",
            process: String::new(),
        };
    }
    for window in above.iter().take(MAX_WALK_WINDOWS) {
        if !window.is_topmost {
            return TopmostDecision::Restore {
                cause: "under ordinary window",
                process: window.process_name.clone(),
            };
        }
        if !window.covers_island {
            continue;
        }
        if window.is_taskbar {
            return TopmostDecision::Restore {
                cause: "covered by topmost taskbar",
                process: window.process_name.clone(),
            };
        }
        if window.is_menu {
            return TopmostDecision::LeaveAsIs {
                cause: "covered by menu",
                process: window.process_name.clone(),
            };
        }
        return TopmostDecision::LeaveAsIs {
            cause: "covered by topmost",
            process: window.process_name.clone(),
        };
    }
    TopmostDecision::Keep
}

pub struct RateLimitedLog {
    entries: HashMap<String, u64>,
    cooldown_ms: u64,
}

impl RateLimitedLog {
    pub fn new(cooldown_ms: u64) -> Self {
        Self {
            entries: HashMap::new(),
            cooldown_ms,
        }
    }

    pub fn should_log(&mut self, key: &str, now_ms: u64) -> bool {
        if let Some(last) = self.entries.get(key) {
            if now_ms.saturating_sub(*last) < self.cooldown_ms {
                return false;
            }
        }
        if self.entries.len() >= LOG_MAX_ENTRIES {
            let cutoff = self.cooldown_ms;
            self.entries.retain(|_, ts| now_ms.saturating_sub(*ts) < cutoff);
        }
        self.entries.insert(key.to_string(), now_ms);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::{evaluate_z_order, AboveWindowInfo, RateLimitedLog, TopmostDecision};

    fn win(is_topmost: bool, is_taskbar: bool, is_menu: bool, covers_island: bool, name: &str) -> AboveWindowInfo {
        AboveWindowInfo {
            is_topmost,
            is_taskbar,
            is_menu,
            covers_island,
            process_name: name.into(),
        }
    }

    #[test]
    fn restores_when_flag_lost_ordinary_above_or_taskbar_covers() {
        assert_eq!(
            evaluate_z_order(false, &[]),
            TopmostDecision::Restore { cause: "topmost flag lost", process: String::new() }
        );
        assert_eq!(
            evaluate_z_order(true, &[win(false, false, false, false, "explorer.exe")]),
            TopmostDecision::Restore { cause: "under ordinary window", process: "explorer.exe".into() }
        );
        assert_eq!(
            evaluate_z_order(true, &[win(true, true, false, true, "explorer.exe")]),
            TopmostDecision::Restore { cause: "covered by topmost taskbar", process: "explorer.exe".into() }
        );
    }

    #[test]
    fn leaves_menus_and_non_covering_topmost_windows_alone() {
        assert_eq!(
            evaluate_z_order(true, &[win(true, false, false, false, "helper.exe")]),
            TopmostDecision::Keep
        );
        assert_eq!(
            evaluate_z_order(true, &[win(true, false, true, true, "explorer.exe")]),
            TopmostDecision::LeaveAsIs { cause: "covered by menu", process: "explorer.exe".into() }
        );
        assert_eq!(
            evaluate_z_order(true, &[win(true, false, false, true, "snipping.exe")]),
            TopmostDecision::LeaveAsIs { cause: "covered by topmost", process: "snipping.exe".into() }
        );
    }

    #[test]
    fn rate_limits_duplicate_log_entries() {
        let mut log = RateLimitedLog::new(10_000);
        assert!(log.should_log("under|explorer.exe|ok", 1_000));
        assert!(!log.should_log("under|explorer.exe|ok", 5_000));
        assert!(log.should_log("other|a.exe|ok", 5_000));
        assert!(log.should_log("under|explorer.exe|ok", 11_000));
    }
}
