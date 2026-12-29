use super::model::{Occurrence, PlannerEvent};
use chrono::{Duration, NaiveDate, NaiveDateTime, NaiveTime, TimeZone};
use rrule::{RRuleSet, Tz};
use std::collections::HashSet;
use std::str::FromStr;

pub const LOCAL_DT_FMT: &str = "%Y-%m-%dT%H:%M";
pub const LOCAL_DAY_FMT: &str = "%Y-%m-%d";

pub fn parse_local_dt(raw: &str) -> Option<NaiveDateTime> {
    let trimmed = raw.trim();
    if let Ok(dt) = NaiveDateTime::parse_from_str(trimmed, LOCAL_DT_FMT) {
        return Some(dt);
    }
    let date = NaiveDate::parse_from_str(trimmed, LOCAL_DAY_FMT).ok()?;
    Some(date.and_time(NaiveTime::from_hms_opt(0, 0, 0)?))
}

pub fn format_local_dt(dt: NaiveDateTime) -> String {
    dt.format(LOCAL_DT_FMT).to_string()
}

pub fn previous_minute_local(occurrence_local: &str) -> Option<String> {
    let dt = parse_local_dt(occurrence_local)?;
    Some(format_local_dt(dt - Duration::minutes(1)))
}

pub fn expand_events(
    events: &[PlannerEvent],
    skipped: &HashSet<(String, String)>,
    range_start: NaiveDate,
    range_end: NaiveDate,
) -> Vec<Occurrence> {
    let start_dt = range_start.and_hms_opt(0, 0, 0).expect("valid start");
    let end_dt = range_end.and_hms_opt(23, 59, 59).expect("valid end");
    let mut out = Vec::new();
    for event in events {
        expand_one(event, skipped, start_dt, end_dt, &mut out);
    }
    out.sort_by(|a, b| a.start.cmp(&b.start).then_with(|| a.title.cmp(&b.title)));
    out
}

fn expand_one(
    event: &PlannerEvent,
    skipped: &HashSet<(String, String)>,
    range_start: NaiveDateTime,
    range_end: NaiveDateTime,
    out: &mut Vec<Occurrence>,
) {
    let Some(ev_start) = parse_local_dt(&event.start_local) else {
        return;
    };
    let ev_end = parse_local_dt(&event.end_local).unwrap_or(ev_start + Duration::hours(1));
    let duration = (ev_end - ev_start).max(Duration::minutes(0));
    let rrule_raw = event.rrule.as_deref().map(str::trim).unwrap_or("");
    let until_dt = event.until_local.as_deref().and_then(parse_local_dt);

    if rrule_raw.is_empty() {
        if ev_end >= range_start && ev_start <= range_end {
            let key = (event.id.clone(), format_local_dt(ev_start));
            if !skipped.contains(&key) {
                out.push(make_occurrence(event, ev_start, ev_start + duration, false));
            }
        }
        return;
    }

    let capped_end = until_dt.map(|u| u.min(range_end)).unwrap_or(range_end);
    if ev_start > capped_end {
        return;
    }

    let starts = expand_rrule_starts(ev_start, rrule_raw, range_start - duration, capped_end);
    for occ_start in starts {
        if occ_start > capped_end {
            continue;
        }
        let occ_end = occ_start + duration;
        if occ_end < range_start {
            continue;
        }
        let start_str = format_local_dt(occ_start);
        if skipped.contains(&(event.id.clone(), start_str)) {
            continue;
        }
        out.push(make_occurrence(event, occ_start, occ_end, true));
    }
}

fn expand_rrule_starts(
    ev_start: NaiveDateTime,
    rrule_raw: &str,
    window_start: NaiveDateTime,
    window_end: NaiveDateTime,
) -> Vec<NaiveDateTime> {
    let rule_line = rrule_raw.strip_prefix("RRULE:").unwrap_or(rrule_raw);
    let dtstart = ev_start.format("%Y%m%dT%H%M%SZ").to_string();
    let spec = format!("DTSTART:{dtstart}\nRRULE:{rule_line}");
    let Ok(rset) = RRuleSet::from_str(&spec) else {
        return Vec::new();
    };
    let after = Tz::UTC.from_utc_datetime(&window_start);
    let before = Tz::UTC.from_utc_datetime(&window_end);
    rset.after(after)
        .before(before)
        .all(400)
        .dates
        .into_iter()
        .map(|d| d.naive_utc())
        .collect()
}

