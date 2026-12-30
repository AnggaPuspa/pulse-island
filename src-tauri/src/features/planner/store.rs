use super::model::{DeleteScope, PlannerEvent, PlannerEventInput};
use super::recurrence::{format_local_dt, parse_local_dt, previous_minute_local};
use super::schema::SCHEMA_SQL;
use crate::app_error::{AppError, AppResult};
use chrono::Duration;
use rusqlite::{params, Connection};
use std::collections::HashSet;
use std::fs;
use std::path::Path;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

pub struct PlannerStore {
    pub(super) conn: Mutex<Connection>,
}

impl PlannerStore {
    pub fn open(app_data_dir: &Path) -> AppResult<Self> {
        fs::create_dir_all(app_data_dir).map_err(|e| AppError::new(e.to_string()))?;
        let db_path = app_data_dir.join("planner.db");
        let conn = Connection::open(db_path).map_err(|e| AppError::new(e.to_string()))?;
        let _ = conn.busy_timeout(std::time::Duration::from_secs(3));
        conn.execute_batch(SCHEMA_SQL).map_err(|e| AppError::new(e.to_string()))?;
        Ok(Self { conn: Mutex::new(conn) })
    }

    pub fn list_events(&self) -> Vec<PlannerEvent> {
        let conn = self.conn.lock().expect("planner db");
        let Ok(mut stmt) = conn.prepare(
            "SELECT id, title, COALESCE(notes,''), start_local, end_local, all_day, rrule, until_local, remind_minutes, source_notice_id FROM events",
        ) else {
            return Vec::new();
        };
        let rows = stmt.query_map([], |row| {
            Ok(PlannerEvent {
                id: row.get(0)?,
                title: row.get(1)?,
                notes: row.get(2)?,
                start_local: row.get(3)?,
                end_local: row.get(4)?,
                all_day: row.get::<_, i32>(5)? != 0,
                rrule: row.get(6)?,
                until_local: row.get(7)?,
                remind_minutes: row.get(8)?,
                source_notice_id: row.get(9)?,
            })
        });
        rows.map(|iter| iter.filter_map(Result::ok).collect()).unwrap_or_default()
    }

