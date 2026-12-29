use std::sync::atomic::{AtomicBool, Ordering};

static LAST_CLICK_THROUGH: AtomicBool = AtomicBool::new(false);

#[cfg(windows)]
pub fn apply_overlay_style(hwnd_raw: isize, no_activate: bool) {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::WindowsAndMessaging::{
        GetWindowLongPtrW, SetWindowLongPtrW, SetWindowPos, GWL_EXSTYLE, HWND_TOPMOST,
        SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, WS_EX_APPWINDOW, WS_EX_NOACTIVATE,
        WS_EX_TOOLWINDOW, WS_EX_TOPMOST,
    };
    unsafe {
        let hwnd = HWND(hwnd_raw as *mut _);
        let current = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        let mut next = (current | WS_EX_TOOLWINDOW.0 as isize | WS_EX_TOPMOST.0 as isize)
            & !(WS_EX_APPWINDOW.0 as isize);
        if no_activate {
            next |= WS_EX_NOACTIVATE.0 as isize;
        } else {
            next &= !(WS_EX_NOACTIVATE.0 as isize);
        }
        if current != next {
            SetWindowLongPtrW(hwnd, GWL_EXSTYLE, next);
            let _ = SetWindowPos(
                hwnd,
                Some(HWND_TOPMOST),
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_FRAMECHANGED,
            );
        }
    }
}

#[cfg(windows)]
pub fn raise_topmost(hwnd_raw: isize) -> bool {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::WindowsAndMessaging::{
        SetWindowPos, HWND_TOPMOST, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
    };
    if hwnd_raw == 0 {
        return false;
    }
    unsafe {
        SetWindowPos(
            HWND(hwnd_raw as *mut _),
            Some(HWND_TOPMOST),
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
        )
        .is_ok()
    }
}

#[cfg(windows)]
pub fn set_click_through(hwnd_raw: isize, enabled: bool) {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::WindowsAndMessaging::{
        GetWindowLongPtrW, SetWindowLongPtrW, GWL_EXSTYLE, WS_EX_TRANSPARENT,
    };
    if hwnd_raw == 0 {
        return;
    }
    if LAST_CLICK_THROUGH.swap(enabled, Ordering::SeqCst) == enabled {
        return;
    }
    unsafe {
        let hwnd = HWND(hwnd_raw as *mut _);
        let current = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        let next = if enabled {
            current | WS_EX_TRANSPARENT.0 as isize
        } else {
            current & !(WS_EX_TRANSPARENT.0 as isize)
        };
        if current != next {
            SetWindowLongPtrW(hwnd, GWL_EXSTYLE, next);
        }
    }
}

#[cfg(windows)]
pub fn hide_resize_borders(hwnd_raw: isize) {
    use windows::core::w;
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::WindowsAndMessaging::{
        FindWindowExW, SetWindowPos, ShowWindow, HWND_BOTTOM, SWP_HIDEWINDOW, SWP_NOACTIVATE,
        SWP_NOMOVE, SWP_NOSIZE, SW_HIDE,
    };
    unsafe {
        let parent = HWND(hwnd_raw as *mut _);
        if let Ok(child) = FindWindowExW(
            Some(parent),
            None,
            w!("TAURI_DRAG_RESIZE_BORDERS"),
            w!("TAURI_DRAG_RESIZE_WINDOW"),
        ) {
            let _ = ShowWindow(child, SW_HIDE);
            let _ = SetWindowPos(
                child,
                Some(HWND_BOTTOM),
                0,
                0,
                0,
                0,
                SWP_HIDEWINDOW | SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
            );
        }
    }
}

#[cfg(windows)]
pub fn apply_round_region(hwnd_raw: isize, width: i32, height: i32, radius: i32) {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::Graphics::Gdi::{CreateRoundRectRgn, SetWindowRgn};
    unsafe {
        let hwnd = HWND(hwnd_raw as *mut _);
        let region = CreateRoundRectRgn(0, 0, width + 1, height + 1, radius, radius);
        let _ = SetWindowRgn(hwnd, Some(region), true);
    }
}

#[cfg(windows)]
pub fn apply_notch_region(hwnd_raw: isize, width: i32, height: i32, radius: i32) {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::Graphics::Gdi::{
        CombineRgn, CreateRectRgn, CreateRoundRectRgn, DeleteObject, SetWindowRgn, RGN_AND,
    };
    unsafe {
        let hwnd = HWND(hwnd_raw as *mut _);
        let round = CreateRoundRectRgn(0, -radius, width + 1, height + 1, radius, radius);
        let clip = CreateRectRgn(0, 0, width + 1, height + 1);
        let dst = CreateRectRgn(0, 0, 0, 0);
        CombineRgn(Some(dst), Some(round), Some(clip), RGN_AND);
        let _ = DeleteObject(round.into());
        let _ = DeleteObject(clip.into());
        let _ = SetWindowRgn(hwnd, Some(dst), true);
    }
}

#[cfg(not(windows))]
pub fn apply_overlay_style(_hwnd_raw: isize, _no_activate: bool) {}

#[cfg(not(windows))]
pub fn raise_topmost(_hwnd_raw: isize) -> bool {
    false
}

#[cfg(not(windows))]
pub fn set_click_through(_hwnd_raw: isize, enabled: bool) {
    LAST_CLICK_THROUGH.store(enabled, Ordering::SeqCst);
}

#[cfg(not(windows))]
pub fn apply_round_region(_hwnd_raw: isize, _width: i32, _height: i32, _radius: i32) {}

#[cfg(not(windows))]
pub fn apply_notch_region(_hwnd_raw: isize, _width: i32, _height: i32, _radius: i32) {}

#[cfg(not(windows))]
pub fn hide_resize_borders(_hwnd_raw: isize) {}
