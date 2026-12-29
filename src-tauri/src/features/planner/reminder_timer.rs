// Single-thread waitable timer scheduler for Planner reminders.
// Sleeps with 0 polling until next reminder, data change, resume from sleep, or clock change.

use super::reminders::{compute_due_and_next, local_to_utc_filetime};
use super::store::PlannerStore;
use crate::features::pill::display_power;
use crate::features::settings::store::load_settings;
use chrono::Local;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Emitter, Manager};

pub struct ReminderScheduler {
    stop: Arc<AtomicBool>,
    #[cfg(windows)]
    wake_event: isize,
}

impl ReminderScheduler {
    pub fn start(app: AppHandle, store: Arc<PlannerStore>) -> Self {
        let stop = Arc::new(AtomicBool::new(false));
        #[cfg(windows)]
        let wake_event = unsafe {
            use windows::core::PCWSTR;
            use windows::Win32::System::Threading::CreateEventW;
            CreateEventW(None, false, false, PCWSTR::null())
                .map(|h| h.0 as isize)
                .unwrap_or(0)
        };
        #[cfg(windows)]
        {
            let wake_raw = wake_event;
            display_power::register_power_wake(Arc::new(move || signal_handle(wake_raw)));
            let stop_c = stop.clone();
            std::thread::spawn(move || run_waitable_loop(app, store, stop_c, wake_raw));
        }
        #[cfg(not(windows))]
        {
            let _ = (app, store);
        }
        Self {
            stop,
            #[cfg(windows)]
            wake_event,
        }
    }

    pub fn wake(&self) {
        #[cfg(windows)]
        signal_handle(self.wake_event);
    }

    pub fn stop(&self) {
        self.stop.store(true, Ordering::SeqCst);
        self.wake();
    }
}

#[cfg(windows)]
fn signal_handle(raw: isize) {
    if raw == 0 {
        return;
    }
    unsafe {
        let _ = windows::Win32::System::Threading::SetEvent(
            windows::Win32::Foundation::HANDLE(raw as *mut _),
        );
    }
}

#[cfg(windows)]
fn run_waitable_loop(app: AppHandle, store: Arc<PlannerStore>, stop: Arc<AtomicBool>, wake_raw: isize) {
    use windows::core::PCWSTR;
    use windows::Win32::Foundation::{CloseHandle, HANDLE};
    use windows::Win32::System::Threading::{
        CancelWaitableTimer, CreateWaitableTimerExW, SetWaitableTimer, WaitForMultipleObjects,
        INFINITE,
    };

    if wake_raw == 0 {
        return;
    }
    let wake_h = HANDLE(wake_raw as *mut _);
    const TIMER_ALL_ACCESS: u32 = 0x001F_0003;
    let Ok(timer_h) = (unsafe { CreateWaitableTimerExW(None, PCWSTR::null(), 0, TIMER_ALL_ACCESS) })
    else {
        return;
    };

    let mut last_time_gen = display_power::time_change_generation();
    let mut last_resume_gen = display_power::resume_generation();
    while !stop.load(Ordering::SeqCst) {
        let enabled = load_settings(&app).modules.planner;
        if !enabled {
            unsafe { let _ = CancelWaitableTimer(timer_h); };
            let _ = unsafe { WaitForMultipleObjects(&[wake_h], false, INFINITE) };
            continue;
        }
        let cur_time_gen = display_power::time_change_generation();
        let cur_resume_gen = display_power::resume_generation();
        let _ = cur_time_gen != last_time_gen || cur_resume_gen != last_resume_gen;
        last_time_gen = cur_time_gen;
        last_resume_gen = cur_resume_gen;

        let now_local = Local::now().naive_local();
        let events = store.list_events();
        let skipped = store.list_skipped_exceptions();
        let log_map = store.reminder_log_map();
        let (due, next_at) = compute_due_and_next(now_local, &events, &skipped, &log_map);

        if !due.is_empty() {
            let now_ms = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_millis() as i64)
                .unwrap_or(0);
            let dnd = load_settings(&app).do_not_disturb;
            for notice in due {
                store.mark_reminder_fired(&notice.event_id, &notice.occurrence_local, now_ms);
                if let Some(state) = app.try_state::<crate::app_state::AppState>() {
                    state.notices.push_internal(
                        &app,
                        format!("Pengingat: {}", notice.title),
                        notice.start_local.clone(),
                        "planner",
                        false,
                    );
                }
                if !dnd {
                    crate::features::notices::ops::play_native_chime();
                }
                let _ = app.emit("planner://reminder", notice);
            }
            let _ = app.emit("planner://changed", ());
        }

        if let Some(next_dt) = next_at.and_then(local_to_utc_filetime) {
            unsafe { let _ = SetWaitableTimer(timer_h, &next_dt, 0, None, None, false); };
        } else {
            unsafe { let _ = CancelWaitableTimer(timer_h); };
        }
        let _ = unsafe { WaitForMultipleObjects(&[wake_h, timer_h], false, INFINITE) };
    }

    unsafe {
        let _ = CancelWaitableTimer(timer_h);
        let _ = CloseHandle(timer_h);
        let _ = CloseHandle(wake_h);
    }
}
