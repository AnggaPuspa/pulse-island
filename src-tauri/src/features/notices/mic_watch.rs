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
        if self.running.swap(true, Ordering::SeqCst) { return; }
        #[cfg(windows)]
        {
            let (latest, running) = (Arc::clone(&self.latest), Arc::clone(&self.running));
            let stop_raw = win_impl::create_manual_event();
            *self.stop_event.lock().expect("mic stop") = stop_raw;
            std::thread::spawn(move || win_impl::run_loop(app, latest, running, stop_raw));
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
        if let Ok(mut guard) = self.latest.lock() { *guard = LiveCallSnapshot::default(); }
    }
}

#[cfg(windows)]
mod win_impl {
    use super::super::mic_parse::{
        filetime_u64_to_unix_ms, pick_active_mic_session, process_matches_entry, LiveCallSnapshot,
    };
    use super::super::wasapi_mic::find_active_capture_app;
    use super::super::model::now_ms;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Arc, Mutex};
    use sysinfo::{ProcessesToUpdate, System};
    use tauri::{AppHandle, Emitter};
    use windows::core::{w, PCWSTR, PWSTR};
    use windows::Win32::Foundation::{CloseHandle, ERROR_SUCCESS, HANDLE, WAIT_OBJECT_0, WAIT_TIMEOUT};
    use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_MULTITHREADED};
    use windows::Win32::System::Registry::{
        RegCloseKey, RegEnumKeyExW, RegNotifyChangeKeyValue, RegOpenKeyExW, RegQueryValueExW,
        HKEY, HKEY_CURRENT_USER, KEY_NOTIFY, KEY_READ, REG_NOTIFY_CHANGE_LAST_SET,
        REG_NOTIFY_CHANGE_NAME, REG_QWORD, REG_VALUE_TYPE,
    };
    use windows::Win32::System::SystemInformation::GetTickCount64;
    use windows::Win32::System::Threading::{CreateEventW, SetEvent, WaitForMultipleObjects};

    const MIC_ROOT: PCWSTR = w!(r"SOFTWARE\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\microphone");
    const MIC_NP: PCWSTR = w!(r"SOFTWARE\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\microphone\NonPackaged");
    const WASAPI_POLL_MS: u32 = 3500;

    pub fn create_manual_event() -> isize {
        unsafe { CreateEventW(None, true, false, None).map(|h| h.0 as isize).unwrap_or(0) }
    }

    pub fn signal_and_close(raw: isize) {
        if raw == 0 { return; }
        unsafe {
            let h = HANDLE(raw as *mut _);
            let _ = SetEvent(h);
            let _ = CloseHandle(h);
        }
    }

    pub fn run_loop(app: AppHandle, latest: Arc<Mutex<LiveCallSnapshot>>, running: Arc<AtomicBool>, stop_raw: isize) {
        unsafe {
            let com_ok = CoInitializeEx(None, COINIT_MULTITHREADED).is_ok();
            let mut root = HKEY::default();
            if RegOpenKeyExW(HKEY_CURRENT_USER, MIC_ROOT, Some(0), KEY_READ | KEY_NOTIFY, &mut root) != ERROR_SUCCESS {
                if com_ok { CoUninitialize(); }
                running.store(false, Ordering::SeqCst);
                return;
            }
            let Ok(reg_event) = CreateEventW(None, false, false, None) else {
                let _ = RegCloseKey(root);
                if com_ok { CoUninitialize(); }
                running.store(false, Ordering::SeqCst);
                return;
            };
            let (stop_handle, mut wasapi_anchor) = (HANDLE(stop_raw as *mut _), None);
            while running.load(Ordering::SeqCst) {
                let next = resolve_active_session(&collect_all_entries(), &mut wasapi_anchor);
                let changed = latest.lock().map(|mut g| if *g != next { *g = next.clone(); true } else { false }).unwrap_or(false);
                if changed { let _ = app.emit("notices://live-call", &next); }
                let filter = REG_NOTIFY_CHANGE_NAME | REG_NOTIFY_CHANGE_LAST_SET;
                if RegNotifyChangeKeyValue(root, true, filter, Some(reg_event), true) != ERROR_SUCCESS || stop_raw == 0 { break; }
                let wait = WaitForMultipleObjects(&[reg_event, stop_handle], false, WASAPI_POLL_MS);
                if wait != WAIT_OBJECT_0 && wait != WAIT_TIMEOUT { break; }
            }
            let _ = CloseHandle(reg_event);
            let _ = RegCloseKey(root);
            if com_ok { CoUninitialize(); }
            running.store(false, Ordering::SeqCst);
        }
    }

    unsafe fn resolve_active_session(entries: &[(String, bool, u64, u64)], wasapi_anchor: &mut Option<(String, i64)>) -> LiveCallSnapshot {
        let now = now_ms();
        let boot_ms = (now - GetTickCount64() as i64).max(0);
        let candidates: Vec<_> = entries.iter().filter(|(_, _, s, e)| *e == 0 && *s > 0 && filetime_u64_to_unix_ms(*s) >= boot_ms).cloned().collect();
        if !candidates.is_empty() {
            let mut sys = System::new();
            sys.refresh_processes(ProcessesToUpdate::All, true);
            let running: Vec<String> = sys.processes().values().map(|p| p.name().to_string_lossy().to_lowercase()).collect();
            let alive: Vec<_> = candidates.into_iter().filter(|(k, np, _, _)| process_matches_entry(k, *np, &running)).collect();
            let snap = pick_active_mic_session(&alive, boot_ms);
            if snap.active { *wasapi_anchor = None; return snap; }
        }
        if let Some(app_name) = find_active_capture_app() {
            let started_at_ms = match wasapi_anchor {
                Some((prev, ts)) if prev == &app_name => *ts,
                _ => { *wasapi_anchor = Some((app_name.clone(), now)); now }
            };
            return LiveCallSnapshot { active: true, app_key: format!("wasapi:{app_name}"), app_name, started_at_ms, is_call_app: true };
        }
        *wasapi_anchor = None;
        LiveCallSnapshot::default()
    }

    unsafe fn collect_all_entries() -> Vec<(String, bool, u64, u64)> {
        let mut out = Vec::new();
        scan_key(MIC_ROOT, false, &mut out);
        scan_key(MIC_NP, true, &mut out);
        out
    }

    unsafe fn scan_key(path: PCWSTR, non_packaged: bool, out: &mut Vec<(String, bool, u64, u64)>) {
        let mut parent = HKEY::default();
        if RegOpenKeyExW(HKEY_CURRENT_USER, path, Some(0), KEY_READ, &mut parent) != ERROR_SUCCESS { return; }
        let (mut idx, mut buf) = (0u32, [0u16; 512]);
        loop {
            let mut len = buf.len() as u32;
            if RegEnumKeyExW(parent, idx, Some(PWSTR(buf.as_mut_ptr())), &mut len, None, None, None, None) != ERROR_SUCCESS {
                break;
            }
            idx += 1;
            let name = String::from_utf16_lossy(&buf[..len as usize]);
            if !non_packaged && name.eq_ignore_ascii_case("NonPackaged") { continue; }
            let mut sub_w = buf[..len as usize].to_vec();
            sub_w.push(0);
            let mut child = HKEY::default();
            if RegOpenKeyExW(parent, PCWSTR(sub_w.as_ptr()), Some(0), KEY_READ, &mut child) == ERROR_SUCCESS {
                out.push((name, non_packaged, read_qword(child, w!("LastUsedTimeStart")), read_qword(child, w!("LastUsedTimeStop"))));
                let _ = RegCloseKey(child);
            }
        }
        let _ = RegCloseKey(parent);
    }

    unsafe fn read_qword(hkey: HKEY, name: PCWSTR) -> u64 {
        let (mut kind, mut data, mut size) = (REG_VALUE_TYPE::default(), 0u64, 8u32);
        let res = RegQueryValueExW(hkey, name, None, Some(&mut kind), Some((&mut data as *mut u64).cast()), Some(&mut size));
        if res == ERROR_SUCCESS && kind == REG_QWORD && size == 8 { data } else { 0 }
    }
}
