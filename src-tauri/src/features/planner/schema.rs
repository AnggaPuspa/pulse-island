pub(super) const SCHEMA_SQL: &str = "
PRAGMA journal_mode = WAL;
CREATE TABLE IF NOT EXISTS events (
  id TEXT PRIMARY KEY,
  title TEXT NOT NULL,
  notes TEXT,
  start_local TEXT NOT NULL,
  end_local TEXT NOT NULL,
  all_day INTEGER NOT NULL DEFAULT 0,
  rrule TEXT,
  until_local TEXT,
  remind_minutes INTEGER,
  source_notice_id TEXT,
  created_at INTEGER,
  updated_at INTEGER
);
CREATE TABLE IF NOT EXISTS event_exceptions (
  event_id TEXT NOT NULL,
  occurrence_local TEXT NOT NULL,
  kind TEXT NOT NULL,
  PRIMARY KEY (event_id, occurrence_local)
);
CREATE TABLE IF NOT EXISTS todos (
  id TEXT PRIMARY KEY,
  text TEXT NOT NULL,
  day TEXT,
  done INTEGER NOT NULL DEFAULT 0,
  done_at INTEGER,
  sort INTEGER NOT NULL DEFAULT 0
);
CREATE TABLE IF NOT EXISTS daily_notes (
  day TEXT PRIMARY KEY,
  text TEXT NOT NULL,
  updated_at INTEGER
);
CREATE TABLE IF NOT EXISTS reminder_log (
  event_id TEXT NOT NULL,
  occurrence_local TEXT NOT NULL,
  fired_at INTEGER,
  snooze_until INTEGER,
  handled INTEGER NOT NULL DEFAULT 0,
  PRIMARY KEY (event_id, occurrence_local)
);
";
