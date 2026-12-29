use super::model::{CollapsedPlanner, Occurrence};
use super::recurrence::parse_local_dt;
use chrono::NaiveDateTime;

pub fn compute_collapsed(
    now_local: NaiveDateTime,
    today_events: &[Occurrence],
    open_todo_count: u32,
) -> Option<CollapsedPlanner> {
    let today_str = now_local.format("%Y-%m-%d").to_string();

    for occ in today_events {
        if occ.all_day {
            continue;
        }
        let Some(start) = parse_local_dt(&occ.start) else {
            continue;
        };
        let end = parse_local_dt(&occ.end).unwrap_or(start);
        if start <= now_local && now_local < end {
            let remaining = (end - now_local).num_minutes().max(1);
            return Some(CollapsedPlanner {
                kind: "running".into(),
                title: occ.title.clone(),
                time: Some(start.format("%H:%M").to_string()),
                remaining_min: Some(remaining),
                count: None,
                target_day: Some(today_str),
            });
        }
    }

    for occ in today_events {
        let Some(start) = parse_local_dt(&occ.start) else {
            continue;
        };
        if start > now_local {
            return Some(CollapsedPlanner {
                kind: "next".into(),
                title: occ.title.clone(),
                time: if occ.all_day {
                    None
                } else {
                    Some(start.format("%H:%M").to_string())
                },
                remaining_min: None,
                count: None,
                target_day: Some(today_str),
            });
        }
    }

    if open_todo_count > 0 {
        return Some(CollapsedPlanner {
            kind: "todos".into(),
            title: format!("{open_todo_count} to-do"),
            time: None,
            remaining_min: None,
            count: Some(open_todo_count),
            target_day: Some(today_str),
        });
    }

    None
}

#[cfg(test)]
mod tests {
    use super::compute_collapsed;
    use crate::features::planner::model::Occurrence;
    use crate::features::planner::recurrence::parse_local_dt;

    fn occ(title: &str, start: &str, end: &str) -> Occurrence {
        Occurrence {
            event_id: "e1".into(), title: title.into(), notes: String::new(),
            start: start.into(), end: end.into(), all_day: false,
            recurring: false, remind_minutes: None,
        }
    }

    #[test]
    fn picks_running_then_next_then_todos_then_none() {
        let now = parse_local_dt("2027-01-05T10:15").unwrap();
        let events = vec![
            occ("Standup", "2027-01-05T10:00", "2027-01-05T10:45"),
            occ("Review", "2027-01-05T13:00", "2027-01-05T14:00"),
        ];
        let running = compute_collapsed(now, &events, 3).unwrap();
        assert_eq!(running.kind, "running");
        assert_eq!(running.remaining_min, Some(30));

        let next = compute_collapsed(parse_local_dt("2027-01-05T11:00").unwrap(), &events, 3).unwrap();
        assert_eq!(next.kind, "next");
        assert_eq!(next.time.as_deref(), Some("13:00"));

        let todos = compute_collapsed(parse_local_dt("2027-01-05T15:00").unwrap(), &events, 2).unwrap();
        assert_eq!(todos.kind, "todos");
        assert_eq!(todos.count, Some(2));

        assert!(compute_collapsed(parse_local_dt("2027-01-05T15:00").unwrap(), &events, 0).is_none());
    }
}
