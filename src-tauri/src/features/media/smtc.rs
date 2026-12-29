use super::snapshot::MediaSnapshot;
use crate::app_error::{AppError, AppResult};

#[cfg(windows)]
pub fn read_snapshot() -> MediaSnapshot {
    match read_snapshot_inner() {
        Ok(snapshot) => snapshot,
        Err(_) => MediaSnapshot::empty(),
    }
}

#[cfg(windows)]
pub fn send_command(action: &str) -> AppResult<()> {
    with_session(|session| {
        let operation = match action {
            "toggle" => {
                let info = session.GetPlaybackInfo().map_err(win_err)?;
                let status = info.PlaybackStatus().map_err(win_err)?;
                if status == windows::Media::Control::GlobalSystemMediaTransportControlsSessionPlaybackStatus::Playing {
                    session.TryPauseAsync().map_err(win_err)?
                } else {
                    session.TryPlayAsync().map_err(win_err)?
                }
            }
            "next" => session.TrySkipNextAsync().map_err(win_err)?,
            "previous" => session.TrySkipPreviousAsync().map_err(win_err)?,
            other => return Err(AppError::new(format!("perintah media tidak dikenali: {other}"))),
        };
        let accepted = operation.join().map_err(win_err)?;
        if accepted {
            Ok(())
        } else {
            Err(AppError::new(format!("pemutar menolak perintah media, tombol aktif={}", button_enabled(session, action))))
        }
    })
}

#[cfg(windows)]
fn read_snapshot_inner() -> AppResult<MediaSnapshot> {
    with_session(|session| {
        let props = session
            .TryGetMediaPropertiesAsync()
            .map_err(win_err)?
            .join()
            .map_err(win_err)?;
        let playback = session.GetPlaybackInfo().map_err(win_err)?;
        let timeline = session.GetTimelineProperties().map_err(win_err)?;
        let playing = playback.PlaybackStatus().map_err(win_err)?
            == windows::Media::Control::GlobalSystemMediaTransportControlsSessionPlaybackStatus::Playing;
        let start_ms = ticks_to_ms(timeline.StartTime().map_err(win_err)?.Duration);
        let end_ms = ticks_to_ms(timeline.EndTime().map_err(win_err)?.Duration);
        let duration_ms = end_ms.saturating_sub(start_ms);
        let raw_pos_ms = ticks_to_ms(timeline.Position().map_err(win_err)?.Duration)
            .saturating_sub(start_ms);
        let last_updated_ticks = timeline
            .LastUpdatedTime()
            .map(|dt| dt.UniversalTime)
            .unwrap_or(0);
        let playback_rate = playback
            .PlaybackRate()
            .ok()
            .and_then(|r| r.Value().ok())
            .filter(|r| *r > 0.0 && r.is_finite())
            .unwrap_or(1.0);
        let title = props.Title().map(|value| value.to_string()).unwrap_or_default();
        let artist = props.Artist().map(|value| value.to_string()).unwrap_or_default();
        let track_key = format!("{title}|{artist}");
        let (position_ms, position_updated_at_ms) = super::timeline::resolve_timeline_anchor(
            &track_key,
            playing,
            raw_pos_ms,
            duration_ms,
            last_updated_ticks,
            super::timeline::now_unix_ms(),
        );
        Ok(MediaSnapshot {
            cover_data_url: crate::features::media::cover_cache::cover_for_track(&title, &artist, || read_cover(&props)),
            title,
            artist,
            playing,
            position_ms,
            duration_ms,
            playback_rate,
            position_updated_at_ms,
            has_session: true,
        })
    })
}

#[cfg(windows)]
fn button_enabled(
    session: &windows::Media::Control::GlobalSystemMediaTransportControlsSession,
    action: &str,
) -> bool {
    let Ok(info) = session.GetPlaybackInfo() else { return false };
    let Ok(controls) = info.Controls() else { return false };
    match action {
        "next" => controls.IsNextEnabled().unwrap_or(false),
        "previous" => controls.IsPreviousEnabled().unwrap_or(false),
        _ => controls.IsPlayEnabled().unwrap_or(false),
    }
}

fn with_session<T>(
    work: impl FnOnce(&windows::Media::Control::GlobalSystemMediaTransportControlsSession) -> AppResult<T>,
) -> AppResult<T> {
    init_com();
    let manager = windows::Media::Control::GlobalSystemMediaTransportControlsSessionManager::RequestAsync()
        .map_err(win_err)?
        .join()
        .map_err(win_err)?;
    let session = crate::features::media::session_pick::active_session(&manager)?;
    work(&session)
}

#[cfg(windows)]
fn read_cover(
    props: &windows::Media::Control::GlobalSystemMediaTransportControlsSessionMediaProperties,
) -> Option<String> {
    let thumbnail = props.Thumbnail().ok()?;
    let stream = thumbnail.OpenReadAsync().ok()?.join().ok()?;
    let size = stream.Size().ok()? as usize;
    if size == 0 || size > 2_000_000 {
        return None;
    }
    let reader = windows::Storage::Streams::DataReader::CreateDataReader(&stream).ok()?;
    reader.LoadAsync(size as u32).ok()?.join().ok()?;
    let mut buffer = vec![0u8; size];
    reader.ReadBytes(&mut buffer).ok()?;
    Some(format!("data:image/jpeg;base64,{}", base64::Engine::encode(&base64::engine::general_purpose::STANDARD, buffer)))
}

#[cfg(windows)]
fn ticks_to_ms(ticks: i64) -> u64 {
    (ticks.max(0) as u64) / 10_000
}

#[cfg(windows)]
fn init_com() {
    unsafe {
        let result = windows::Win32::System::Com::CoInitializeEx(
            None,
            windows::Win32::System::Com::COINIT_MULTITHREADED,
        );
        if result.is_err() {
            let _ = windows::Win32::System::Com::CoInitializeEx(
                None,
                windows::Win32::System::Com::COINIT_APARTMENTTHREADED,
            );
        }
    }
}

#[cfg(windows)]
fn win_err(err: windows::core::Error) -> AppError {
    AppError::new(err.to_string())
}

#[cfg(not(windows))]
pub fn read_snapshot() -> MediaSnapshot {
    MediaSnapshot::empty()
}

#[cfg(not(windows))]
pub fn send_command(_action: &str) -> AppResult<()> {
    Ok(())
}
