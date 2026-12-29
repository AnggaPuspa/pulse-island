use super::diff::differs_visibly;
use super::model::{MonitorNeeds, MonitorSnapshot, MonitorView, ProcessSort};
use super::providers::Providers;
use crate::features::pill::display_power;
use std::sync::{Arc, Condvar, Mutex};
use std::thread;
use std::time::Duration;
use tauri::{AppHandle, Emitter};

const PANEL_INTERVAL_MS: u64 = 1000;
const MIN_COLLAPSED_MS: u64 = 2000;
const MAX_COLLAPSED_MS: u64 = 3000;

struct SamplerControl {
    stop: bool,
    view: MonitorView,
    needs: MonitorNeeds,
    selected_gpu_luid: String,
    process_sort: ProcessSort,
    collapsed_interval_ms: u64,
    force_emit: bool,
}

pub struct MonitorController {
    state: Arc<(Mutex<SamplerControl>, Condvar)>,
    snapshot: Arc<Mutex<MonitorSnapshot>>,
}

impl MonitorController {
    pub fn new() -> Self {
        Self {
            state: Arc::new((
                Mutex::new(SamplerControl {
                    stop: false,
                    view: MonitorView::None,
                    needs: MonitorNeeds::default(),
                    selected_gpu_luid: String::new(),
                    process_sort: ProcessSort::Cpu,
                    collapsed_interval_ms: 2500,
                    force_emit: false,
                }),
                Condvar::new(),
            )),
            snapshot: Arc::new(Mutex::new(MonitorSnapshot::default())),
        }
    }

    pub fn start(&self, app: AppHandle) {
        let state = self.state.clone();
        let snapshot = self.snapshot.clone();
        let wake_state = self.state.clone();
        display_power::register_power_wake(Arc::new(move || {
            let (_, cv) = &*wake_state;
            cv.notify_all();
        }));
        thread::spawn(move || run_sampler_loop(app, state, snapshot));
    }

    pub fn stop(&self) {
        let (lock, cv) = &*self.state;
        if let Ok(mut ctrl) = lock.lock() {
            ctrl.stop = true;
            cv.notify_all();
        }
    }

    pub fn set_view(&self, view: MonitorView, needs: MonitorNeeds, collapsed_ms: u32) {
        let (lock, cv) = &*self.state;
        if let Ok(mut ctrl) = lock.lock() {
            ctrl.view = view;
            ctrl.needs = needs;
            ctrl.collapsed_interval_ms = (collapsed_ms as u64).clamp(MIN_COLLAPSED_MS, MAX_COLLAPSED_MS);
            ctrl.force_emit = true;
            cv.notify_all();
        }
    }

    pub fn set_gpu(&self, luid: String) {
        let (lock, cv) = &*self.state;
        if let Ok(mut ctrl) = lock.lock() {
            ctrl.selected_gpu_luid = luid;
            ctrl.force_emit = true;
            cv.notify_all();
        }
    }

    pub fn set_process_sort(&self, sort: ProcessSort) {
        let (lock, cv) = &*self.state;
        if let Ok(mut ctrl) = lock.lock() {
            ctrl.process_sort = sort;
            ctrl.force_emit = true;
            cv.notify_all();
        }
    }

    pub fn snapshot(&self) -> MonitorSnapshot {
        self.snapshot.lock().expect("monitor snapshot").clone()
    }
}

fn run_sampler_loop(
    app: AppHandle,
    state: Arc<(Mutex<SamplerControl>, Condvar)>,
    snapshot_store: Arc<Mutex<MonitorSnapshot>>,
) {
    let mut providers = Providers::new();
    let mut last_resume = display_power::resume_generation();
    let mut last_emitted = MonitorSnapshot::default();
    loop {
        let (view, needs, luid, sort, interval_ms, force_emit) = {
            let (lock, cv) = &*state;
            let mut ctrl = lock.lock().expect("sampler lock");
            while !ctrl.stop && (ctrl.view == MonitorView::None || !ctrl.needs.any() || display_power::is_unseen()) {
                providers.release_unused(MonitorNeeds::default());
                ctrl = cv.wait(ctrl).expect("sampler wait");
            }
            if ctrl.stop { return; }
            let force = std::mem::take(&mut ctrl.force_emit);
            let ms = if ctrl.view == MonitorView::Panel { PANEL_INTERVAL_MS } else { ctrl.collapsed_interval_ms };
            (ctrl.view, ctrl.needs, ctrl.selected_gpu_luid.clone(), ctrl.process_sort, ms, force)
        };
        let cur_resume = display_power::resume_generation();
        if cur_resume != last_resume {
            last_resume = cur_resume;
            providers.reset_baselines();
        }
        providers.release_unused(needs);
        let snap = providers.sample(needs, &luid, sort);
        *snapshot_store.lock().expect("monitor snapshot") = snap.clone();
        if view != MonitorView::None && (force_emit || differs_visibly(&last_emitted, &snap)) {
            last_emitted = snap.clone();
            let _ = app.emit("monitor://snapshot", snap);
        }
        let (lock, cv) = &*state;
        let ctrl = lock.lock().expect("sampler sleep");
        if !ctrl.stop && !ctrl.force_emit {
            let _ = cv.wait_timeout(ctrl, Duration::from_millis(interval_ms));
        }
    }
}
