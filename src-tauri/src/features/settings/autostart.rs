// Windows login auto-start (HKCU Run + StartupApproved) and single-instance guard (no admin required).

pub const STARTUP_APPROVED_ENABLED: [u8; 12] = [0x02, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];

pub fn format_run_value(exe_path: &str) -> String {
    let trimmed = exe_path.trim().trim_matches('"');
    format!("\"{trimmed}\"")
}

pub fn pick_registration_exe(current_exe: &str, installed_exe: Option<&str>) -> Option<String> {
    let lower = current_exe.to_ascii_lowercase().replace('/', "\\");
    if lower.contains("\\target\\debug\\") || lower.contains("\\deps\\") {
        return None;
    }
    if lower.contains("\\target\\release\\") {
        if let Some(inst) = installed_exe.filter(|p| !p.trim().is_empty()) {
            return Some(inst.to_string());
        }
    }
    Some(current_exe.to_string())
}

#[cfg(windows)]
mod win_impl {
    use super::{format_run_value, pick_registration_exe, STARTUP_APPROVED_ENABLED};
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicIsize, Ordering};
    use windows::core::w;
    use windows::Win32::Foundation::{GetLastError, ERROR_ALREADY_EXISTS, ERROR_SUCCESS};
    use windows::Win32::System::Registry::{
        RegCloseKey, RegCreateKeyExW, RegDeleteValueW, RegOpenKeyExW, RegSetValueExW, HKEY,
        HKEY_CURRENT_USER, KEY_SET_VALUE, REG_BINARY, REG_OPTION_NON_VOLATILE, REG_SZ,
    };
    use windows::Win32::System::Threading::CreateMutexW;

    static MUTEX_HANDLE: AtomicIsize = AtomicIsize::new(0);

    pub fn acquire_single_instance() -> bool {
        unsafe {
            let Ok(handle) = CreateMutexW(None, false, w!("Local\\PulseIslandSingleInstance")) else {
                return true;
            };
            let err = GetLastError();
            if err == ERROR_ALREADY_EXISTS {
                let _ = windows::Win32::Foundation::CloseHandle(handle);
                return false;
            }
            MUTEX_HANDLE.store(handle.0 as isize, Ordering::SeqCst);
            true
        }
    }

    pub fn sync_for_settings(enabled: bool) {
        unsafe {
            let mut hkey = HKEY::default();
            if RegOpenKeyExW(
                HKEY_CURRENT_USER,
                w!(r"Software\Microsoft\Windows\CurrentVersion\Run"),
                Some(0),
                KEY_SET_VALUE,
                &mut hkey,
            ) != ERROR_SUCCESS
            {
                return;
            }
            if enabled {
                let current = std::env::current_exe()
                    .ok()
                    .map(|p| p.to_string_lossy().to_string());
                let installed = std::env::var_os("LOCALAPPDATA")
                    .map(|d| PathBuf::from(d).join("PulseIsland").join("pulse-island.exe"))
                    .filter(|p| p.exists())
                    .map(|p| p.to_string_lossy().to_string());
                if let Some(cur) = current {
                    if let Some(target) = pick_registration_exe(&cur, installed.as_deref()) {
                        let quoted = format_run_value(&target);
                        let wide: Vec<u16> = quoted.encode_utf16().chain(Some(0)).collect();
                        let bytes = std::slice::from_raw_parts(
                            wide.as_ptr().cast::<u8>(),
                            wide.len() * std::mem::size_of::<u16>(),
                        );
                        let _ = RegSetValueExW(hkey, w!("PulseIsland"), Some(0), REG_SZ, Some(bytes));
                    }
                }
            } else {
                let _ = RegDeleteValueW(hkey, w!("PulseIsland"));
            }
            let _ = RegCloseKey(hkey);
            sync_startup_approved(enabled);
        }
    }

    unsafe fn sync_startup_approved(enabled: bool) {
        let mut hkey = HKEY::default();
        if RegCreateKeyExW(
            HKEY_CURRENT_USER,
            w!(r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run"),
            Some(0),
            None,
            REG_OPTION_NON_VOLATILE,
            KEY_SET_VALUE,
            None,
            &mut hkey,
            None,
        ) != ERROR_SUCCESS
        {
            return;
        }
        if enabled {
            let _ = RegSetValueExW(
                hkey,
                w!("PulseIsland"),
                Some(0),
                REG_BINARY,
                Some(&STARTUP_APPROVED_ENABLED),
            );
        } else {
            let _ = RegDeleteValueW(hkey, w!("PulseIsland"));
        }
        let _ = RegCloseKey(hkey);
    }
}

pub fn acquire_single_instance() -> bool {
    #[cfg(windows)]
    {
        win_impl::acquire_single_instance()
    }
    #[cfg(not(windows))]
    {
        true
    }
}

pub fn sync_for_settings(enabled: bool) {
    #[cfg(windows)]
    win_impl::sync_for_settings(enabled);
    #[cfg(not(windows))]
    let _ = enabled;
}

#[cfg(test)]
mod tests {
    use super::{format_run_value, pick_registration_exe};

    #[test]
    fn formats_run_value_with_single_quotes_pair() {
        assert_eq!(
            format_run_value(r"C:\Users\A\AppData\Local\PulseIsland\pulse-island.exe"),
            r#""C:\Users\A\AppData\Local\PulseIsland\pulse-island.exe""#
        );
        assert_eq!(
            format_run_value(r#""C:\PulseIsland\pulse-island.exe""#),
            r#""C:\PulseIsland\pulse-island.exe""#
        );
    }

    #[test]
    fn skips_debug_and_prefers_installed_path_for_release_builds() {
        let inst = r"C:\Users\A\AppData\Local\PulseIsland\pulse-island.exe";
        assert_eq!(pick_registration_exe(r"D:\repo\target\debug\pulse-island.exe", Some(inst)), None);
        assert_eq!(pick_registration_exe(r"D:\repo\target\debug\deps\lib.exe", Some(inst)), None);
        assert_eq!(
            pick_registration_exe(r"D:\repo\src-tauri\target\release\pulse-island.exe", Some(inst)),
            Some(inst.into())
        );
        assert_eq!(pick_registration_exe(inst, Some(inst)), Some(inst.into()));
        assert_eq!(super::STARTUP_APPROVED_ENABLED.len(), 12);
        assert_eq!(super::STARTUP_APPROVED_ENABLED[0], 0x02);
    }
}
