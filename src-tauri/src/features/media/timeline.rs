use std::sync::Mutex;

const EPOCH_DIFF_TICKS: i64 = 116_444_736_000_000_000;
const FUTURE_SKEW_MS: i64 = 5_000;

#[derive(Debug, Clone, PartialEq, Eq)]
struct FallbackAnchor {
    track_key: String,
    playing: bool,
    raw_pos_ms: u64,
    anchor_ms: i64,
}

static FALLBACK_ANCHOR: Mutex<Option<FallbackAnchor>> = Mutex::new(None);

pub fn filetime_100ns_to_unix_ms(ticks: i64) -> Option<i64> {
    if ticks <= EPOCH_DIFF_TICKS {
        return None;
    }
    Some((ticks - EPOCH_DIFF_TICKS) / 10_000)
}

pub fn now_unix_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

pub fn resolve_timeline_anchor(
    track_key: &str,
    playing: bool,
    raw_pos_ms: u64,
    duration_ms: u64,
    last_updated_ticks: i64,
    now_ms: i64,
) -> (u64, i64) {
    let clamped_pos = clamp_to_duration(raw_pos_ms, duration_ms);
    if let Some(ts) = filetime_100ns_to_unix_ms(last_updated_ticks) {
        if ts <= now_ms.saturating_add(FUTURE_SKEW_MS) {
            return (clamped_pos, ts);
        }
    }
    let mut guard = FALLBACK_ANCHOR.lock().expect("media fallback anchor");
    if let Some(existing) = guard.as_ref() {
        if existing.track_key == track_key
            && existing.playing == playing
            && existing.raw_pos_ms == raw_pos_ms
        {
            return (clamped_pos, existing.anchor_ms);
        }
    }
    *guard = Some(FallbackAnchor {
        track_key: track_key.to_string(),
        playing,
        raw_pos_ms,
        anchor_ms: now_ms,
    });
    (clamped_pos, now_ms)
}

#[allow(dead_code)]
pub fn estimate_position_ms(
    base_pos_ms: u64,
    duration_ms: u64,
    updated_at_ms: i64,
    playback_rate: f64,
    playing: bool,
    now_ms: i64,
) -> u64 {
    if !playing || updated_at_ms <= 0 {
        return clamp_to_duration(base_pos_ms, duration_ms);
    }
    let rate = if playback_rate > 0.0 && playback_rate.is_finite() {
        playback_rate
    } else {
        1.0
    };
    let elapsed_ms = now_ms.saturating_sub(updated_at_ms).max(0) as f64;
    let estimated = base_pos_ms.saturating_add((elapsed_ms * rate).round() as u64);
    clamp_to_duration(estimated, duration_ms)
}

fn clamp_to_duration(pos_ms: u64, duration_ms: u64) -> u64 {
    if duration_ms > 0 {
        pos_ms.min(duration_ms)
    } else {
        pos_ms
    }
}

#[cfg(test)]
mod tests {
    use super::{
        estimate_position_ms, filetime_100ns_to_unix_ms, resolve_timeline_anchor, EPOCH_DIFF_TICKS,
    };

    #[test]
    fn converts_filetime_and_rejects_zero_or_epoch() {
        assert_eq!(filetime_100ns_to_unix_ms(0), None);
        assert_eq!(filetime_100ns_to_unix_ms(EPOCH_DIFF_TICKS), None);
        assert_eq!(filetime_100ns_to_unix_ms(EPOCH_DIFF_TICKS + 1_234 * 10_000), Some(1_234));
    }

    #[test]
    fn extrapolates_chrome_static_zero_position_using_last_updated_time() {
        let base_unix = 1_700_000_000_000i64;
        let ticks = EPOCH_DIFF_TICKS + base_unix * 10_000;
        let (pos, anchor) = resolve_timeline_anchor(
            "yt|porter",
            true,
            0,
            202_000,
            ticks,
            base_unix + 45_000,
        );
        assert_eq!(pos, 0);
        assert_eq!(anchor, base_unix);
        assert_eq!(
            estimate_position_ms(pos, 202_000, anchor, 1.0, true, base_unix + 45_000),
            45_000
        );
        assert_eq!(
            estimate_position_ms(pos, 202_000, anchor, 1.5, true, base_unix + 10_000),
            15_000
        );
        assert_eq!(
            estimate_position_ms(12_000, 202_000, anchor, 1.0, false, base_unix + 45_000),
            12_000
        );
        assert_eq!(
            estimate_position_ms(pos, 202_000, anchor, 1.0, true, base_unix + 300_000),
            202_000
        );
    }

    #[test]
    fn keeps_fallback_anchor_stable_when_last_updated_time_is_zero() {
        let (p1, a1) = resolve_timeline_anchor("fallback|a", true, 0, 100_000, 0, 10_000);
        let (p2, a2) = resolve_timeline_anchor("fallback|a", true, 0, 100_000, 0, 14_000);
        assert_eq!((p1, a1), (0, 10_000));
        assert_eq!((p2, a2), (0, 10_000));
    }
}
