use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

type WakeCallback = Arc<dyn Fn() + Send + Sync>;

pub(super) static DISPLAY_OFF: AtomicBool = AtomicBool::new(false);
pub(super) static SESSION_LOCKED: AtomicBool = AtomicBool::new(false);
pub(super) static RESUME_GEN: AtomicU64 = AtomicU64::new(0);
pub(super) static POWER_GEN: AtomicU64 = AtomicU64::new(0);
pub(super) static TIME_CHANGE_GEN: AtomicU64 = AtomicU64::new(0);
static POWER_LISTENERS: OnceLock<Mutex<Vec<WakeCallback>>> = OnceLock::new();

pub fn is_unseen() -> bool {
    DISPLAY_OFF.load(Ordering::SeqCst) || SESSION_LOCKED.load(Ordering::SeqCst)
}

pub fn resume_generation() -> u64 {
    RESUME_GEN.load(Ordering::SeqCst)
}

pub fn power_generation() -> u64 {
    POWER_GEN.load(Ordering::SeqCst)
}

pub fn time_change_generation() -> u64 {
    TIME_CHANGE_GEN.load(Ordering::SeqCst)
}

pub fn register_power_wake(cb: WakeCallback) {
    let slot = POWER_LISTENERS.get_or_init(|| Mutex::new(Vec::new()));
    if let Ok(mut list) = slot.lock() {
        list.push(cb);
    }
}

pub(super) fn notify_power_listeners() {
    let Some(slot) = POWER_LISTENERS.get() else {
        return;
    };
    let callbacks: Vec<WakeCallback> = slot
        .lock()
        .map(|list| list.clone())
        .unwrap_or_default();
    for cb in callbacks {
        cb();
    }
}

pub fn mark_input_seen() {
    DISPLAY_OFF.store(false, Ordering::SeqCst);
    if SESSION_LOCKED.load(Ordering::SeqCst) && !is_input_desktop_locked() {
        SESSION_LOCKED.store(false, Ordering::SeqCst);
        notify_power_listeners();
    }
}

pub fn start_display_power_watch() {
    SESSION_LOCKED.store(is_input_desktop_locked(), Ordering::SeqCst);
    #[cfg(windows)]
    std::thread::spawn(super::display_power_win::run_message_loop);
}

#[cfg(windows)]
fn is_input_desktop_locked() -> bool {
    use windows::Win32::System::StationsAndDesktops::{
        CloseDesktop, OpenInputDesktop, DESKTOP_SWITCHDESKTOP,
    };
    unsafe {
        match OpenInputDesktop(Default::default(), false, DESKTOP_SWITCHDESKTOP) {
            Ok(desk) => {
                let _ = CloseDesktop(desk);
                false
            }
            Err(_) => true,
        }
    }
}

#[cfg(not(windows))]
fn is_input_desktop_locked() -> bool {
    false
}
