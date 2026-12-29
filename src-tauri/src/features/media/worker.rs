use super::snapshot::MediaSnapshot;
use super::smtc::{read_snapshot, send_command};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Mutex, OnceLock};
use std::thread;
use std::time::Duration;
use tauri::{AppHandle, Emitter};

const MEDIA_PLAYING_MS: u64 = 1000;
const MEDIA_IDLE_MS: u64 = 4000;
const MEDIA_COMMAND_WAIT_MS: u64 = 2000;

enum MediaJob {
    Command(String, Sender<Result<(), String>>),
}

fn cache() -> &'static Mutex<MediaSnapshot> {
    static CACHE: OnceLock<Mutex<MediaSnapshot>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(MediaSnapshot::empty()))
}

fn jobs() -> &'static Mutex<Option<Sender<MediaJob>>> {
    static JOBS: OnceLock<Mutex<Option<Sender<MediaJob>>>> = OnceLock::new();
    JOBS.get_or_init(|| Mutex::new(None))
}

fn app_handle() -> &'static Mutex<Option<AppHandle>> {
    static APP: OnceLock<Mutex<Option<AppHandle>>> = OnceLock::new();
    APP.get_or_init(|| Mutex::new(None))
}

pub fn start_media_worker(app: AppHandle) {
    *app_handle().lock().expect("media app") = Some(app);
    let (sender, receiver) = mpsc::channel();
    *jobs().lock().expect("media jobs") = Some(sender);
    thread::spawn(move || run_worker(receiver));
}

pub fn cached_snapshot() -> MediaSnapshot {
    cache().lock().expect("media cache").clone()
}

pub fn run_media_command(action: &str) -> Result<(), String> {
    let (reply_tx, reply_rx) = mpsc::channel();
    let sender = jobs()
        .lock()
        .expect("media jobs")
        .clone()
        .ok_or_else(|| "pekerja media belum siap".to_string())?;
    sender
        .send(MediaJob::Command(action.to_string(), reply_tx))
        .map_err(|_| "pekerja media berhenti".to_string())?;
    reply_rx
        .recv_timeout(Duration::from_millis(MEDIA_COMMAND_WAIT_MS))
        .map_err(|_| "kontrol media tidak merespons".to_string())?
}

fn run_worker(receiver: Receiver<MediaJob>) {
    loop {
        refresh_cache();
        match receiver.recv_timeout(Duration::from_millis(refresh_wait_ms())) {
            Ok(MediaJob::Command(action, reply)) => {
                let result = send_command(&action).map_err(|err| err.message);
                thread::sleep(Duration::from_millis(150));
                refresh_cache();
                let _ = reply.send(result);
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => break,
        }
    }
}

fn refresh_wait_ms() -> u64 {
    if cached_snapshot().playing {
        MEDIA_PLAYING_MS
    } else {
        MEDIA_IDLE_MS
    }
}

fn refresh_cache() {
    let snapshot = read_snapshot();
    let changed = {
        let mut current = cache().lock().expect("media cache");
        let changed = *current != snapshot;
        *current = snapshot;
        changed
    };
    if changed {
        if let Some(app) = app_handle().lock().expect("media app").clone() {
            let _ = app.emit("media-changed", ());
        }
    }
}
