use std::sync::atomic::{AtomicBool, Ordering};
use tauri::{AppHandle, Manager};

static LAST_LOW: AtomicBool = AtomicBool::new(true);
static APPLIED: AtomicBool = AtomicBool::new(false);

pub fn sync_memory_for_phase(app: &AppHandle, phase: &str) {
    let low = wants_low_memory(phase);
    if APPLIED.load(Ordering::SeqCst) && LAST_LOW.load(Ordering::SeqCst) == low {
        return;
    }
    apply_memory_level(app, low);
}

pub fn prefer_idle_memory(app: &AppHandle) {
    apply_memory_level(app, true);
}

fn wants_low_memory(phase: &str) -> bool {
    phase == "idle" || phase == "compact" || phase == "hidden"
}

#[cfg(windows)]
fn apply_memory_level(app: &AppHandle, low: bool) {
    let Some(window) = app.get_webview_window("main") else {
        return;
    };
    let _ = window.with_webview(move |webview| match set_controller_memory(&webview.controller(), low) {
        Ok(()) => {
            LAST_LOW.store(low, Ordering::SeqCst);
            APPLIED.store(true, Ordering::SeqCst);
        }
        Err(error) => {
            APPLIED.store(false, Ordering::SeqCst);
            eprintln!("[pulse-island] target memori WebView gagal: {error}");
        }
    });
}

#[cfg(windows)]
fn set_controller_memory(
    controller: &webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2Controller,
    low: bool,
) -> Result<(), String> {
    use webview2_com::Microsoft::Web::WebView2::Win32::{
        ICoreWebView2_19, COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW,
        COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL,
    };
    use windows_core::Interface;
    let core = unsafe { controller.CoreWebView2() }.map_err(|err| err.to_string())?;
    let core19 = core.cast::<ICoreWebView2_19>().map_err(|err| err.to_string())?;
    let level = if low {
        COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW
    } else {
        COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL
    };
    unsafe { core19.SetMemoryUsageTargetLevel(level) }.map_err(|err| err.to_string())
}

#[cfg(not(windows))]
fn apply_memory_level(_app: &AppHandle, _low: bool) {}
