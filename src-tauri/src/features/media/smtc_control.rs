use crate::app_error::{AppError, AppResult};

pub fn friendly_source_app(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    let before_bang = trimmed.split('!').next().unwrap_or(trimmed);
    let last_seg = before_bang
        .rsplit(|c| c == '\\' || c == '/')
        .next()
        .unwrap_or(before_bang);
    let no_ext = last_seg.strip_suffix(".exe").or_else(|| last_seg.strip_suffix(".EXE")).unwrap_or(last_seg);
    let lower = no_ext.to_lowercase();
    if lower.contains("chrome") {
        return "Chrome".into();
    }
    if lower.contains("msedge") || lower.contains("edge") {
        return "Edge".into();
    }
    if lower.contains("firefox") {
        return "Firefox".into();
    }
    if lower.contains("spotify") {
        return "Spotify".into();
    }
    if lower.contains("brave") {
        return "Brave".into();
    }
    no_ext.split('_').next().unwrap_or(no_ext).to_string()
}

#[cfg(windows)]
pub fn send_session_command(
    session: &windows::Media::Control::GlobalSystemMediaTransportControlsSession,
    action: &str,
) -> AppResult<()> {
    match action {
        "toggle" => toggle_session(session),
        "next" => {
            let ok = session.TrySkipNextAsync().and_then(|op| op.join()).map_err(|e| AppError::new(e.to_string()))?;
            if ok { Ok(()) } else { Err(AppError::new("Pemutar menolak perintah berikutnya.")) }
        }
        "previous" => {
            let ok = session.TrySkipPreviousAsync().and_then(|op| op.join()).map_err(|e| AppError::new(e.to_string()))?;
            if ok { Ok(()) } else { Err(AppError::new("Pemutar menolak perintah sebelumnya.")) }
        }
        other => Err(AppError::new(format!("perintah media tidak dikenali: {other}"))),
    }
}

#[cfg(windows)]
fn toggle_session(
    session: &windows::Media::Control::GlobalSystemMediaTransportControlsSession,
) -> AppResult<()> {
    use std::time::Duration;
    use windows::Media::Control::GlobalSystemMediaTransportControlsSessionPlaybackStatus as Status;

    let info = session.GetPlaybackInfo().map_err(|e| AppError::new(e.to_string()))?;
    let controls = info.Controls().ok();
    let playing = info.PlaybackStatus().map_err(|e| AppError::new(e.to_string()))? == Status::Playing;

    if playing {
        if controls.as_ref().and_then(|c| c.IsPauseEnabled().ok()).unwrap_or(true) {
            let _ = session.TryPauseAsync().and_then(|op| op.join());
            std::thread::sleep(Duration::from_millis(120));
            if !is_playing(session) {
                return Ok(());
            }
        }
        if controls.as_ref().and_then(|c| c.IsPlayPauseToggleEnabled().ok()).unwrap_or(true) {
            let _ = session.TryTogglePlayPauseAsync().and_then(|op| op.join());
            std::thread::sleep(Duration::from_millis(120));
            if !is_playing(session) {
                return Ok(());
            }
        }
        if controls.as_ref().and_then(|c| c.IsStopEnabled().ok()).unwrap_or(false) {
            let _ = session.TryStopAsync().and_then(|op| op.join());
            std::thread::sleep(Duration::from_millis(120));
            if !is_playing(session) {
                return Ok(());
            }
        }
        return Err(AppError::new("Pemutar tidak merespons perintah jeda."));
    }

    if session.TryPlayAsync().and_then(|op| op.join()).unwrap_or(false) {
        return Ok(());
    }
    if session.TryTogglePlayPauseAsync().and_then(|op| op.join()).unwrap_or(false) {
        return Ok(());
    }
    Err(AppError::new("Pemutar tidak merespons perintah putar."))
}

#[cfg(windows)]
fn is_playing(session: &windows::Media::Control::GlobalSystemMediaTransportControlsSession) -> bool {
    use windows::Media::Control::GlobalSystemMediaTransportControlsSessionPlaybackStatus as Status;
    session
        .GetPlaybackInfo()
        .ok()
        .and_then(|info| info.PlaybackStatus().ok())
        .is_some_and(|st| st == Status::Playing)
}

#[cfg(test)]
mod tests {
    use super::friendly_source_app;

    #[test]
    fn cleans_app_user_model_ids_to_readable_names() {
        assert_eq!(friendly_source_app("Chrome"), "Chrome");
        assert_eq!(friendly_source_app("chrome.exe"), "Chrome");
        assert_eq!(friendly_source_app("SpotifyAB.SpotifyMusic_zpdnekdrzrea0!Spotify"), "Spotify");
        assert_eq!(friendly_source_app("MSEdge"), "Edge");
        assert_eq!(friendly_source_app(""), "");
    }
}
