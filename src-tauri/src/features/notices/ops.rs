use super::history;
use super::listener;
use super::model::{NoticeItem, NoticesSnapshot};
use super::{InnerState, NoticesController};
use crate::features::settings::store::load_settings;
use crate::features::settings::types::AppSettings;
use tauri::{AppHandle, Emitter};

impl NoticesController {
    pub fn reconcile(&self, app: &AppHandle, emit: bool) {
        let settings = load_settings(app);
        let status = listener::get_access_status();
        if status == "allowed" {
            if let Ok(fresh) = listener::fetch_all_toasts(&self.icons) {
                for item in fresh {
                    let rule = settings.notices.app_rules.get(&item.app_id).map(String::as_str).unwrap_or("allow");
                    if rule != "ignore" {
                        self.upsert_item(item, &settings);
                    }
                }
            }
        }
        if let Ok(mut guard) = self.inner.lock() {
            guard.access.status = status;
        }
        if emit {
            self.emit_changed(app);
        }
    }

    pub(super) fn upsert_item(&self, item: NoticeItem, settings: &AppSettings) -> bool {
        let mut is_new = true;
        if let Ok(mut guard) = self.inner.lock() {
            if let Some(existing) = guard.items.iter_mut().find(|it| {
                (item.windows_id.is_some() && it.windows_id == item.windows_id)
                    || (it.app_id == item.app_id && it.title == item.title && !it.title.is_empty())
            }) {
                existing.body = item.body;
                existing.received_at = item.received_at;
                existing.otp = item.otp;
                existing.kind = item.kind.clone();
                existing.icon_png = item.icon_png.or_else(|| existing.icon_png.clone());
                is_new = item.kind == "call";
            } else {
                guard.items.insert(0, item);
                guard.items.truncate(settings.notices.history_limit.max(20));
            }
            persist_if_enabled(&guard, settings);
        }
        is_new
    }

    pub(super) fn remove_by_windows_id(&self, win_id: u32, settings: &AppSettings) -> bool {
        let Ok(mut guard) = self.inner.lock() else {
            return false;
        };
        let before = guard.items.len();
        guard.items.retain(|it| it.windows_id != Some(win_id));
        let changed = guard.items.len() != before;
        if changed {
            persist_if_enabled(&guard, settings);
        }
        changed
    }

    pub fn snapshot(&self) -> NoticesSnapshot {
        let guard = self.inner.lock().expect("notices");
        let unread_count = guard.items.iter().filter(|it| !it.read).count();
        NoticesSnapshot {
            items: guard.items.clone(),
            unread_count,
            access: guard.access.clone(),
        }
    }

    pub fn mark_read(&self, app: &AppHandle, ids: &[String]) {
        let settings = load_settings(app);
        if let Ok(mut guard) = self.inner.lock() {
            for item in guard.items.iter_mut() {
                if ids.is_empty() || ids.contains(&item.id) {
                    item.read = true;
                }
            }
            persist_if_enabled(&guard, &settings);
        }
        self.emit_changed(app);
    }

    pub fn remove(&self, app: &AppHandle, id: &str) -> Result<bool, String> {
        let settings = load_settings(app);
        let mut windows_id = None;
        if let Ok(mut guard) = self.inner.lock() {
            if let Some(pos) = guard.items.iter().position(|it| it.id == id) {
                windows_id = guard.items[pos].windows_id;
                guard.items.remove(pos);
            }
            persist_if_enabled(&guard, &settings);
        }
        let removed_win = windows_id.map(|wid| listener::remove_toast(wid).is_ok()).unwrap_or(true);
        self.emit_changed(app);
        Ok(removed_win)
    }

    pub fn clear(&self, app: &AppHandle) {
        let mut wids = Vec::new();
        if let Ok(mut guard) = self.inner.lock() {
            for item in guard.items.drain(..) {
                if let Some(wid) = item.windows_id {
                    wids.push(wid);
                }
            }
            if let Some(dir) = guard.data_dir.as_ref() {
                history::clear_history(dir);
            }
        }
        for wid in wids {
            let _ = listener::remove_toast(wid);
        }
        self.emit_changed(app);
    }

    pub fn set_access_status(&self, app: &AppHandle, status: String) {
        if let Ok(mut guard) = self.inner.lock() {
            guard.access.status = status;
        }
        self.emit_changed(app);
    }

    pub fn push_internal(
        &self,
        app: &AppHandle,
        title: String,
        body: String,
        source: &str,
        emit_toast: bool,
    ) {
        let settings = load_settings(app);
        let is_timer = source == "timer";
        let item = NoticeItem {
            id: uuid::Uuid::new_v4().to_string(),
            windows_id: None,
            app_id: "app.pulseisland.desktop".into(),
            app_name: "PulseIsland".into(),
            icon_png: None,
            title,
            body,
            received_at: super::model::now_ms(),
            read: is_timer,
            otp: None,
            source: source.into(),
            kind: "general".into(),
            missed: false,
        };
        if let Ok(mut guard) = self.inner.lock() {
            guard.items.insert(0, item.clone());
            guard.items.truncate(settings.notices.history_limit.max(20));
            persist_if_enabled(&guard, &settings);
        }
        self.emit_changed(app);
        let suppressed = is_timer
            || settings.do_not_disturb
            || settings.notices.paused
            || crate::features::pill::fullscreen::is_fullscreen_busy();
        if emit_toast && !suppressed {
            let _ = app.emit("notices://arrived", &item);
        }
    }

    pub fn emit_changed(&self, app: &AppHandle) {
        let _ = app.emit("notices://changed", self.snapshot());
    }
}

pub fn play_native_chime() {
    #[cfg(windows)]
    unsafe {
        extern "system" {
            fn MessageBeep(uType: u32) -> i32;
        }
        const MB_ICONASTERISK: u32 = 0x0000_0040;
        let _ = MessageBeep(MB_ICONASTERISK);
    }
}

fn persist_if_enabled(guard: &InnerState, settings: &AppSettings) {
    if settings.notices.save_history {
        if let Some(dir) = guard.data_dir.as_ref() {
            let _ = history::save_history(dir, &guard.items, settings.notices.history_limit);
        }
    }
}
