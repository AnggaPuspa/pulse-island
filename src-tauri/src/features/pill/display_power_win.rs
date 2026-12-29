use super::display_power::{
    notify_power_listeners, DISPLAY_OFF, POWER_GEN, RESUME_GEN, SESSION_LOCKED, TIME_CHANGE_GEN,
};
use std::sync::atomic::Ordering;
use windows::core::{w, GUID};
use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Power::{
    RegisterPowerSettingNotification, UnregisterPowerSettingNotification,
};
use windows::Win32::System::RemoteDesktop::{
    WTSRegisterSessionNotification, WTSUnRegisterSessionNotification, NOTIFY_FOR_THIS_SESSION,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetMessageW, RegisterClassW,
    TranslateMessage, DEVICE_NOTIFY_WINDOW_HANDLE, MSG, WINDOW_EX_STYLE, WNDCLASSW, WS_POPUP,
};

const GUID_SESSION_DISPLAY_STATUS: GUID = GUID::from_u128(0x2b84c20e_ad23_4ddf_93db_05ffbd7efca5);
const GUID_ACDC_POWER_SOURCE: GUID = GUID::from_u128(0x5d3e9a59_e9d5_4b00_a6bd_ff34ff516548);
const GUID_BATTERY_PERCENTAGE_REMAINING: GUID =
    GUID::from_u128(0xa7ad8041_b45a_4cae_87a3_eecbb468a9e1);

pub(super) fn run_message_loop() {
    unsafe {
        let class_name = w!("PulseIslandDisplayPower");
        let hinst: HINSTANCE = GetModuleHandleW(None).unwrap_or_default().into();
        let wc = WNDCLASSW {
            lpfnWndProc: Some(power_wnd_proc),
            hInstance: hinst,
            lpszClassName: class_name,
            ..Default::default()
        };
        let _ = RegisterClassW(&wc);
        let Ok(hwnd) = CreateWindowExW(
            WINDOW_EX_STYLE(0),
            class_name,
            w!(""),
            WS_POPUP,
            0, 0, 0, 0,
            None, None, Some(hinst), None,
        ) else {
            return;
        };
        if hwnd.0.is_null() {
            return;
        }
        let regs = [
            RegisterPowerSettingNotification(hwnd.into(), &GUID_SESSION_DISPLAY_STATUS, DEVICE_NOTIFY_WINDOW_HANDLE).ok(),
            RegisterPowerSettingNotification(hwnd.into(), &GUID_ACDC_POWER_SOURCE, DEVICE_NOTIFY_WINDOW_HANDLE).ok(),
            RegisterPowerSettingNotification(hwnd.into(), &GUID_BATTERY_PERCENTAGE_REMAINING, DEVICE_NOTIFY_WINDOW_HANDLE).ok(),
        ];
        let _ = WTSRegisterSessionNotification(hwnd, NOTIFY_FOR_THIS_SESSION);
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, Some(HWND::default()), 0, 0).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        let _ = WTSUnRegisterSessionNotification(hwnd);
        for reg in regs.into_iter().flatten() {
            let _ = UnregisterPowerSettingNotification(reg);
        }
        let _ = DestroyWindow(hwnd);
    }
}

unsafe extern "system" fn power_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    const WM_TIMECHANGE: u32 = 0x001E;
    const WM_POWERBROADCAST: u32 = 0x0218;
    const PBT_APMRESUMESUSPEND: usize = 0x0007;
    const PBT_APMPOWERSTATUSCHANGE: usize = 0x000A;
    const PBT_APMRESUMEAUTOMATIC: usize = 0x0012;
    const PBT_POWERSETTINGCHANGE: usize = 0x8013;
    const WM_WTSSESSION_CHANGE: u32 = 0x02B1;
    const WTS_SESSION_LOGON: usize = 0x5;
    const WTS_SESSION_LOCK: usize = 0x7;
    const WTS_SESSION_UNLOCK: usize = 0x8;

    if msg == WM_TIMECHANGE {
        TIME_CHANGE_GEN.fetch_add(1, Ordering::SeqCst);
        notify_power_listeners();
    } else if msg == WM_POWERBROADCAST {
        match wparam.0 {
            PBT_APMRESUMEAUTOMATIC | PBT_APMRESUMESUSPEND => {
                DISPLAY_OFF.store(false, Ordering::SeqCst);
                RESUME_GEN.fetch_add(1, Ordering::SeqCst);
                notify_power_listeners();
            }
            PBT_APMPOWERSTATUSCHANGE => {
                POWER_GEN.fetch_add(1, Ordering::SeqCst);
                notify_power_listeners();
            }
            PBT_POWERSETTINGCHANGE if lparam.0 != 0 => {
                handle_power_setting(lparam.0 as *const u8);
            }
            _ => {}
        }
    } else if msg == WM_WTSSESSION_CHANGE {
        match wparam.0 {
            WTS_SESSION_LOCK => SESSION_LOCKED.store(true, Ordering::SeqCst),
            WTS_SESSION_UNLOCK | WTS_SESSION_LOGON => {
                SESSION_LOCKED.store(false, Ordering::SeqCst);
                DISPLAY_OFF.store(false, Ordering::SeqCst);
                RESUME_GEN.fetch_add(1, Ordering::SeqCst);
                notify_power_listeners();
            }
            _ => {}
        }
    }
    DefWindowProcW(hwnd, msg, wparam, lparam)
}

unsafe fn handle_power_setting(base: *const u8) {
    let guid = std::ptr::read_unaligned(base.cast::<GUID>());
    let data_len = std::ptr::read_unaligned(base.add(16).cast::<u32>());
    if guid == GUID_SESSION_DISPLAY_STATUS && data_len >= 4 {
        let state = std::ptr::read_unaligned(base.add(20).cast::<u32>());
        DISPLAY_OFF.store(state == 0, Ordering::SeqCst);
        notify_power_listeners();
    } else if guid == GUID_ACDC_POWER_SOURCE || guid == GUID_BATTERY_PERCENTAGE_REMAINING {
        POWER_GEN.fetch_add(1, Ordering::SeqCst);
        notify_power_listeners();
    }
}
