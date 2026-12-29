use crate::features::agent_activity::pending::PendingBroker;
use crate::features::agent_activity::session_store::SessionStore;
use crate::features::clipboard::store::ClipboardStore;
use crate::features::notices::NoticesController;
use crate::features::planner::PlannerController;
use crate::features::service_status::health::ServiceStatus;
use crate::features::system_monitor::MonitorController;
use std::sync::{Arc, Mutex};

pub struct AppState {
    pub sessions: Arc<SessionStore>,
    pub agent_broker: Arc<PendingBroker>,
    pub clipboard: Arc<ClipboardStore>,
    pub monitor: Arc<MonitorController>,
    pub planner: Arc<PlannerController>,
    pub notices: Arc<NoticesController>,
    pub overlay_phase: Mutex<String>,
    pub services: Mutex<Vec<ServiceStatus>>,
    pub pill_hwnd: Mutex<isize>,
}

impl AppState {
    pub fn overlay_open(&self) -> bool {
        let phase = self.overlay_phase.lock().expect("overlay");
        phase.as_str() == "panel" || phase.as_str() == "note"
    }
}
