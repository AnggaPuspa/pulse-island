mod collapsed;
pub mod commands;
pub mod model;
pub mod queries;
pub mod recurrence;
mod reminder_timer;
pub mod reminders;
mod schema;
pub mod store;
mod store_notes;
mod store_ops;

use reminder_timer::ReminderScheduler;
use std::path::Path;
use std::sync::{Arc, Mutex, OnceLock};
use store::PlannerStore;
use tauri::{AppHandle, Emitter};

pub struct PlannerController {
    store: OnceLock<Arc<PlannerStore>>,
    scheduler: Mutex<Option<ReminderScheduler>>,
}

impl PlannerController {
    pub fn new() -> Self {
        Self {
            store: OnceLock::new(),
            scheduler: Mutex::new(None),
        }
    }

    pub fn init_and_start(&self, app: AppHandle, app_data_dir: &Path) -> Result<(), String> {
        let opened = Arc::new(PlannerStore::open(app_data_dir).map_err(|e| e.message)?);
        let store = self.store.get_or_init(|| opened.clone()).clone();
        let sched = ReminderScheduler::start(app, store);
        *self.scheduler.lock().expect("planner sched") = Some(sched);
        Ok(())
    }

    pub(crate) fn store(&self) -> Option<&Arc<PlannerStore>> {
        self.store.get()
    }

    pub fn wake(&self) {
        if let Some(sched) = self.scheduler.lock().expect("planner sched").as_ref() {
            sched.wake();
        }
    }

    pub fn stop(&self) {
        if let Some(sched) = self.scheduler.lock().expect("planner sched").take() {
            sched.stop();
        }
    }

    pub(crate) fn notify(&self, app: &AppHandle) {
        self.wake();
        let _ = app.emit("planner://changed", ());
    }
}
