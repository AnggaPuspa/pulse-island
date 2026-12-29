use super::model::ReminderLogEntry;
use super::store::{now_ms, PlannerStore};
use crate::app_error::{AppError, AppResult};
use rusqlite::params;
use std::collections::{HashMap, HashSet};

impl PlannerStore {
    pub fn get_note(&self, day: &str) -> Option<String> {
        let conn = self.conn.lock().expect("planner db");
        conn.query_row("SELECT text FROM daily_notes WHERE day = ?1", params![day], |r| r.get(0))
            .ok()
            .filter(|s: &String| !s.is_empty())
    }

    pub fn save_note(&self, day: &str, text: &str) -> AppResult<()> {
        let conn = self.conn.lock().expect("planner db");
        if text.trim().is_empty() {
            conn.execute("DELETE FROM daily_notes WHERE day = ?1", params![day])
                .map_err(|e| AppError::new(e.to_string()))?;
            return Ok(());
        }
        conn.execute(
            "INSERT INTO daily_notes (day, text, updated_at) VALUES (?1, ?2, ?3)
             ON CONFLICT(day) DO UPDATE SET text = excluded.text, updated_at = excluded.updated_at",
            params![day, text, now_ms()],
        )
        .map_err(|e| AppError::new(e.to_string()))?;
        Ok(())
    }

    pub fn list_note_days(&self, start: &str, end: &str) -> HashSet<String> {
        let conn = self.conn.lock().expect("planner db");
        let Ok(mut stmt) = conn.prepare(
            "SELECT day FROM daily_notes WHERE day >= ?1 AND day <= ?2 AND LENGTH(TRIM(text)) > 0",
        ) else {
            return HashSet::new();
        };
        stmt.query_map(params![start, end], |r| r.get::<_, String>(0))
            .map(|iter| iter.filter_map(Result::ok).collect())
            .unwrap_or_default()
    }

    pub fn reminder_log_map(&self) -> HashMap<(String, String), ReminderLogEntry> {
        let conn = self.conn.lock().expect("planner db");
        let Ok(mut stmt) = conn.prepare(
            "SELECT event_id, occurrence_local, fired_at, snooze_until, handled FROM reminder_log",
        ) else {
            return HashMap::new();
        };
        stmt.query_map([], |r| {
            Ok((
                (r.get::<_, String>(0)?, r.get::<_, String>(1)?),
                ReminderLogEntry {
                    fired_at: r.get(2)?,
                    snooze_until: r.get(3)?,
                    handled: r.get::<_, i32>(4)? != 0,
                },
            ))
        })
        .map(|iter| iter.filter_map(Result::ok).collect())
        .unwrap_or_default()
    }

    pub fn mark_reminder_fired(&self, event_id: &str, occurrence_local: &str, fired_at: i64) {
        let conn = self.conn.lock().expect("planner db");
        let _ = conn.execute(
            "INSERT INTO reminder_log (event_id, occurrence_local, fired_at, snooze_until, handled)
             VALUES (?1, ?2, ?3, NULL, 0)
             ON CONFLICT(event_id, occurrence_local) DO UPDATE SET fired_at = excluded.fired_at, snooze_until = NULL",
            params![event_id, occurrence_local, fired_at],
        );
    }

    pub fn snooze_reminder(&self, event_id: &str, occurrence_local: &str, snooze_until_ms: i64) {
        let conn = self.conn.lock().expect("planner db");
        let _ = conn.execute(
            "INSERT INTO reminder_log (event_id, occurrence_local, fired_at, snooze_until, handled)
             VALUES (?1, ?2, NULL, ?3, 0)
             ON CONFLICT(event_id, occurrence_local) DO UPDATE SET snooze_until = excluded.snooze_until, handled = 0",
            params![event_id, occurrence_local, snooze_until_ms],
        );
    }

    pub fn handle_reminder(&self, event_id: &str, occurrence_local: &str) {
        let conn = self.conn.lock().expect("planner db");
        let _ = conn.execute(
            "INSERT INTO reminder_log (event_id, occurrence_local, fired_at, snooze_until, handled)
             VALUES (?1, ?2, NULL, NULL, 1)
             ON CONFLICT(event_id, occurrence_local) DO UPDATE SET handled = 1, snooze_until = NULL",
            params![event_id, occurrence_local],
        );
    }
}
