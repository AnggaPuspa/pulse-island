use crate::features::clipboard::capture::read_clipboard_item;
use crate::features::pill::{display_power, fullscreen::is_fullscreen_busy, topmost_guard, virtual_desktop, window_style};
use crate::features::quick_note::credentials::load_second_brain_token;
use crate::features::quick_note::offline_queue::{discard_sent, load_queue};
use crate::features::quick_note::second_brain::retain_note;
use crate::features::service_status::health::check_services;
use crate::features::settings::store::load_settings;
use crate::features::taskbar;
use crate::AppState;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager};

static LAST_FULLSCREEN: AtomicBool = AtomicBool::new(false);

const LOCAL_LOOP_SLEEP_MS: u64 = 1000;
const FALLBACK_GUARD_MS: u128 = 5_000;
const STATUS_INTERVAL_MS: u128 = 90_000;
const QUEUE_INTERVAL_MS: u128 = 5_000;

pub fn start_background_jobs(app: AppHandle) {
    let local_app = app.clone();
    thread::spawn(move || run_local_loop(local_app));
    thread::spawn(move || run_network_loop(app));
}

fn run_local_loop(app: AppHandle) {
    let mut last_guard = Instant::now();
    loop {
        if !display_power::is_unseen() {
            let fullscreen_app = app.clone();
            let _ = app.run_on_main_thread(move || tick_fullscreen(&fullscreen_app));
            if last_guard.elapsed().as_millis() >= FALLBACK_GUARD_MS {
                run_guard_fallback(&app);
                last_guard = Instant::now();
            }
        }
        capture_clipboard_if_needed(&app);
        thread::sleep(Duration::from_millis(LOCAL_LOOP_SLEEP_MS));
    }
}

fn run_guard_fallback(app: &AppHandle) {
    let Some(state) = app.try_state::<AppState>() else {
        return;
    };
    let hwnd = *state.pill_hwnd.lock().expect("hwnd");
    if hwnd != 0 {
        let no_activate = !crate::features::pill::activate::allow_activate();
        window_style::apply_overlay_style(hwnd, no_activate);
        topmost_guard::check_and_restore(hwnd);
        crate::features::pill::pointer_state::sync_from_hwnd(hwnd);
        virtual_desktop::ensure_pinned(hwnd);
    }
    let phase = state.overlay_phase.lock().expect("overlay").clone();
    crate::features::pill::memory::sync_memory_for_phase(app, &phase);
    let settings = load_settings(app);
    taskbar::reapply_if_enabled(settings.transparent_taskbar);
}

fn run_network_loop(app: AppHandle) {
    let mut last_status: Option<Instant> = None;
    let mut last_queue = Instant::now();
    loop {
        if last_queue.elapsed().as_millis() >= QUEUE_INTERVAL_MS {
            flush_queue(&app);
            last_queue = Instant::now();
        }
        let status_due = last_status
            .map(|instant| instant.elapsed().as_millis() >= STATUS_INTERVAL_MS)
            .unwrap_or(true);
        if status_due {
            refresh_status(&app);
            last_status = Some(Instant::now());
        }
        thread::sleep(Duration::from_millis(QUEUE_INTERVAL_MS as u64));
    }
}

pub(crate) fn tick_fullscreen(app: &AppHandle) {
    let fullscreen = is_fullscreen_busy();
    let fs_changed = LAST_FULLSCREEN.swap(fullscreen, Ordering::SeqCst) != fullscreen;
    if fs_changed {
        let _ = app.emit("fullscreen-changed", fullscreen);
    }
    if !crate::features::pill::placement::is_pill_ready() {
        return;
    }
    let Some(window) = app.get_webview_window("main") else {
        return;
    };
    let settings = load_settings(app);
    let should_hide = fullscreen || settings.do_not_disturb;
    let visible = window.is_visible().unwrap_or(true);
    if fs_changed || (should_hide && visible) || (!should_hide && !visible) {
        crate::features::pill::appbar::sync_for_window(&window, &settings, fullscreen);
    }
    if should_hide && visible {
        let _ = window.hide();
        crate::features::pill::pointer_state::set_visible(false);
        return;
    }
    if !should_hide && !visible {
        let _ = window.show();
        if let Ok(hwnd) = window.hwnd() {
            window_style::apply_overlay_style(hwnd.0 as isize, true);
            window_style::raise_topmost(hwnd.0 as isize);
            virtual_desktop::ensure_pinned(hwnd.0 as isize);
        }
        crate::features::pill::pointer_state::sync_from_window(&window);
    }
    crate::features::pill::rehome::rehome_if_needed(app);
}

fn capture_clipboard_if_needed(app: &AppHandle) {
    let dirty = crate::features::clipboard::listen::take_clipboard_dirty();
    if !crate::features::clipboard::listen::clipboard_poll_fallback() && !dirty {
        return;
    }
    if capture_clipboard(app) {
        let _ = app.emit("clipboard-changed", ());
    }
    if dirty && crate::features::clipboard::listen::clipboard_unavailable() {
        crate::features::clipboard::listen::mark_clipboard_dirty();
    }
}

fn capture_clipboard(app: &AppHandle) -> bool {
    if !load_settings(app).modules.clipboard {
        return false;
    }
    let Some(state) = app.try_state::<AppState>() else {
        return false;
    };
    let Some(item) = read_clipboard_item(app) else {
        return false;
    };
    let stored = state.clipboard.push(item);
    if stored {
        crate::features::clipboard::image_store::prune_unreferenced_images(app, &state.clipboard.items());
    }
    stored
}

fn refresh_status(app: &AppHandle) {
    let settings = load_settings(app);
    let next = check_services(
        &settings.status_second_brain_url,
        &settings.status_drive_url,
        &settings.status_reminder_url,
    );
    if let Some(state) = app.try_state::<AppState>() {
        *state.services.lock().expect("services") = next;
    }
}

fn flush_queue(app: &AppHandle) {
    let settings = load_settings(app);
    if settings.second_brain_url.trim().is_empty() {
        return;
    }
    let token = load_second_brain_token();
    let sent = sent_note_ids(app, &settings.second_brain_url, &token);
    if sent.is_empty() {
        return;
    }
    let _ = discard_sent(app, &sent);
}

fn sent_note_ids(app: &AppHandle, api_url: &str, token: &str) -> Vec<String> {
    load_queue(app)
        .into_iter()
        .filter(|note| retain_note(api_url, token, &note.bank_id, &note.content).is_ok())
        .map(|note| note.id)
        .collect()
}
