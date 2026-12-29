use super::model::{MonthDayMarker, PlannerDay, PlannerTodo};
use super::recurrence::{expand_events, occurrence_spans_day, parse_local_dt, LOCAL_DAY_FMT};
use crate::app_state::AppState;
use crate::features::quick_note::credentials::load_reminder_token;
use crate::features::routines::client::load_routines;
use crate::features::settings::store::load_settings;
use chrono::{Duration, Local, NaiveDate};
use tauri::{AppHandle, State};

#[tauri::command]
pub fn planner_month(state: State<'_, AppState>, year: i32, month: u32) -> Vec<MonthDayMarker> {
    let Some(store) = state.planner.store() else {
        return Vec::new();
    };
    let Some(first) = NaiveDate::from_ymd_opt(year, month, 1) else {
        return Vec::new();
    };
    let range_start = first - Duration::days(7);
    let range_end = first + Duration::days(42);
    let events = store.list_events();
    let skipped = store.list_skipped_exceptions();
    let occs = expand_events(&events, &skipped, range_start, range_end);
    let start_s = range_start.format(LOCAL_DAY_FMT).to_string();
    let end_s = range_end.format(LOCAL_DAY_FMT).to_string();
    let note_days = store.list_note_days(&start_s, &end_s);
    let todo_days = store.list_open_todo_days(&start_s, &end_s);
    let mut markers = Vec::new();
    let mut cur = range_start;
    while cur <= range_end {
        let day_str = cur.format(LOCAL_DAY_FMT).to_string();
        let mut event_count = 0u32;
        let mut has_multi_day = false;
        for occ in &occs {
            if occurrence_spans_day(occ, cur) {
                event_count += 1;
                if let (Some(s), Some(e)) = (parse_local_dt(&occ.start), parse_local_dt(&occ.end)) {
                    if e.date() > s.date() {
                        has_multi_day = true;
                    }
                }
            }
        }
        markers.push(MonthDayMarker {
            has_open_todo: todo_days.contains(&day_str),
            has_note: note_days.contains(&day_str),
            day: day_str,
            event_count,
            has_multi_day,
        });
        cur += Duration::days(1);
    }
    markers
}

#[tauri::command]
pub fn planner_day(app: AppHandle, state: State<'_, AppState>, day: String) -> PlannerDay {
    let Some(store) = state.planner.store() else {
        return PlannerDay { day, events: Vec::new(), todos: Vec::new(), note: None, has_note: false };
    };
    let settings = load_settings(&app);
    let today = Local::now().date_naive().format(LOCAL_DAY_FMT).to_string();
    let date = NaiveDate::parse_from_str(&day, LOCAL_DAY_FMT)
        .unwrap_or_else(|_| Local::now().date_naive());
    let events = store.list_events();
    let skipped = store.list_skipped_exceptions();
    let day_events = expand_events(&events, &skipped, date, date)
        .into_iter()
        .filter(|occ| occurrence_spans_day(occ, date))
        .collect();
    let mut todos = store.list_todos_for_day(
        &day,
        &today,
        settings.planner.carry_over_todos,
        &settings.planner.completed_todo_mode,
    );
    if day == today && !settings.reminder_api_url.trim().is_empty() && settings.modules.routines {
        let snap = load_routines(&app, &settings.reminder_api_url, &load_reminder_token());
        for (idx, item) in snap.items.into_iter().enumerate() {
            if settings.planner.completed_todo_mode == "hide" && item.done {
                continue;
            }
            todos.push(PlannerTodo {
                id: item.id,
                text: item.title,
                day: Some(today.clone()),
                done: item.done,
                done_at: None,
                sort: 10_000 + idx as i32,
                external_kind: Some(item.kind),
            });
        }
    }
    let note = store.get_note(&day);
    let has_note = note.is_some();
    PlannerDay { day, events: day_events, todos, note, has_note }
}
