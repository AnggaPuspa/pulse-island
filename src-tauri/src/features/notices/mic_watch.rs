// Event-driven microphone watcher using RegNotifyChangeKeyValue (0% idle CPU).

use super::mic_parse::LiveCallSnapshot;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use tauri::AppHandle;

pub struct MicWatcher {
    latest: Arc<Mutex<LiveCallSnapshot>>,
    running: Arc<AtomicBool>,
    #[cfg(windows)]
    stop_event: Mutex<isize>,
}

impl MicWatcher {
    pub fn new() -> Self {
        Self {
            latest: Arc::new(Mutex::new(LiveCallSnapshot::default())),
            running: Arc::new(AtomicBool::new(false)),
            #[cfg(windows)]
            stop_event: Mutex::new(0),
        }
    }

    pub fn snapshot(&self) -> LiveCallSnapshot {
        self.latest.lock().map(|g| g.clone()).unwrap_or_default()
    }

    pub fn start(&self, app: AppHandle) {
        if self.running.swap(true, Ordering::SeqCst) {
            return;
        }
        #[cfg(windows)]
        {
            let latest = Arc::clone(&self.latest);
            let running = Arc::clone(&self.running);
            let stop_raw = win_impl::create_manual_event();
            *self.stop_event.lock().expect("mic stop") = stop_raw;
            std::thread::spawn(move || {
                win_impl::run_loop(app, latest, running, stop_raw);
            });
        }
        #[cfg(not(windows))]
        let _ = app;
    }

    pub fn stop(&self) {
        self.running.store(false, Ordering::SeqCst);
        #[cfg(windows)]
        {
            let raw = std::mem::take(&mut *self.stop_event.lock().expect("mic stop"));
            win_impl::signal_and_close(raw);
        }
        if let Ok(mut guard) = self.latest.lock() {
            *guard = LiveCallSnapshot::default();
        }
    }
}

#[cfg(windows)]
mod win_impl {
    use super::super::mic_parse::{pick_active_mic_session, LiveCallSnapshot};
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Arc, Mutex};
    use tauri::{AppHandle, Emitter};
    use windows::core::{w, PCWSTR, PWSTR};
    use windows::Win32::Foundation::{CloseHandle, ERROR_SUCCESS, HANDLE, WAIT_OBJECT_0};
    use windows::Win32::System::Registry::{
        RegCloseKey, RegEnumKeyExW, RegNotifyChangeKeyValue, RegOpenKeyExW, RegQueryValueExW,
        HKEY, HKEY_CURRENT_USER, KEY_NOTIFY, KEY_READ, REG_NOTIFY_CHANGE_LAST_SET,
        REG_NOTIFY_CHANGE_NAME, REG_QWORD, REG_VALUE_TYPE,
    };
    use windows::Win32::System::Threading::{CreateEventW, SetEvent, WaitForMultipleObjects, INFINITE};

    const MIC_ROOT: PCWSTR = w!(r"SOFTWARE\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\microphone");
    const MIC_NON_PACKAGED: PCWSTR = w!(r"SOFTWARE\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\microphone\NonPackaged");

    pub fn create_manual_event() -> isize {
        unsafe { CreateEventW(None, true, false, None).map(|h| h.0 as isize).unwrap_or(0) }
    }

    pub fn signal_and_close(raw: isize) {
        if raw == 0 {
            return;
        }
        unsafe {
            let h = HANDLE(raw as *mut _);
            let _ = SetEvent(h);
            let _ = CloseHandle(h);
        }
    }

    pub fn run_loop(
        app: AppHandle,
        latest: Arc<Mutex<LiveCallSnapshot>>,
        running: Arc<AtomicBool>,
        stop_raw: isize,
    ) {
        unsafe {
            let mut root = HKEY::default();
            if RegOpenKeyExW(HKEY_CURRENT_USER, MIC_ROOT, Some(0), KEY_READ | KEY_NOTIFY, &mut root)
                != ERROR_SUCCESS
            {
                running.store(false, Ordering::SeqCst);
                return;
            }
            let Ok(reg_event) = CreateEventW(None, false, false, None) else {
                let _ = RegCloseKey(root);
                running.store(false, Ordering::SeqCst);
                return;
            };
            let stop_handle = HANDLE(stop_raw as *mut _);
            while running.load(Ordering::SeqCst) {
                let entries = collect_all_entries();
                let next = pick_active_mic_session(&entries);
                let changed = latest
                    .lock()
                    .map(|mut g| {
                        if *g != next {
                            *g = next.clone();
                            true
                        } else {
                            false
                        }
                    })
                    .unwrap_or(false);
                if changed {
                    let _ = app.emit("notices://live-call", &next);
                }
                let filter = REG_NOTIFY_CHANGE_NAME | REG_NOTIFY_CHANGE_LAST_SET;
                let watch = RegNotifyChangeKeyValue(root, true, filter, Some(reg_event), true);
                if watch != ERROR_SUCCESS || stop_raw == 0 {
                    break;
                }
                let wait = WaitForMultipleObjects(&[reg_event, stop_handle], false, INFINITE);
                if wait != WAIT_OBJECT_0 {
                    break;
                }
            }
            let _ = CloseHandle(reg_event);
            let _ = RegCloseKey(root);
            running.store(false, Ordering::SeqCst);
        }
    }

    unsafe fn collect_all_entries() -> Vec<(String, bool, u64, u64)> {
        let mut out = Vec::new();
        scan_key(MIC_ROOT, false, &mut out);
        scan_key(MIC_NON_PACKAGED, true, &mut out);
        out
    }

    unsafe fn scan_key(path: PCWSTR, non_packaged: bool, out: &mut Vec<(String, bool, u64, u64)>) {
        let mut parent = HKEY::default();
        if RegOpenKeyExW(HKEY_CURRENT_USER, path, Some(0), KEY_READ, &mut parent) != ERROR_SUCCESS {
            return;
        }
        let mut idx = 0u32;
        let mut buf = [0u16; 512];
        loop {
            let mut len = buf.len() as u32;
            let status = RegEnumKeyExW(parent, idx, Some(PWSTR(buf.as_mut_ptr())), &mut len, None, None, None, None);
            if status != ERROR_SUCCESS {
                break;
            }
            idx += 1;
            let name = String::from_utf16_lossy(&buf[..len as usize]);
            if !non_packaged && name.eq_ignore_ascii_case("NonPackaged") {
                continue;
            }
            let mut sub_w: Vec<u16> = buf[..len as usize].to_vec();
            sub_w.push(0);
            let mut child = HKEY::default();
            if RegOpenKeyExW(parent, PCWSTR(sub_w.as_ptr()), Some(0), KEY_READ, &mut child) == ERROR_SUCCESS {
                let start = read_qword(child, w!("LastUsedTimeStart"));
                let stop = read_qword(child, w!("LastUsedTimeStop"));
                let _ = RegCloseKey(child);
                out.push((name, non_packaged, start, stop));
            }
        }
        let _ = RegCloseKey(parent);
    }

    unsafe fn read_qword(hkey: HKEY, name: PCWSTR) -> u64 {
        let (mut kind, mut data, mut size) = (REG_VALUE_TYPE::default(), 0u64, 8u32);
        let res = RegQueryValueExW(
            hkey, name, None, Some(&mut kind), Some((&mut data as *mut u64).cast()), Some(&mut size),
        );
        if res == ERROR_SUCCESS && kind == REG_QWORD && size == 8 { data } else { 0 }
    }
}
