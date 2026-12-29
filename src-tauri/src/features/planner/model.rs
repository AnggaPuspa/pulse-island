use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlannerEventInput {
    pub id: Option<String>,
    pub title: String,
    #[serde(default)]
    pub notes: String,
    pub start_local: String,
    pub end_local: String,
    #[serde(default)]
    pub all_day: bool,
    pub rrule: Option<String>,
    pub until_local: Option<String>,
    pub remind_minutes: Option<i32>,
    pub source_notice_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PlannerEvent {
    pub id: String,
    pub title: String,
    pub notes: String,
    pub start_local: String,
    pub end_local: String,
    pub all_day: bool,
    pub rrule: Option<String>,
    pub until_local: Option<String>,
    pub remind_minutes: Option<i32>,
    pub source_notice_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Occurrence {
    pub event_id: String,
    pub title: String,
    pub notes: String,
    pub start: String,
    pub end: String,
    pub all_day: bool,
    pub recurring: bool,
    pub remind_minutes: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PlannerTodo {
    pub id: String,
    pub text: String,
    pub day: Option<String>,
    pub done: bool,
    pub done_at: Option<i64>,
    pub sort: i32,
    pub external_kind: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PlannerDay {
    pub day: String,
    pub events: Vec<Occurrence>,
    pub todos: Vec<PlannerTodo>,
    pub note: Option<String>,
    pub has_note: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct MonthDayMarker {
    pub day: String,
    pub event_count: u32,
    pub has_multi_day: bool,
    pub has_open_todo: bool,
    pub has_note: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CollapsedPlanner {
    pub kind: String,
    pub title: String,
    pub time: Option<String>,
    pub remaining_min: Option<i64>,
    pub count: Option<u32>,
    pub target_day: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PlannerReminderNotice {
    pub event_id: String,
    pub occurrence_local: String,
    pub title: String,
    pub start_local: String,
    pub all_day: bool,
    pub missed: bool,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum DeleteScope {
    One,
    Future,
    All,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum ReminderAction {
    View,
    Snooze,
    Dismiss,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReminderLogEntry {
    pub fired_at: Option<i64>,
    pub snooze_until: Option<i64>,
    pub handled: bool,
}
