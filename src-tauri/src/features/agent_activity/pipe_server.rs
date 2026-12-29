use super::pending::PendingBroker;
use super::pipe_handler::handle_pipe_json;
use super::session_store::SessionStore;
use std::env;
use std::sync::Arc;
use tauri::AppHandle;

const MAX_PIPE_READ: usize = 256 * 1024;

pub fn pipe_name() -> String {
    let user = env::var("USERNAME")
        .or_else(|_| env::var("USER"))
        .unwrap_or_else(|_| "default".into());
    let clean: String = user
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect();
    format!(r"\\.\pipe\pulseisland-agent-{clean}")
}

#[cfg(windows)]
pub fn start_pipe_server(store: Arc<SessionStore>, broker: Arc<PendingBroker>, app: AppHandle) {
    std::thread::spawn(move || {
        use windows::core::PCWSTR;
        use windows::Win32::Foundation::{CloseHandle, LocalFree, HANDLE, HLOCAL, INVALID_HANDLE_VALUE};
        use windows::Win32::Security::Authorization::{
            ConvertStringSecurityDescriptorToSecurityDescriptorW, SDDL_REVISION_1,
        };
        use windows::Win32::Security::{PSECURITY_DESCRIPTOR, SECURITY_ATTRIBUTES};
        use windows::Win32::Storage::FileSystem::{FlushFileBuffers, ReadFile, WriteFile, PIPE_ACCESS_DUPLEX};
        use windows::Win32::System::Pipes::{
            ConnectNamedPipe, CreateNamedPipeW, DisconnectNamedPipe,
            PIPE_READMODE_BYTE, PIPE_TYPE_BYTE, PIPE_UNLIMITED_INSTANCES, PIPE_WAIT,
        };

        let name = pipe_name();
        let name_w: Vec<u16> = name.encode_utf16().chain(Some(0)).collect();
        let sddl = build_user_sddl();
        let sddl_w: Vec<u16> = sddl.encode_utf16().chain(Some(0)).collect();
        let mut sd = PSECURITY_DESCRIPTOR::default();
        let has_sd = unsafe {
            ConvertStringSecurityDescriptorToSecurityDescriptorW(
                PCWSTR(sddl_w.as_ptr()),
                SDDL_REVISION_1,
                &mut sd,
                None,
            )
            .is_ok()
        };
        let sa = if has_sd {
            Some(SECURITY_ATTRIBUTES {
                nLength: std::mem::size_of::<SECURITY_ATTRIBUTES>() as u32,
                lpSecurityDescriptor: sd.0,
                bInheritHandle: false.into(),
            })
        } else {
            None
        };

        loop {
            let handle: HANDLE = unsafe {
                CreateNamedPipeW(
                    PCWSTR(name_w.as_ptr()),
                    PIPE_ACCESS_DUPLEX,
                    PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT,
                    PIPE_UNLIMITED_INSTANCES,
                    64 * 1024,
                    64 * 1024,
                    0,
                    sa.as_ref().map(|p| p as *const SECURITY_ATTRIBUTES),
                )
            };
            if handle == INVALID_HANDLE_VALUE || handle.is_invalid() {
                std::thread::sleep(std::time::Duration::from_millis(250));
                continue;
            }
            let connected = unsafe { ConnectNamedPipe(handle, None).is_ok() };
            let _ = connected;
            let raw_handle = handle.0 as isize;
            let st = Arc::clone(&store);
            let br = Arc::clone(&broker);
            let ah = app.clone();
            std::thread::spawn(move || {
                let h = HANDLE(raw_handle as *mut _);
                let mut data = Vec::new();
                let mut buf = [0u8; 4096];
                while data.len() < MAX_PIPE_READ {
                    let mut read = 0u32;
                    let ok = unsafe { ReadFile(h, Some(&mut buf), Some(&mut read), None) };
                    if ok.is_err() || read == 0 {
                        break;
                    }
                    data.extend_from_slice(&buf[..read as usize]);
                    if data.contains(&b'\n') {
                        break;
                    }
                }
                if let Ok(text) = String::from_utf8(data) {
                    if let Some(decision) = handle_pipe_json(&text, &st, &br, &ah) {
                        let out = format!("{decision}\n");
                        let mut written = 0u32;
                        unsafe {
                            let _ = WriteFile(h, Some(out.as_bytes()), Some(&mut written), None);
                            let _ = FlushFileBuffers(h);
                        }
                    }
                }
                unsafe {
                    let _ = DisconnectNamedPipe(h);
                    let _ = CloseHandle(h);
                }
            });
        }
        #[allow(unreachable_code)]
        if has_sd {
            unsafe { let _ = LocalFree(Some(HLOCAL(sd.0))); }
        }
    });
}

#[cfg(windows)]
fn build_user_sddl() -> String {
    use windows::core::PWSTR;
    use windows::Win32::Foundation::{CloseHandle, LocalFree, HANDLE, HLOCAL};
    use windows::Win32::Security::Authorization::ConvertSidToStringSidW;
    use windows::Win32::Security::{GetTokenInformation, TokenUser, TOKEN_QUERY, TOKEN_USER};
    use windows::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};
    let sid = unsafe {
        let mut token = HANDLE::default();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token).is_err() {
            return "D:(A;;GA;;;OW)".into();
        }
        let mut len = 0u32;
        let _ = GetTokenInformation(token, TokenUser, None, 0, &mut len);
        let mut buf = vec![0u8; len as usize];
        let ok = GetTokenInformation(token, TokenUser, Some(buf.as_mut_ptr() as *mut _), len, &mut len).is_ok();
        let _ = CloseHandle(token);
        if !ok {
            return "D:(A;;GA;;;OW)".into();
        }
        let user = &*(buf.as_ptr() as *const TOKEN_USER);
        let mut s = PWSTR::null();
        if ConvertSidToStringSidW(user.User.Sid, &mut s).is_err() {
            return "D:(A;;GA;;;OW)".into();
        }
        let out = s.to_string().ok();
        let _ = LocalFree(Some(HLOCAL(s.0 as *mut _)));
        out
    };
    match sid {
        Some(s) => format!("D:(A;;GA;;;{s})"),
        None => "D:(A;;GA;;;OW)".into(),
    }
}

#[cfg(not(windows))]
pub fn start_pipe_server(_store: Arc<SessionStore>, _broker: Arc<PendingBroker>, _app: AppHandle) {}
