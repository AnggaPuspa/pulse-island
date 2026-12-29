use super::model::PlannerTodo;
use super::store::{now_ms, PlannerStore};
use crate::app_error::{AppError, AppResult};
use rusqlite::params;
use std::collections::HashSet;

impl PlannerStore {
    pub fn list_todos_for_day(
        &self,
        day: &str,
        today: &str,
        carry_over: bool,
        completed_mode: &str,
    ) -> Vec<PlannerTodo> {
        let conn = self.conn.lock().expect("planner db");
        let sql = if carry_over && day == today {
            "SELECT id, text, day, done, done_at, sort FROM todos WHERE day IS NULL OR day = ?1 OR (day < ?1 AND done = 0)"
        } else {
            "SELECT id, text, day, done, done_at, sort FROM todos WHERE day IS NULL OR day = ?1"
        };
        let Ok(mut stmt) = conn.prepare(sql) else {
            return Vec::new();
        };
        let mut items: Vec<PlannerTodo> = stmt
            .query_map(params![day], |row| {
                Ok(PlannerTodo {
                    id: row.get(0)?,
                    text: row.get(1)?,
                    day: row.get(2)?,
                    done: row.get::<_, i32>(3)? != 0,
                    done_at: row.get(4)?,
                    sort: row.get(5)?,
                    external_kind: None,
                })
            })
            .map(|iter| iter.filter_map(Result::ok).collect())
            .unwrap_or_default();

        if completed_mode == "hide" {
            items.retain(|item| !item.done);
        }
        items.sort_by(|a, b| {
            let done_ord = if completed_mode == "bottom" {
                a.done.cmp(&b.done)
            } else {
                std::cmp::Ordering::Equal
            };
            done_ord.then_with(|| a.sort.cmp(&b.sort)).then_with(|| a.id.cmp(&b.id))
        });
        items
    }

    pub fn save_todo(&self, text: &str, day: Option<&str>) -> AppResult<PlannerTodo> {
        let trimmed = text.trim();
        if trimmed.is_empty() {
            return Err(AppError::new("Teks to-do wajib diisi."));
        }
        let id = uuid::Uuid::new_v4().to_string();
        let norm_day = day.map(str::trim).filter(|s| !s.is_empty()).map(str::to_string);
        let conn = self.conn.lock().expect("planner db");
        let sort: i32 = conn
            .query_row("SELECT COALESCE(MAX(sort), 0) + 1 FROM todos", [], |r| r.get(0))
            .unwrap_or(1);
        conn.execute(
            "INSERT INTO todos (id, text, day, done, done_at, sort) VALUES (?1, ?2, ?3, 0, NULL, ?4)",
            params![id, trimmed, norm_day, sort],
        )
        .map_err(|e| AppError::new(e.to_string()))?;
        Ok(PlannerTodo {
            id, text: trimmed.to_string(), day: norm_day, done: false,
            done_at: None, sort, external_kind: None,
        })
    }

    pub fn toggle_todo(&self, id: &str) -> AppResult<()> {
        let conn = self.conn.lock().expect("planner db");
        let current: i32 = conn
            .query_row("SELECT done FROM todos WHERE id = ?1", params![id], |r| r.get(0))
            .map_err(|_| AppError::new("To-do tidak ditemukan."))?;
        let next = if current == 0 { 1 } else { 0 };
        let done_at = if next == 1 { Some(now_ms()) } else { None };
        conn.execute(
            "UPDATE todos SET done = ?1, done_at = ?2 WHERE id = ?3",
            params![next, done_at, id],
        )
        .map_err(|e| AppError::new(e.to_string()))?;
        Ok(())
    }

    pub fn move_todo(&self, id: &str, day: Option<&str>) -> AppResult<()> {
        let norm_day = day.map(str::trim).filter(|s| !s.is_empty()).map(str::to_string);
        let conn = self.conn.lock().expect("planner db");
        conn.execute("UPDATE todos SET day = ?1 WHERE id = ?2", params![norm_day, id])
            .map_err(|e| AppError::new(e.to_string()))?;
        Ok(())
    }

    pub fn delete_todo(&self, id: &str) -> AppResult<()> {
        let conn = self.conn.lock().expect("planner db");
        conn.execute("DELETE FROM todos WHERE id = ?1", params![id])
            .map_err(|e| AppError::new(e.to_string()))?;
        Ok(())
    }

    pub fn get_todo_text(&self, id: &str) -> Option<String> {
        let conn = self.conn.lock().expect("planner db");
        conn.query_row("SELECT text FROM todos WHERE id = ?1", params![id], |r| r.get(0)).ok()
    }

    pub fn list_open_todo_days(&self, start: &str, end: &str) -> HashSet<String> {
        let conn = self.conn.lock().expect("planner db");
        let Ok(mut stmt) = conn.prepare(
            "SELECT DISTINCT day FROM todos WHERE done = 0 AND day IS NOT NULL AND day >= ?1 AND day <= ?2",
        ) else {
            return HashSet::new();
        };
        stmt.query_map(params![start, end], |r| r.get::<_, String>(0))
            .map(|iter| iter.filter_map(Result::ok).collect())
            .unwrap_or_default()
    }
}