fn make_occurrence(
    event: &PlannerEvent,
    start: NaiveDateTime,
    end: NaiveDateTime,
    recurring: bool,
) -> Occurrence {
    Occurrence {
        event_id: event.id.clone(),
        title: event.title.clone(),
        notes: event.notes.clone(),
        start: format_local_dt(start),
        end: format_local_dt(end),
        all_day: event.all_day,
        recurring,
        remind_minutes: event.remind_minutes,
    }
}

pub fn occurrence_spans_day(occ: &Occurrence, day: NaiveDate) -> bool {
    let Some(s) = parse_local_dt(&occ.start) else {
        return false;
    };
    let e = parse_local_dt(&occ.end).unwrap_or(s);
    s.date() <= day && e.date() >= day
}

#[cfg(test)]
mod tests {
    use super::{expand_events, previous_minute_local};
    use crate::features::planner::model::PlannerEvent;
    use chrono::NaiveDate;
    use std::collections::HashSet;

    fn sample(id: &str, start: &str, end: &str, rrule: Option<&str>, until: Option<&str>) -> PlannerEvent {
        PlannerEvent {
            id: id.into(), title: "Test".into(), notes: String::new(),
            start_local: start.into(), end_local: end.into(), all_day: false,
            rrule: rrule.map(str::to_string), until_local: until.map(str::to_string),
            remind_minutes: None, source_notice_id: None,
        }
    }

    #[test]
    fn monthly_on_31st_skips_short_months_and_leap_day_hits_leap_year_only() {
        let monthly = sample("m1", "2027-01-31T10:00", "2027-01-31T11:00", Some("FREQ=MONTHLY"), None);
        let feb_leap = sample("y1", "2024-02-29T09:00", "2024-02-29T10:00", Some("FREQ=YEARLY"), None);
        let skip = HashSet::new();
        let occs = expand_events(
            &[monthly],
            &skip,
            NaiveDate::from_ymd_opt(2027, 1, 1).unwrap(),
            NaiveDate::from_ymd_opt(2027, 6, 1).unwrap(),
        );
        let starts: Vec<&str> = occs.iter().map(|o| o.start.as_str()).collect();
        assert_eq!(starts, vec!["2027-01-31T10:00", "2027-03-31T10:00", "2027-05-31T10:00"]);

        let leap_occs = expand_events(
            &[feb_leap],
            &skip,
            NaiveDate::from_ymd_opt(2025, 1, 1).unwrap(),
            NaiveDate::from_ymd_opt(2028, 12, 31).unwrap(),
        );
        let leap_starts: Vec<&str> = leap_occs.iter().map(|o| o.start.as_str()).collect();
        assert_eq!(leap_starts, vec!["2028-02-29T09:00"]);
    }

    #[test]
    fn applies_skipped_exception_and_until_split() {
        let ev = sample("w1", "2027-01-04T09:00", "2027-01-04T10:00", Some("FREQ=WEEKLY;BYDAY=MO,WE,FR"), None);
        let mut skip = HashSet::new();
        skip.insert(("w1".into(), "2027-01-06T09:00".into()));
        let occs = expand_events(
            &[ev],
            &skip,
            NaiveDate::from_ymd_opt(2027, 1, 1).unwrap(),
            NaiveDate::from_ymd_opt(2027, 1, 10).unwrap(),
        );
        let starts: Vec<&str> = occs.iter().map(|o| o.start.as_str()).collect();
        assert_eq!(starts, vec!["2027-01-04T09:00", "2027-01-08T09:00"]);
        assert_eq!(previous_minute_local("2027-01-08T09:00").as_deref(), Some("2027-01-08T08:59"));
    }
}
