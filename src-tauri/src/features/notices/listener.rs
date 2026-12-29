use super::apps::{load_app_icon_png, AppIconCache};
use super::model::{now_ms, NoticeItem};
use super::otp::extract_otp;
use std::time::Duration;

#[cfg(windows)]
pub fn get_access_status() -> String {
    use windows::UI::Notifications::Management::{
        UserNotificationListener, UserNotificationListenerAccessStatus,
    };
    let Ok(listener) = UserNotificationListener::Current() else {
        return "unavailable".into();
    };
    match listener.GetAccessStatus() {
        Ok(UserNotificationListenerAccessStatus::Allowed) => "allowed".into(),
        Ok(UserNotificationListenerAccessStatus::Denied) => "denied".into(),
        Ok(UserNotificationListenerAccessStatus::Unspecified) => "unspecified".into(),
        _ => "unavailable".into(),
    }
}

#[cfg(windows)]
pub fn request_access_sync() -> String {
    use windows::UI::Notifications::Management::{
        UserNotificationListener, UserNotificationListenerAccessStatus,
    };
    let Ok(listener) = UserNotificationListener::Current() else {
        return "unavailable".into();
    };
    let Ok(op) = listener.RequestAccessAsync() else {
        return "unavailable".into();
    };
    match op.join() {
        Ok(UserNotificationListenerAccessStatus::Allowed) => "allowed".into(),
        Ok(UserNotificationListenerAccessStatus::Denied) => "denied".into(),
        Ok(UserNotificationListenerAccessStatus::Unspecified) => "unspecified".into(),
        _ => "unavailable".into(),
    }
}

#[cfg(windows)]
pub fn fetch_all_toasts(icon_cache: &AppIconCache) -> Result<Vec<NoticeItem>, String> {
    use windows::UI::Notifications::Management::UserNotificationListener;
    use windows::UI::Notifications::NotificationKinds;

    if get_access_status() != "allowed" {
        return Ok(Vec::new());
    }
    let listener = UserNotificationListener::Current().map_err(|e| e.to_string())?;
    let list = listener
        .GetNotificationsAsync(NotificationKinds::Toast)
        .map_err(|e| e.to_string())?
        .join()
        .map_err(|e| e.to_string())?;
    let mut items = Vec::new();
    let count = list.Size().unwrap_or(0);
    for idx in 0..count {
        if let Ok(notif) = list.GetAt(idx) {
            if let Some(item) = convert_notification(&notif, icon_cache, false) {
                items.push(item);
            }
        }
    }
    items.sort_by(|a, b| b.received_at.cmp(&a.received_at));
    Ok(items)
}

#[cfg(windows)]
pub fn fetch_one_toast(windows_id: u32, icon_cache: &AppIconCache) -> Option<NoticeItem> {
    use windows::UI::Notifications::Management::UserNotificationListener;
    if get_access_status() != "allowed" {
        return None;
    }
    let listener = UserNotificationListener::Current().ok()?;
    for attempt in 0..3 {
        if let Ok(notif) = listener.GetNotification(windows_id) {
            if let Some(item) = convert_notification(&notif, icon_cache, false) {
                return Some(item);
            }
        }
        if attempt < 2 {
            std::thread::sleep(Duration::from_millis(100));
        }
    }
    None
}

#[cfg(windows)]
pub fn remove_toast(windows_id: u32) -> Result<(), String> {
    use windows::UI::Notifications::Management::UserNotificationListener;
    let listener = UserNotificationListener::Current().map_err(|e| e.to_string())?;
    listener.RemoveNotification(windows_id).map_err(|e| e.to_string())
}

#[cfg(windows)]
fn convert_notification(
    notif: &windows::UI::Notifications::UserNotification,
    icon_cache: &AppIconCache,
    missed: bool,
) -> Option<NoticeItem> {
    use windows::UI::Notifications::KnownNotificationBindings;

    let windows_id = notif.Id().ok()?;
    let (app_id, app_name) = match notif.AppInfo().ok() {
        Some(info) => {
            let aid = info.AppUserModelId().ok().map(|s| s.to_string()).unwrap_or_default();
            let name = info
                .DisplayInfo()
                .ok()
                .and_then(|d| d.DisplayName().ok())
                .map(|s| s.to_string())
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| aid.clone());
            (aid, if name.is_empty() { "Windows".into() } else { name })
        }
        None => ("windows".into(), "Windows".into()),
    };

    let icon_png = match icon_cache.get(&app_id) {
        Some(cached) => cached,
        None => {
            let loaded = load_app_icon_png(notif);
            icon_cache.insert(app_id.clone(), loaded.clone());
            loaded
        }
    };

    let mut title = String::new();
    let mut body = String::new();
    if let Ok(elements) = notif
        .Notification()
        .and_then(|n| n.Visual())
        .and_then(|v| KnownNotificationBindings::ToastGeneric().and_then(|k| v.GetBinding(&k)))
        .and_then(|b| b.GetTextElements())
    {
        let len = elements.Size().unwrap_or(0);
        if len > 0 {
            title = elements.GetAt(0).and_then(|t| t.Text()).map(|s| s.to_string()).unwrap_or_default();
        }
        body = (1..len)
            .filter_map(|i| elements.GetAt(i).and_then(|t| t.Text()).ok().map(|s| s.to_string()))
            .filter(|s| !s.trim().is_empty())
            .collect::<Vec<_>>()
            .join(" ");
    }

    let received_at = notif
        .CreationTime()
        .ok()
        .map(|dt| filetime_100ns_to_unix_ms(dt.UniversalTime))
        .unwrap_or_else(now_ms);
    let otp = extract_otp(&title, &body);
    let kind = super::classify::classify_notice_kind(&app_id, &app_name, &title, &body);
    Some(NoticeItem {
        id: format!("win-{windows_id}"), windows_id: Some(windows_id), app_id, app_name,
        icon_png, title, body, received_at, read: false, otp, source: "windows".into(), kind, missed,
    })
}

fn filetime_100ns_to_unix_ms(ticks: i64) -> i64 {
    const EPOCH_DIFF_TICKS: i64 = 116_444_736_000_000_000;
    (ticks - EPOCH_DIFF_TICKS) / 10_000
}

#[cfg(not(windows))]
pub fn get_access_status() -> String {
    "unavailable".into()
}

#[cfg(not(windows))]
pub fn request_access_sync() -> String {
    "unavailable".into()
}

#[cfg(not(windows))]
pub fn fetch_all_toasts(_icon_cache: &AppIconCache) -> Result<Vec<NoticeItem>, String> {
    Ok(Vec::new())
}

#[cfg(not(windows))]
pub fn fetch_one_toast(_windows_id: u32, _icon_cache: &AppIconCache) -> Option<NoticeItem> {
    None
}

#[cfg(not(windows))]
pub fn remove_toast(_windows_id: u32) -> Result<(), String> {
    Ok(())
}
