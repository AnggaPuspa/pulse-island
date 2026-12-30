pub mod apps;
pub mod classify;
pub mod commands;
pub mod event_log;
pub mod event_log_parse;
pub mod history;
pub mod listener;
pub mod mic_parse;
pub mod mic_watch;
pub mod model;
pub mod ops;
pub mod otp;
pub mod upsert;
pub mod wasapi_mic;

use apps::AppIconCache;
use model::{NoticeAccessInfo, NoticeEvent, NoticeItem};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::time::Duration;
use tauri::{AppHandle, Emitter};

pub(super) struct InnerState {
    pub(super) items: Vec<NoticeItem>,
    pub(super) access: NoticeAccessInfo,
    pub(super) data_dir: Option<PathBuf>,
    pub(super) last_resume_gen: u64,
    #[cfg(windows)]
    pub(super) sub: Option<event_log::EventLogSubscription>,
}

pub struct NoticesController {
    pub(super) inner: Mutex<InnerState>,
    pub(super) icons: AppIconCache,
    pub(super) mic: mic_watch::MicWatcher,
    running: AtomicBool,
}

impl NoticesController {
    pub fn new() -> Self {
        Self {
            inner: Mutex::new(InnerState {
                items: Vec::new(),
                access: NoticeAccessInfo::default(),
                data_dir: None,
                last_resume_gen: 0,
                #[cfg(windows)]
                sub: None,
            }),
            icons: AppIconCache::new(),
            mic: mic_watch::MicWatcher::new(),
            running: AtomicBool::new(false),
        }
    }

    pub fn start(self: &Arc<Self>, app: AppHandle, data_dir: PathBuf) {
        let settings = crate::features::settings::store::load_settings(&app);
        {
            let mut guard = self.inner.lock().expect("notices");
            guard.data_dir = Some(data_dir.clone());
            if settings.notices.save_history {
                guard.items = history::load_history(&data_dir);
            }
            guard.access.status = listener::get_access_status();
            guard.last_resume_gen = crate::features::pill::display_power::resume_generation();
        }
        if settings.modules.notices {
            self.enable_live(app);
        }
    }

    pub fn enable_live(self: &Arc<Self>, app: AppHandle) {
        if self.running.swap(true, Ordering::SeqCst) {
            return;
        }
        self.reconcile(&app, false);
        self.mic.start(app.clone());
        #[cfg(windows)]
        self.attach_push_log(app.clone());
        self.register_resume_hook(app);
    }

    #[cfg(windows)]
    fn attach_push_log(self: &Arc<Self>, app: AppHandle) {
        let (tx, rx) = mpsc::channel::<NoticeEvent>();
        match event_log::subscribe_push_events(tx) {
            Ok(sub) => {
                if let Ok(mut guard) = self.inner.lock() {
                    guard.sub = Some(sub);
                    guard.access.live_push = true;
                    guard.access.mode = "push".into();
                    guard.access.reason = None;
                }
                let this = Arc::clone(self);
                std::thread::spawn(move || this.event_loop(app, rx));
            }
            Err(err) => {
                if let Ok(mut guard) = self.inner.lock() {
                    guard.access.live_push = false;
                    guard.access.mode = "on-open".into();
                    guard.access.reason = Some(err);
                }
            }
        }
    }

    fn register_resume_hook(self: &Arc<Self>, app: AppHandle) {
        let this = Arc::clone(self);
        crate::features::pill::display_power::register_power_wake(Arc::new(move || {
            let gen = crate::features::pill::display_power::resume_generation();
            let should_sync = this.inner.lock().map(|mut g| {
                if gen != g.last_resume_gen {
                    g.last_resume_gen = gen;
                    true
                } else {
                    false
                }
            }).unwrap_or(false);
            if should_sync && this.running.load(Ordering::SeqCst) {
                this.reconcile(&app, false);
            }
        }));
    }

    pub fn stop(&self) {
        self.running.store(false, Ordering::SeqCst);
        self.mic.stop();
        #[cfg(windows)]
        if let Ok(mut guard) = self.inner.lock() {
            guard.sub = None;
            guard.access.live_push = false;
        }
    }

    fn event_loop(self: Arc<Self>, app: AppHandle, rx: mpsc::Receiver<NoticeEvent>) {
        let mut pending: Vec<NoticeEvent> = Vec::new();
        while self.running.load(Ordering::SeqCst) {
            match rx.recv_timeout(Duration::from_secs(30)) {
                Ok(ev) => {
                    pending.push(ev);
                    while let Ok(next) = rx.recv_timeout(Duration::from_millis(100)) {
                        pending.push(next);
                    }
                    for item in pending.drain(..) {
                        self.handle_push_event(&app, item);
                    }
                }
                Err(mpsc::RecvTimeoutError::Timeout) => continue,
                Err(mpsc::RecvTimeoutError::Disconnected) => break,
            }
        }
    }

    fn handle_push_event(&self, app: &AppHandle, event: NoticeEvent) {
        let settings = crate::features::settings::store::load_settings(app);
        if !settings.modules.notices {
            return;
        }
        match event {
            NoticeEvent::Delivered(win_id) => {
                let Some(item) = listener::fetch_one_toast(win_id, &self.icons) else {
                    return;
                };
                let rule = settings.notices.app_rules.get(&item.app_id).map(String::as_str).unwrap_or("allow");
                if rule == "ignore" {
                    return;
                }
                let arrived = self.upsert_item(item.clone(), &settings);
                let silent = rule == "silent"
                    || settings.notices.paused
                    || settings.do_not_disturb
                    || crate::features::pill::fullscreen::is_fullscreen_busy();
                if arrived && !silent {
                    let _ = app.emit("notices://arrived", &item);
                }
                self.emit_changed(app);
            }
            NoticeEvent::Cleared(win_id) => {
                let _ = app.emit("notices://cleared", win_id);
                if self.remove_by_windows_id(win_id, &settings) {
                    self.emit_changed(app);
                }
            }
        }
    }
}
