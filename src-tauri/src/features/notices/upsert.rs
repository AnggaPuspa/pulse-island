use super::model::NoticeItem;

/// Inserts or updates a notification item and returns `true` if a transient toast should appear.
pub fn upsert_notice_item(items: &mut Vec<NoticeItem>, item: NoticeItem, limit: usize) -> bool {
    let existing_idx = items.iter().position(|it| {
        (item.windows_id.is_some() && it.windows_id == item.windows_id)
            || (it.app_id == item.app_id && it.title == item.title && !it.title.is_empty())
    });

    let Some(idx) = existing_idx else {
        items.insert(0, item);
        items.truncate(limit.max(20));
        return true;
    };

    let existing = &mut items[idx];
    let new_win_id = item.windows_id.is_some() && existing.windows_id != item.windows_id;
    let body_changed = existing.body != item.body;
    let newer_time = item.received_at > existing.received_at;
    let should_toast = item.kind == "call" || new_win_id || body_changed || newer_time;

    if item.windows_id.is_some() {
        if new_win_id {
            existing.id = item.id;
        }
        existing.windows_id = item.windows_id;
    }
    existing.body = item.body;
    existing.received_at = item.received_at;
    existing.otp = item.otp;
    existing.kind = item.kind;
    existing.icon_png = item.icon_png.or_else(|| existing.icon_png.clone());
    if should_toast {
        existing.read = false;
        let updated = items.remove(idx);
        items.insert(0, updated);
    }
    should_toast
}

#[cfg(test)]
mod tests {
    use super::upsert_notice_item;
    use crate::features::notices::model::NoticeItem;

    fn wa(win_id: u32, body: &str, ts: i64) -> NoticeItem {
        NoticeItem {
            id: format!("win-{win_id}"),
            windows_id: Some(win_id),
            app_id: "5319275A.WhatsAppDesktop".into(),
            app_name: "WhatsApp".into(),
            icon_png: None,
            title: "Kontak".into(),
            body: body.into(),
            received_at: ts,
            read: false,
            otp: None,
            source: "windows".into(),
            kind: "message".into(),
            missed: false,
        }
    }

    #[test]
    fn toasts_repeat_messages_and_deduplicates_identical_events() {
        let mut list = vec![wa(1, "P", 100)];
        list[0].read = true;
        list.insert(0, NoticeItem { title: "Lain".into(), app_id: "other".into(), ..wa(2, "Hi", 101) });

        // Exact duplicate event (e.g. 3052 + 3053 for same toast) must NOT double-toast.
        assert!(!upsert_notice_item(&mut list, wa(1, "P", 100), 50));
        assert_eq!(list[0].windows_id, Some(2));

        // New message from same sender with new windows_id (even identical body "P") MUST toast & move to top.
        assert!(upsert_notice_item(&mut list, wa(3, "P", 105), 50));
        assert_eq!((list[0].windows_id, list[0].id.as_str(), list[0].read), (Some(3), "win-3", false));

        // Updated body on same windows_id also triggers toast.
        assert!(upsert_notice_item(&mut list, wa(3, "P2", 105), 50));
        assert_eq!(list[0].body, "P2");
    }
}