    pub fn list_skipped_exceptions(&self) -> HashSet<(String, String)> {
        let conn = self.conn.lock().expect("planner db");
        let Ok(mut stmt) = conn.prepare(
            "SELECT event_id, occurrence_local FROM event_exceptions WHERE kind = 'skipped'",
        ) else {
            return HashSet::new();
        };
        stmt.query_map([], |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?)))
            .map(|iter| iter.filter_map(Result::ok).collect())
            .unwrap_or_default()
    }

    pub fn save_event(&self, input: PlannerEventInput) -> AppResult<String> {
        let title = input.title.trim();
        if title.is_empty() {
            return Err(AppError::new("Judul event wajib diisi."));
        }
        let start_dt = parse_local_dt(&input.start_local)
            .ok_or_else(|| AppError::new("Format waktu mulai tidak valid."))?;
        let end_dt = parse_local_dt(&input.end_local)
            .unwrap_or(start_dt + Duration::hours(1))
            .max(start_dt);
        let id = input
            .id
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| uuid::Uuid::new_v4().to_string());
        let rrule = input.rrule.map(|s| s.trim().to_string()).filter(|s| !s.is_empty());
        let until_local = input.until_local.map(|s| s.trim().to_string()).filter(|s| !s.is_empty());
        let now = now_ms();
        let conn = self.conn.lock().expect("planner db");
        conn.execute(
            "INSERT INTO events (id, title, notes, start_local, end_local, all_day, rrule, until_local, remind_minutes, source_notice_id, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?11)
             ON CONFLICT(id) DO UPDATE SET
               title = excluded.title, notes = excluded.notes, start_local = excluded.start_local,
               end_local = excluded.end_local, all_day = excluded.all_day, rrule = excluded.rrule,
               until_local = excluded.until_local, remind_minutes = excluded.remind_minutes,
               source_notice_id = excluded.source_notice_id, updated_at = excluded.updated_at",
            params![
                id,
                title,
                input.notes.trim(),
                format_local_dt(start_dt),
                format_local_dt(end_dt),
                if input.all_day { 1 } else { 0 },
                rrule,
                until_local,
                input.remind_minutes,
                input.source_notice_id,
                now
            ],
        )
        .map_err(|e| AppError::new(e.to_string()))?;
        Ok(id)
    }

    pub fn delete_event(&self, id: &str, occurrence: Option<&str>, scope: DeleteScope) -> AppResult<()> {
        let conn = self.conn.lock().expect("planner db");
        match scope {
            DeleteScope::All => {
                conn.execute("DELETE FROM event_exceptions WHERE event_id = ?1", params![id])
                    .map_err(|e| AppError::new(e.to_string()))?;
                conn.execute("DELETE FROM reminder_log WHERE event_id = ?1", params![id])
                    .map_err(|e| AppError::new(e.to_string()))?;
                conn.execute("DELETE FROM events WHERE id = ?1", params![id])
                    .map_err(|e| AppError::new(e.to_string()))?;
            }
            DeleteScope::One => {
                let occ = occurrence.ok_or_else(|| AppError::new("Kemunculan event wajib diisi."))?;
                conn.execute(
                    "INSERT OR REPLACE INTO event_exceptions (event_id, occurrence_local, kind) VALUES (?1, ?2, 'skipped')",
                    params![id, occ],
                )
                .map_err(|e| AppError::new(e.to_string()))?;
                conn.execute(
                    "DELETE FROM reminder_log WHERE event_id = ?1 AND occurrence_local = ?2",
                    params![id, occ],
                )
                .map_err(|e| AppError::new(e.to_string()))?;
            }
            DeleteScope::Future => {
                let occ = occurrence.ok_or_else(|| AppError::new("Kemunculan event wajib diisi."))?;
                let cutoff = previous_minute_local(occ)
                    .ok_or_else(|| AppError::new("Format waktu kemunculan tidak valid."))?;
                let ev_start: Option<String> = conn
                    .query_row("SELECT start_local FROM events WHERE id = ?1", params![id], |r| r.get(0))
                    .ok();
                if ev_start.as_deref().map(|s| s >= occ).unwrap_or(false) {
                    conn.execute("DELETE FROM events WHERE id = ?1", params![id])
                        .map_err(|e| AppError::new(e.to_string()))?;
                    conn.execute("DELETE FROM event_exceptions WHERE event_id = ?1", params![id])
                        .map_err(|e| AppError::new(e.to_string()))?;
                } else {
                    conn.execute(
                        "UPDATE events SET until_local = ?1, updated_at = ?2 WHERE id = ?3",
                        params![cutoff, now_ms(), id],
                    )
                    .map_err(|e| AppError::new(e.to_string()))?;
                }
            }
        }
        Ok(())
    }

    pub fn clear_all_events(&self) -> AppResult<()> {
        let conn = self.conn.lock().expect("planner db");
        conn.execute("DELETE FROM event_exceptions", []).map_err(|e| AppError::new(e.to_string()))?;
        conn.execute("DELETE FROM reminder_log", []).map_err(|e| AppError::new(e.to_string()))?;
        conn.execute("DELETE FROM events", []).map_err(|e| AppError::new(e.to_string()))?;
        Ok(())
    }
}

pub(super) fn now_ms() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as i64).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::PlannerStore;
    use crate::features::planner::model::{DeleteScope, PlannerEventInput};

    #[test]
    fn clear_all_events_removes_events_and_exceptions() {
        let dir = std::env::temp_dir().join(format!("pi-planner-clear-{}", uuid::Uuid::new_v4()));
        let store = PlannerStore::open(&dir).expect("open store");
        let id = store.save_event(PlannerEventInput {
            id: None, title: "makan".into(), notes: String::new(),
            start_local: "2026-12-30T00:00".into(), end_local: "2026-12-30T23:59".into(),
            all_day: true, rrule: Some("FREQ=DAILY".into()), until_local: None,
            remind_minutes: None, source_notice_id: None,
        }).expect("save 1");
        store.save_event(PlannerEventInput {
            id: None, title: "rapat".into(), notes: String::new(),
            start_local: "2026-12-31T09:00".into(), end_local: "2026-12-31T10:00".into(),
            all_day: false, rrule: None, until_local: None,
            remind_minutes: Some(15), source_notice_id: None,
        }).expect("save 2");
        store.delete_event(&id, Some("2026-12-30T00:00"), DeleteScope::One).expect("skip one");
        assert_eq!((store.list_events().len(), store.list_skipped_exceptions().len()), (2, 1));
        store.clear_all_events().expect("clear all");
        assert!(store.list_events().is_empty() && store.list_skipped_exceptions().is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
