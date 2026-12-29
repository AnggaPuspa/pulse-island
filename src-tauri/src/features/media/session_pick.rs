#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SessionHint {
    pub id: String,
    pub playing: bool,
}

pub fn choose_session_id(
    sessions: &[SessionHint],
    current_id: Option<&str>,
    last_id: Option<&str>,
) -> Option<String> {
    if sessions.is_empty() {
        return None;
    }
    if let Some(held_id) = last_id {
        if let Some(held) = sessions.iter().find(|session| session.id == held_id) {
            if should_follow_current(held, current_id, sessions) {
                return current_id.map(str::to_string);
            }
            return Some(held.id.clone());
        }
    }
    fallback_session_id(sessions, current_id)
}

fn should_follow_current(
    held: &SessionHint,
    current_id: Option<&str>,
    sessions: &[SessionHint],
) -> bool {
    let Some(current) = current_id else {
        return false;
    };
    if current == held.id || !held.playing {
        return false;
    }
    sessions
        .iter()
        .any(|session| session.id == current && session.playing)
}

fn fallback_session_id(sessions: &[SessionHint], current_id: Option<&str>) -> Option<String> {
    if let Some(current) = current_id {
        if sessions.iter().any(|session| session.id == current) {
            return Some(current.to_string());
        }
    }
    sessions
        .iter()
        .find(|session| session.playing)
        .or_else(|| sessions.first())
        .map(|session| session.id.clone())
}

#[cfg(windows)]
pub fn active_session(
    manager: &windows::Media::Control::GlobalSystemMediaTransportControlsSessionManager,
) -> crate::app_error::AppResult<windows::Media::Control::GlobalSystemMediaTransportControlsSession> {
    use crate::app_error::AppError;
    let hints = list_hints(manager);
    let current_id = manager
        .GetCurrentSession()
        .ok()
        .and_then(|session| session_id(&session));
    let last_id = last_session_id();
    let chosen = choose_session_id(&hints, current_id.as_deref(), last_id.as_deref())
        .ok_or_else(|| AppError::new("tidak ada sesi media"))?;
    store_session_id(&chosen);
    find_session(manager, &chosen).ok_or_else(|| AppError::new("sesi media terpilih hilang"))
}

#[cfg(windows)]
fn list_hints(
    manager: &windows::Media::Control::GlobalSystemMediaTransportControlsSessionManager,
) -> Vec<SessionHint> {
    let Ok(sessions) = manager.GetSessions() else {
        return Vec::new();
    };
    let Ok(count) = sessions.Size() else {
        return Vec::new();
    };
    let mut hints = Vec::new();
    for index in 0..count {
        let Ok(session) = sessions.GetAt(index) else {
            continue;
        };
        let Some(id) = session_id(&session) else {
            continue;
        };
        hints.push(SessionHint {
            id,
            playing: session_playing(&session),
        });
    }
    hints
}

#[cfg(windows)]
fn find_session(
    manager: &windows::Media::Control::GlobalSystemMediaTransportControlsSessionManager,
    chosen: &str,
) -> Option<windows::Media::Control::GlobalSystemMediaTransportControlsSession> {
    let sessions = manager.GetSessions().ok()?;
    let count = sessions.Size().ok()?;
    for index in 0..count {
        let session = sessions.GetAt(index).ok()?;
        if session_id(&session).as_deref() == Some(chosen) {
            return Some(session);
        }
    }
    manager.GetCurrentSession().ok()
}

#[cfg(windows)]
fn session_id(
    session: &windows::Media::Control::GlobalSystemMediaTransportControlsSession,
) -> Option<String> {
    session
        .SourceAppUserModelId()
        .ok()
        .map(|value| value.to_string())
        .filter(|value| !value.is_empty())
}

#[cfg(windows)]
fn session_playing(
    session: &windows::Media::Control::GlobalSystemMediaTransportControlsSession,
) -> bool {
    session
        .GetPlaybackInfo()
        .ok()
        .and_then(|info| info.PlaybackStatus().ok())
        .is_some_and(|status| {
            status
                == windows::Media::Control::GlobalSystemMediaTransportControlsSessionPlaybackStatus::Playing
        })
}

#[cfg(windows)]
fn last_session_id() -> Option<String> {
    last_session().lock().expect("media session").clone()
}

#[cfg(windows)]
fn store_session_id(id: &str) {
    *last_session().lock().expect("media session") = Some(id.to_string());
}

#[cfg(windows)]
fn last_session() -> &'static std::sync::Mutex<Option<String>> {
    static LAST_SESSION: std::sync::OnceLock<std::sync::Mutex<Option<String>>> =
        std::sync::OnceLock::new();
    LAST_SESSION.get_or_init(|| std::sync::Mutex::new(None))
}

#[cfg(test)]
mod tests {
    use super::{choose_session_id, SessionHint};

    fn hint(id: &str, playing: bool) -> SessionHint {
        SessionHint {
            id: id.to_string(),
            playing,
        }
    }

    #[test]
    fn keeps_paused_session_when_another_player_is_current() {
        let sessions = [hint("Chrome", true), hint("pulse-smtc-player.exe", false)];
        let chosen = choose_session_id(&sessions, Some("Chrome"), Some("pulse-smtc-player.exe"));
        assert_eq!(chosen.as_deref(), Some("pulse-smtc-player.exe"));
    }

    #[test]
    fn follows_a_new_playing_session_while_held_session_is_playing() {
        let sessions = [hint("Chrome", true), hint("pulse-smtc-player.exe", true)];
        let chosen = choose_session_id(&sessions, Some("pulse-smtc-player.exe"), Some("Chrome"));
        assert_eq!(chosen.as_deref(), Some("pulse-smtc-player.exe"));
    }

    #[test]
    fn falls_back_to_current_when_held_session_ends() {
        let sessions = [hint("Chrome", true)];
        let chosen = choose_session_id(&sessions, Some("Chrome"), Some("pulse-smtc-player.exe"));
        assert_eq!(chosen.as_deref(), Some("Chrome"));
    }
}
