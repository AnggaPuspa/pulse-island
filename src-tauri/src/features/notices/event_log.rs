use super::event_log_parse::{build_xpath, parse_event_xml};
use super::model::NoticeEvent;
use std::sync::mpsc::Sender;

pub const PUSH_CHANNEL: &str = "Microsoft-Windows-PushNotification-Platform/Operational";

#[cfg(windows)]
pub struct EventLogSubscription {
    handle: isize,
    _sender_ptr: *mut Sender<NoticeEvent>,
}

#[cfg(windows)]
unsafe impl Send for EventLogSubscription {}

#[cfg(windows)]
impl Drop for EventLogSubscription {
    fn drop(&mut self) {
        use windows::Win32::System::EventLog::{EvtClose, EVT_HANDLE};
        unsafe {
            if self.handle != 0 {
                let _ = EvtClose(EVT_HANDLE(self.handle));
            }
            if !self._sender_ptr.is_null() {
                drop(Box::from_raw(self._sender_ptr));
                self._sender_ptr = std::ptr::null_mut();
            }
        }
    }
}

#[cfg(windows)]
pub fn subscribe_push_events(tx: Sender<NoticeEvent>) -> Result<EventLogSubscription, String> {
    use std::ffi::c_void;
    use windows::core::PCWSTR;
    use windows::Win32::System::EventLog::{EvtSubscribe, EvtSubscribeToFutureEvents};

    let sid = current_user_sid();
    let xpath = build_xpath(sid.as_deref());
    let channel_w: Vec<u16> = PUSH_CHANNEL.encode_utf16().chain(Some(0)).collect();
    let query_w: Vec<u16> = xpath.encode_utf16().chain(Some(0)).collect();
    let sender_ptr = Box::into_raw(Box::new(tx));

    let res = unsafe {
        EvtSubscribe(
            None,
            None,
            PCWSTR(channel_w.as_ptr()),
            PCWSTR(query_w.as_ptr()),
            None,
            Some(sender_ptr as *const c_void),
            Some(evt_callback),
            EvtSubscribeToFutureEvents.0 as u32,
        )
    };
    match res {
        Ok(handle) => Ok(EventLogSubscription {
            handle: handle.0,
            _sender_ptr: sender_ptr,
        }),
        Err(err) => {
            unsafe { drop(Box::from_raw(sender_ptr)); }
            Err(format!("EvtSubscribe gagal: {err}"))
        }
    }
}

#[cfg(windows)]
unsafe extern "system" fn evt_callback(
    action: windows::Win32::System::EventLog::EVT_SUBSCRIBE_NOTIFY_ACTION,
    user_context: *const std::ffi::c_void,
    event: windows::Win32::System::EventLog::EVT_HANDLE,
) -> u32 {
    use windows::Win32::System::EventLog::{EvtRender, EvtRenderEventXml, EvtSubscribeActionDeliver};
    if action != EvtSubscribeActionDeliver || user_context.is_null() {
        return 0;
    }
    let mut used = 0u32;
    let mut props = 0u32;
    let mut buf = vec![0u16; 2048];
    let ok = EvtRender(
        None,
        event,
        EvtRenderEventXml.0 as u32,
        (buf.len() * 2) as u32,
        Some(buf.as_mut_ptr() as *mut std::ffi::c_void),
        &mut used,
        &mut props,
    );
    if ok.is_err() {
        return 0;
    }
    let chars = (used as usize / 2).min(buf.len());
    let xml = String::from_utf16_lossy(&buf[..chars]);
    if let Some(ev) = parse_event_xml(xml.trim_end_matches('\0')) {
        let tx = &*(user_context as *const Sender<NoticeEvent>);
        let _ = tx.send(ev);
    }
    0
}

#[cfg(windows)]
fn current_user_sid() -> Option<String> {
    use windows::core::PWSTR;
    use windows::Win32::Foundation::{CloseHandle, LocalFree, HANDLE, HLOCAL};
    use windows::Win32::Security::Authorization::ConvertSidToStringSidW;
    use windows::Win32::Security::{GetTokenInformation, TokenUser, TOKEN_QUERY, TOKEN_USER};
    use windows::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};
    unsafe {
        let mut token = HANDLE::default();
        OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token).ok()?;
        let mut len = 0u32;
        let _ = GetTokenInformation(token, TokenUser, None, 0, &mut len);
        if len == 0 {
            let _ = CloseHandle(token);
            return None;
        }
        let mut buf = vec![0u8; len as usize];
        let res = GetTokenInformation(
            token,
            TokenUser,
            Some(buf.as_mut_ptr() as *mut _),
            len,
            &mut len,
        );
        let _ = CloseHandle(token);
        res.ok()?;
        let user = &*(buf.as_ptr() as *const TOKEN_USER);
        let mut sid_str = PWSTR::null();
        ConvertSidToStringSidW(user.User.Sid, &mut sid_str).ok()?;
        let out = sid_str.to_string().ok();
        let _ = LocalFree(Some(HLOCAL(sid_str.0 as *mut _)));
        out
    }
}
