// Lightweight Windows Core Audio (WASAPI) active capture-session detector for voice calls.

const PRIMARY_CALL_APPS: &[(&str, &str)] = &[
    ("discord", "Discord"),
    ("whatsapp", "WhatsApp"),
    ("telegram", "Telegram"),
    ("ms-teams", "Teams"),
    ("teams", "Teams"),
    ("zoom", "Zoom"),
    ("slack", "Slack"),
    ("skype", "Skype"),
    ("phoneexperiencehost", "Phone Link"),
    ("yourphone", "Phone Link"),
    ("messenger", "Messenger"),
    ("webex", "Webex"),
    ("viber", "Viber"),
    ("line", "LINE"),
];

const BROWSER_CALL_APPS: &[(&str, &str)] = &[
    ("chrome", "Chrome"),
    ("msedge", "Edge"),
    ("brave", "Brave"),
    ("firefox", "Firefox"),
];

pub fn pick_wasapi_call_app(proc_names: &[String]) -> Option<String> {
    let lowers: Vec<String> = proc_names
        .iter()
        .map(|s| s.trim().to_ascii_lowercase())
        .filter(|s| !s.is_empty() && !s.contains("pulse-island") && !s.contains("pulseisland"))
        .collect();
    for (needle, label) in PRIMARY_CALL_APPS {
        if lowers.iter().any(|p| p.contains(needle)) {
            return Some((*label).to_string());
        }
    }
    for (needle, label) in BROWSER_CALL_APPS {
        if lowers.iter().any(|p| p.contains(needle)) {
            return Some((*label).to_string());
        }
    }
    None
}

#[cfg(windows)]
pub fn find_active_capture_app() -> Option<String> {
    use windows::core::{Interface, PWSTR};
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::Media::Audio::{
        eCapture, AudioSessionStateActive, IAudioSessionControl2, IAudioSessionManager2,
        IMMDeviceEnumerator, MMDeviceEnumerator, DEVICE_STATE_ACTIVE,
    };
    use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_ALL};
    use windows::Win32::System::Threading::{
        OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32,
        PROCESS_QUERY_LIMITED_INFORMATION,
    };

    unsafe {
        let enumerator: IMMDeviceEnumerator =
            CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).ok()?;
        let collection = enumerator.EnumAudioEndpoints(eCapture, DEVICE_STATE_ACTIVE).ok()?;
        let dev_count = collection.GetCount().ok()?;
        let mut active_procs = Vec::new();

        for idx in 0..dev_count {
            let Ok(device) = collection.Item(idx) else { continue };
            let Ok(manager) = device.Activate::<IAudioSessionManager2>(CLSCTX_ALL, None) else {
                continue;
            };
            let Ok(sessions) = manager.GetSessionEnumerator() else { continue };
            let count = sessions.GetCount().unwrap_or(0);
            for s_idx in 0..count {
                let Ok(ctrl) = sessions.GetSession(s_idx) else { continue };
                if ctrl.GetState().ok() != Some(AudioSessionStateActive) {
                    continue;
                }
                let Ok(ctrl2) = ctrl.cast::<IAudioSessionControl2>() else { continue };
                let Ok(pid) = ctrl2.GetProcessId() else { continue };
                if pid == 0 {
                    continue;
                }
                if let Ok(proc_h) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) {
                    let mut buf = [0u16; 512];
                    let mut len = buf.len() as u32;
                    let ok = QueryFullProcessImageNameW(
                        proc_h,
                        PROCESS_NAME_WIN32,
                        PWSTR(buf.as_mut_ptr()),
                        &mut len,
                    );
                    let _ = CloseHandle(proc_h);
                    if ok.is_ok() && len > 0 {
                        let path = String::from_utf16_lossy(&buf[..len as usize]);
                        let exe = path.rsplit('\\').next().unwrap_or(&path);
                        active_procs.push(exe.to_string());
                    }
                }
            }
        }
        pick_wasapi_call_app(&active_procs)
    }
}

#[cfg(not(windows))]
pub fn find_active_capture_app() -> Option<String> {
    None
}

#[cfg(test)]
mod tests {
    use super::pick_wasapi_call_app;

    #[test]
    fn prefers_dedicated_call_apps_and_ignores_system_processes() {
        assert_eq!(
            pick_wasapi_call_app(&["svchost.exe".into(), "pulse-island.exe".into()]),
            None
        );
        assert_eq!(
            pick_wasapi_call_app(&["chrome.exe".into()]),
            Some("Chrome".into())
        );
        assert_eq!(
            pick_wasapi_call_app(&["chrome.exe".into(), "Discord.exe".into()]),
            Some("Discord".into())
        );
    }
}
