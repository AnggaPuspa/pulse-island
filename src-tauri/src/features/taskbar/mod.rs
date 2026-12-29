mod accent_api;
pub mod policy;
pub mod win_taskbar;

pub use policy::TaskbarTransparencyStatus;

pub fn apply_for_settings(enabled: bool) {
    win_taskbar::apply_for_settings(enabled);
}

pub fn reapply_if_enabled(enabled: bool) {
    win_taskbar::reapply_if_enabled(enabled);
}

pub fn on_shell_event() {
    win_taskbar::on_shell_event();
}

pub fn restore_taskbar() {
    win_taskbar::restore_taskbar();
}

pub fn status(enabled: bool) -> TaskbarTransparencyStatus {
    win_taskbar::status(enabled)
}
