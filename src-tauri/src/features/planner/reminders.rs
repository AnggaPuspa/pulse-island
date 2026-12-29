use super::model::{PlannerEvent, PlannerReminderNotice, ReminderLogEntry};
use super::recurrence::{expand_events, parse_local_dt};
use chrono::{DateTime, Duration, Local, NaiveDateTime, NaiveTime, TimeZone};
use std::collections::{HashMap, HashSet};

const MAX_REMIND_LEAD_MINUTES: i32 = 4 * 7 * 24 * 60;
const HORIZON_DAYS: i64 = 35;

pub fn compute_due_and_next(
    now_local: NaiveDateTime,
    events: &[PlannerEvent],
    skipped: &HashSet<(String, String)>,
    log_map: &HashMap<(String, String), ReminderLogEntry>,
) -> (Vec<PlannerReminderNotice>, Option<NaiveDateTime>) {
    let range_start = now_local.date() - Duration::days(2);
    let range_end = now_local.date() + Duration::days(HORIZON_DAYS);
    let occurrences = expand_events(events, skipped, range_start, range_end);

    let mut due = Vec::new();
    let mut next_at: Option<NaiveDateTime> = None;

    for occ in occurrences {
        let Some(remind_min) = occ.remind_minutes else {
            continue;
        };
        let Some(start) = parse_local_dt(&occ.start) else {
            continue;
        };
        let end = parse_local_dt(&occ.end).unwrap_or(start + Duration::hours(1));
        let key = (occ.event_id.clone(), occ.start.clone());
        let entry = log_map.get(&key);
        if entry.map(|e| e.handled).unwrap_or(false) {
            continue;
        }

        let trigger = if let Some(snooze_ms) = entry.and_then(|e| e.snooze_until) {
            ms_to_local(snooze_ms).unwrap_or(start)
        } else {
            base_trigger(start, occ.all_day, remind_min)
        };

        if trigger <= now_local {
            // Only surface missed reminders when the event itself has not ended yet,
            // or when a snooze expired.
            let already_fired_unsnoozed = entry
                .map(|e| e.fired_at.is_some() && e.snooze_until.is_none())
                .unwrap_or(false);
            if already_fired_unsnoozed {
                continue;
            }
            if end > now_local || occ.all_day && start.date() == now_local.date() {
                let missed = (now_local - trigger).num_minutes() >= 2;
                due.push(PlannerReminderNotice {
                    event_id: occ.event_id,
                    occurrence_local: occ.start,
                    title: occ.title,
                    start_local: format_short(&start, occ.all_day),
                    all_day: occ.all_day,
                    missed,
                });
            }
        } else {
            next_at = Some(next_at.map(|n| n.min(trigger)).unwrap_or(trigger));
        }
    }

    (due, next_at)
}

fn base_trigger(start: NaiveDateTime, all_day: bool, remind_min: i32) -> NaiveDateTime {
    let lead = remind_min.clamp(0, MAX_REMIND_LEAD_MINUTES) as i64;
    if all_day {
        let nine = start.date().and_time(NaiveTime::from_hms_opt(9, 0, 0).expect("9am"));
        nine - Duration::minutes(lead)
    } else {
        start - Duration::minutes(lead)
    }
}

fn format_short(start: &NaiveDateTime, all_day: bool) -> String {
    if all_day {
        start.format("%Y-%m-%d").to_string()
    } else {
        start.format("%Y-%m-%dT%H:%M").to_string()
    }
}

pub fn ms_to_local(ms: i64) -> Option<NaiveDateTime> {
    let utc = DateTime::from_timestamp_millis(ms)?;
    Some(utc.with_timezone(&Local).naive_local())
}

pub fn local_to_utc_filetime(local_dt: NaiveDateTime) -> Option<i64> {
    let local_res = Local.from_local_datetime(&local_dt);
    let utc_secs = local_res
        .single()
        .or_else(|| local_res.earliest())
        .or_else(|| local_res.latest())?
        .timestamp();
    Some((utc_secs + 11_644_473_600) * 10_000_000)
}

#[cfg(test)]
mod tests {
    use super::compute_due_and_next;
    use crate::features::planner::model::{PlannerEvent, ReminderLogEntry};
    use crate::features::planner::recurrence::parse_local_dt;
    use std::collections::{HashMap, HashSet};

    fn ev(id: &str, start: &str, end: &str, all_day: bool, remind: Option<i32>) -> PlannerEvent {
        PlannerEvent {
            id: id.into(), title: "Demo".into(), notes: String::new(),
            start_local: start.into(), end_local: end.into(), all_day,
            rrule: None, until_local: None, remind_minutes: remind, source_notice_id: None,
        }
    }

    #[test]
    fn computes_due_missed_and_next_reminders_accurately() {
        let now = parse_local_dt("2027-01-05T10:00").unwrap();
        let events = vec![
            ev("missed", "2027-01-05T10:05", "2027-01-05T11:00", false, Some(15)), // due 09:50 (missed)
            ev("past", "2027-01-05T08:00", "2027-01-05T09:00", false, Some(10)),   // already ended -> skipped
            ev("future", "2027-01-05T14:00", "2027-01-05T15:00", false, Some(15)), // next 13:45
            ev("allday", "2027-01-06T00:00", "2027-01-06T23:59", true, Some(0)),   // next 2027-01-06 09:00
        ];
        let (due, next) = compute_due_and_next(now, &events, &HashSet::new(), &HashMap::new());
        assert_eq!(due.len(), 1);
        assert_eq!(due[0].event_id, "missed");
        assert!(due[0].missed);
        assert_eq!(next, parse_local_dt("2027-01-05T13:45"));

        let mut log = HashMap::new();
        log.insert(
            ("missed".into(), "2027-01-05T10:05".into()),
            ReminderLogEntry { fired_at: Some(100), snooze_until: None, handled: true },
        );
        let (due2, _) = compute_due_and_next(now, &events, &HashSet::new(), &log);
        assert!(due2.is_empty());
    }
}
