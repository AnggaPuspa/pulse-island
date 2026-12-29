// Pins the overlay window across all Windows virtual desktops via shell COM services.

use std::sync::mpsc::{self, SyncSender};
use std::sync::OnceLock;

enum DesktopCmd {
    Pin(isize),
    Reconnect(isize),
}

static TX: OnceLock<SyncSender<DesktopCmd>> = OnceLock::new();

pub fn start_and_pin(hwnd_raw: isize) {
    if hwnd_raw == 0 {
        return;
    }
    if let Some(tx) = TX.get() {
        let _ = tx.try_send(DesktopCmd::Pin(hwnd_raw));
        return;
    }
    let (tx, rx) = mpsc::sync_channel(8);
    let _ = TX.set(tx);
    #[cfg(windows)]
    std::thread::spawn(move || run_com_loop(rx, hwnd_raw));
    #[cfg(not(windows))]
    let _ = rx;
}

pub fn ensure_pinned(hwnd_raw: isize) {
    if hwnd_raw == 0 {
        return;
    }
    if let Some(tx) = TX.get() {
        let _ = tx.try_send(DesktopCmd::Pin(hwnd_raw));
    }
}

pub fn reconnect(hwnd_raw: isize) {
    if hwnd_raw == 0 {
        return;
    }
    if let Some(tx) = TX.get() {
        let _ = tx.try_send(DesktopCmd::Reconnect(hwnd_raw));
    }
}

#[cfg(windows)]
fn run_com_loop(rx: mpsc::Receiver<DesktopCmd>, initial_hwnd: isize) {
    use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED};
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let mut pinner = ShellPinner::new();
        let _ = pinner.pin(initial_hwnd);
        while let Ok(cmd) = rx.recv() {
            match cmd {
                DesktopCmd::Pin(hwnd) => {
                    let _ = pinner.pin(hwnd);
                }
                DesktopCmd::Reconnect(hwnd) => {
                    pinner.disconnect();
                    let _ = pinner.pin(hwnd);
                }
            }
        }
        pinner.disconnect();
        CoUninitialize();
    }
}

#[cfg(windows)]
struct ShellPinner {
    views: *mut std::ffi::c_void,
    pins: *mut std::ffi::c_void,
}

#[cfg(windows)]
impl ShellPinner {
    fn new() -> Self {
        Self {
            views: std::ptr::null_mut(),
            pins: std::ptr::null_mut(),
        }
    }

    unsafe fn connect(&mut self) -> bool {
        use std::ffi::c_void;
        use windows::core::GUID;
        use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_LOCAL_SERVER};

        if !self.views.is_null() && !self.pins.is_null() {
            return true;
        }
        const CLSID_IMMERSIVE_SHELL: GUID = GUID::from_u128(0xc2f03a33_21f5_47fa_b4bb_156362a2f239);
        const IID_SERVICE_PROVIDER: GUID = GUID::from_u128(0x6d5140c1_7436_11ce_8034_00aa006009fa);
        const IID_APP_VIEW_COLLECTION: GUID = GUID::from_u128(0x1841c6d7_4f9d_42c0_af41_8747538f10e5);
        const SID_PINNED_APPS: GUID = GUID::from_u128(0xb5a399e7_1c87_46b8_88e9_fc5747b171bd);
        const IID_PINNED_APPS: GUID = GUID::from_u128(0x4ce81583_1e4c_4632_a621_07a53543148f);

        let Ok(shell) = CoCreateInstance::<_, windows::core::IUnknown>(
            &CLSID_IMMERSIVE_SHELL,
            None,
            CLSCTX_LOCAL_SERVER,
        ) else {
            return false;
        };
        let mut sp: *mut c_void = std::ptr::null_mut();
        let hr = windows::core::Interface::query(&shell, &IID_SERVICE_PROVIDER, &mut sp);
        if hr.is_err() || sp.is_null() {
            return false;
        }
        let query_service: unsafe extern "system" fn(*mut c_void, *const GUID, *const GUID, *mut *mut c_void) -> i32 =
            std::mem::transmute(vtable_slot(sp, 3));
        let mut views: *mut c_void = std::ptr::null_mut();
        let mut pins: *mut c_void = std::ptr::null_mut();
        let ok1 = query_service(sp, &IID_APP_VIEW_COLLECTION, &IID_APP_VIEW_COLLECTION, &mut views) == 0;
        let ok2 = query_service(sp, &SID_PINNED_APPS, &IID_PINNED_APPS, &mut pins) == 0;
        release(sp);
        if !ok1 || !ok2 || views.is_null() || pins.is_null() {
            release(views);
            release(pins);
            return false;
        }
        self.views = views;
        self.pins = pins;
        true
    }

    unsafe fn pin(&mut self, hwnd_raw: isize) -> bool {
        use std::ffi::c_void;
        if !self.connect() {
            return false;
        }
        // IApplicationViewCollection::GetViewForHwnd is vtable slot 6.
        let get_view: unsafe extern "system" fn(*mut c_void, isize, *mut *mut c_void) -> i32 =
            std::mem::transmute(vtable_slot(self.views, 6));
        let mut view: *mut c_void = std::ptr::null_mut();
        if get_view(self.views, hwnd_raw, &mut view) != 0 || view.is_null() {
            self.disconnect();
            return false;
        }
        // IVirtualDesktopPinnedApps: IsViewPinned = slot 6, PinView = slot 7.
        let is_pinned_fn: unsafe extern "system" fn(*mut c_void, *mut c_void, *mut i32) -> i32 =
            std::mem::transmute(vtable_slot(self.pins, 6));
        let pin_view_fn: unsafe extern "system" fn(*mut c_void, *mut c_void) -> i32 =
            std::mem::transmute(vtable_slot(self.pins, 7));
        let mut pinned: i32 = 0;
        let hr_check = is_pinned_fn(self.pins, view, &mut pinned);
        let ok = if hr_check == 0 && pinned == 0 {
            pin_view_fn(self.pins, view) == 0
        } else {
            hr_check == 0
        };
        release(view);
        if !ok {
            self.disconnect();
        }
        ok
    }

    fn disconnect(&mut self) {
        unsafe {
            release(self.pins);
            release(self.views);
        }
        self.pins = std::ptr::null_mut();
        self.views = std::ptr::null_mut();
    }
}

#[cfg(windows)]
unsafe fn vtable_slot(obj: *mut std::ffi::c_void, index: usize) -> *const std::ffi::c_void {
    let vtable = *(obj as *const *const *const std::ffi::c_void);
    *vtable.add(index)
}

#[cfg(windows)]
unsafe fn release(obj: *mut std::ffi::c_void) {
    if obj.is_null() {
        return;
    }
    let rel: unsafe extern "system" fn(*mut std::ffi::c_void) -> u32 =
        std::mem::transmute(vtable_slot(obj, 2));
    let _ = rel(obj);
}
