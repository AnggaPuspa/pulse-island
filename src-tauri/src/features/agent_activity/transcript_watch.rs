use super::pending::PendingBroker;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

pub struct TranscriptWatcher {
    stop: Arc<AtomicBool>,
}

impl Drop for TranscriptWatcher {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
    }
}

pub fn watch_claude_transcript(
    path: String,
    request_id: String,
    broker: Arc<PendingBroker>,
    on_cancelled: impl Fn() + Send + 'static,
) -> Option<TranscriptWatcher> {
    let pb = PathBuf::from(path);
    if !pb.is_file() {
        return None;
    }
    let start_len = std::fs::metadata(&pb).ok()?.len();
    let stop = Arc::new(AtomicBool::new(false));
    let flag = Arc::clone(&stop);

    std::thread::spawn(move || {
        let mut offset = start_len;
        while !flag.load(Ordering::SeqCst) {
            std::thread::sleep(Duration::from_millis(500));
            if flag.load(Ordering::SeqCst) {
                break;
            }
            let Ok(meta) = std::fs::metadata(&pb) else {
                break;
            };
            if meta.len() <= offset {
                continue;
            }
            let Ok(mut file) = File::open(&pb) else {
                break;
            };
            if file.seek(SeekFrom::Start(offset)).is_err() {
                break;
            }
            let mut buf = String::new();
            let _ = file.read_to_string(&mut buf);
            offset = meta.len();
            if transcript_shows_resolution(&buf) {
                if broker.resolve(&request_id, None).is_some() {
                    on_cancelled();
                }
                break;
            }
        }
    });
    Some(TranscriptWatcher { stop })
}

fn transcript_shows_resolution(chunk: &str) -> bool {
    let lower = chunk.to_lowercase();
    lower.contains("\"tool_result\"")
        || lower.contains("request interrupted by user")
        || lower.contains("user doesn't want to proceed")
        || lower.contains("\"is_error\":true")
}

#[cfg(test)]
mod tests {
    use super::transcript_shows_resolution;

    #[test]
    fn detects_user_answer_or_interruption_in_transcript_tail() {
        assert!(transcript_shows_resolution("{\"type\":\"tool_result\",\"content\":\"ok\"}"));
        assert!(transcript_shows_resolution("Request interrupted by user for tool use"));
        assert!(!transcript_shows_resolution("{\"type\":\"assistant\",\"text\":\"waiting\"}"));
    }
}
