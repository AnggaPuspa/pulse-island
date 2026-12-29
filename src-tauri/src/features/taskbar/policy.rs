use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskbarAction {
    Apply,
    Restore,
    Noop,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct TaskbarTransparencyStatus {
    pub enabled: bool,
    pub active: bool,
    pub mode: String,
    pub message: String,
    pub xaml_taskbar: bool,
}

pub fn decide_action(enabled: bool, was_applied: bool) -> TaskbarAction {
    if enabled {
        return TaskbarAction::Apply;
    }
    if was_applied {
        return TaskbarAction::Restore;
    }
    TaskbarAction::Noop
}

pub fn should_reapply(enabled: bool, is_unseen: bool) -> bool {
    enabled && !is_unseen
}

pub fn describe_status(
    enabled: bool,
    applied_count: usize,
    xaml_detected: bool,
) -> TaskbarTransparencyStatus {
    if !enabled {
        return TaskbarTransparencyStatus {
            enabled: false,
            active: false,
            mode: "off".into(),
            message: "Taskbar transparan dimatikan.".into(),
            xaml_taskbar: xaml_detected,
        };
    }
    if applied_count == 0 {
        return TaskbarTransparencyStatus {
            enabled: true,
            active: false,
            mode: "unavailable".into(),
            message: "Taskbar tidak ditemukan atau API tidak tersedia.".into(),
            xaml_taskbar: xaml_detected,
        };
    }
    if xaml_detected {
        return TaskbarTransparencyStatus {
            enabled: true,
            active: true,
            mode: "win11-safe".into(),
            message: "Aktif (mode aman Windows 11 — lapisan XAML dapat membatasi transparansi penuh tanpa injeksi Explorer).".into(),
            xaml_taskbar: true,
        };
    }
    TaskbarTransparencyStatus {
        enabled: true,
        active: true,
        mode: "classic".into(),
        message: "Aktif pada taskbar utama dan sekunder.".into(),
        xaml_taskbar: false,
    }
}

#[cfg(test)]
mod tests {
    use super::{decide_action, describe_status, should_reapply, TaskbarAction};

    #[test]
    fn decides_apply_restore_and_noop() {
        assert_eq!(decide_action(true, false), TaskbarAction::Apply);
        assert_eq!(decide_action(true, true), TaskbarAction::Apply);
        assert_eq!(decide_action(false, true), TaskbarAction::Restore);
        assert_eq!(decide_action(false, false), TaskbarAction::Noop);
    }

    #[test]
    fn skips_reapply_when_disabled_or_display_unseen() {
        assert!(should_reapply(true, false));
        assert!(!should_reapply(true, true));
        assert!(!should_reapply(false, false));
    }

    #[test]
    fn describes_off_unavailable_classic_and_win11_statuses() {
        assert_eq!(describe_status(false, 1, true).mode, "off");
        assert_eq!(describe_status(true, 0, false).mode, "unavailable");
        assert_eq!(describe_status(true, 1, false).mode, "classic");
        let win11 = describe_status(true, 2, true);
        assert_eq!(win11.mode, "win11-safe");
        assert!(win11.active);
        assert!(win11.xaml_taskbar);
    }
}
