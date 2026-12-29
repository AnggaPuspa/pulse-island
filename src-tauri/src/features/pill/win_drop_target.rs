use tauri::AppHandle;

#[cfg(windows)]
use crate::features::pill::drop_target_rules::needs_drop_target_class;
#[cfg(windows)]
use crate::features::pill::win_drop_com::PillDropTarget;
#[cfg(windows)]
use std::cell::RefCell;
#[cfg(windows)]
use windows::core::{w, BOOL};
#[cfg(windows)]
use windows::Win32::Foundation::{HWND, LPARAM};
#[cfg(windows)]
use windows::Win32::System::Ole::{IDropTarget, RegisterDragDrop, RevokeDragDrop};
#[cfg(windows)]
use windows::Win32::UI::WindowsAndMessaging::{
    EnumChildWindows, GetClassNameW, GetPropW, IsWindow,
};

#[cfg(windows)]
thread_local! {
    static REGISTERED: RefCell<Vec<(HWND, IDropTarget)>> = const { RefCell::new(Vec::new()) };
}

pub fn ensure_drop_targets(app: &AppHandle, root_hwnd: isize) {
    #[cfg(windows)]
    {
        if root_hwnd == 0 {
            return;
        }
        let app_clone = app.clone();
        let _ = app.run_on_main_thread(move || {
            register_missing_children(app_clone, HWND(root_hwnd as *mut _));
        });
    }
    #[cfg(not(windows))]
    {
        let _ = (app, root_hwnd);
    }
}

pub fn revoke_drop_targets() {
    #[cfg(windows)]
    {
        REGISTERED.with(|slot| {
            for (hwnd, _) in slot.borrow_mut().drain(..) {
                if unsafe { IsWindow(Some(hwnd)).as_bool() } {
                    let _ = unsafe { RevokeDragDrop(hwnd) };
                }
            }
        });
    }
}

#[cfg(windows)]
fn register_missing_children(app: AppHandle, root: HWND) {
    if !unsafe { IsWindow(Some(root)).as_bool() } {
        return;
    }
    REGISTERED.with(|slot| {
        slot.borrow_mut()
            .retain(|(hwnd, _)| unsafe { IsWindow(Some(*hwnd)).as_bool() });
    });
    let mut children = Vec::<HWND>::new();
    unsafe extern "system" fn collect_child(hwnd: HWND, lparam: LPARAM) -> BOOL {
        let out = unsafe { &mut *(lparam.0 as *mut Vec<HWND>) };
        let mut class_buf = [0u16; 128];
        let len = unsafe { GetClassNameW(hwnd, &mut class_buf) } as usize;
        if len > 0 {
            let class_name = String::from_utf16_lossy(&class_buf[..len]);
            if needs_drop_target_class(&class_name) {
                out.push(hwnd);
            }
        }
        BOOL(1)
    }
    let ptr = (&mut children as *mut Vec<HWND>) as isize;
    let _ = unsafe { EnumChildWindows(Some(root), Some(collect_child), LPARAM(ptr)) };
    REGISTERED.with(|slot| {
        let mut registered = slot.borrow_mut();
        for child in children {
            let has_prop = !unsafe { GetPropW(child, w!("OleDropTargetInterface")) }
                .0
                .is_null();
            if has_prop {
                continue;
            }
            let target: IDropTarget = PillDropTarget::new(app.clone()).into();
            if unsafe { RegisterDragDrop(child, &target) }.is_ok() {
                registered.push((child, target));
            }
        }
    });
}
