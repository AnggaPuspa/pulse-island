#[cfg(windows)]
#[repr(C)]
struct AccentPolicy {
    accent_state: i32,
    accent_flags: i32,
    gradient_color: u32,
    animation_id: i32,
}

#[cfg(windows)]
#[repr(C)]
pub struct WindowCompositionAttributeData {
    attribute: i32,
    data: *mut std::ffi::c_void,
    size_of_data: usize,
}

#[cfg(windows)]
const WCA_ACCENT_POLICY: i32 = 19;
#[cfg(windows)]
const ACCENT_DISABLED: i32 = 0;
#[cfg(windows)]
const ACCENT_ENABLE_TRANSPARENTGRADIENT: i32 = 2;
#[cfg(windows)]
const ACCENT_FLAG_DRAW_ALL: i32 = 2;
#[cfg(windows)]
const WM_DWMCOMPOSITIONCHANGED: u32 = 0x031E;

#[cfg(windows)]
pub type SetCompositionFn =
    unsafe extern "system" fn(windows::Win32::Foundation::HWND, *mut WindowCompositionAttributeData) -> i32;

#[cfg(windows)]
pub fn resolve_composition_fn() -> Option<SetCompositionFn> {
    use windows::core::{s, w};
    use windows::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
    unsafe {
        let user32 = GetModuleHandleW(w!("user32.dll")).ok()?;
        let proc = GetProcAddress(user32, s!("SetWindowCompositionAttribute"))?;
        Some(std::mem::transmute::<_, SetCompositionFn>(proc))
    }
}

#[cfg(windows)]
pub fn apply_accent(
    set_attr: SetCompositionFn,
    hwnd: windows::Win32::Foundation::HWND,
    transparent: bool,
) -> bool {
    use windows::Win32::Foundation::{LPARAM, WPARAM};
    use windows::Win32::UI::WindowsAndMessaging::PostMessageW;

    let mut policy = if transparent {
        AccentPolicy {
            accent_state: ACCENT_ENABLE_TRANSPARENTGRADIENT,
            accent_flags: ACCENT_FLAG_DRAW_ALL,
            gradient_color: 0x0000_0000,
            animation_id: 0,
        }
    } else {
        AccentPolicy {
            accent_state: ACCENT_DISABLED,
            accent_flags: 0,
            gradient_color: 0,
            animation_id: 0,
        }
    };
    let mut data = WindowCompositionAttributeData {
        attribute: WCA_ACCENT_POLICY,
        data: (&mut policy as *mut AccentPolicy).cast(),
        size_of_data: std::mem::size_of::<AccentPolicy>(),
    };
    unsafe {
        let ok = set_attr(hwnd, &mut data) != 0;
        if !transparent {
            let _ = PostMessageW(Some(hwnd), WM_DWMCOMPOSITIONCHANGED, WPARAM(0), LPARAM(0));
        }
        ok
    }
}
