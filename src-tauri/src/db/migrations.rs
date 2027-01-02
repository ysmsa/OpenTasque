//! Versioned SQLite schema migrations.
//!
//! The current schema version is tracked with SQLite's built-in
//! `PRAGMA user_version`, so no bookkeeping table is needed. Each migration
//! runs inside a transaction together with its version bump: either both apply
//! or neither does.

use rusqlite::Connection;

/// Highest schema version understood by this build of OpenTasque.
pub const SCHEMA_VERSION: u32 = 8;

/// Migration 1 — the Phase 1 foundation.
///
/// `settings` is a typed key/value store. The Rust layer validates every value
/// before writing it, so the database never holds an unparseable setting.
const MIGRATION_1: &str = r#"
CREATE TABLE IF NOT EXISTS settings (
    key   TEXT PRIMARY KEY NOT NULL,
    value TEXT NOT NULL
) WITHOUT ROWID;
"#;

/// Migration 2 — Phase 2: task management foundation.
///
/// Tables: categories, tags, task_tags, tasks, subtasks, reminders,
/// recurrence_rules. All timestamps are stored as ISO-8601 TEXT.
const MIGRATION_2: &str = r#"
CREATE TABLE IF NOT EXISTS categories (
    id          TEXT PRIMARY KEY NOT NULL,
    name        TEXT NOT NULL,
    color       TEXT NOT NULL DEFAULT '#4f46e5',
    created_at  TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS tags (
    id          TEXT PRIMARY KEY NOT NULL,
    name        TEXT NOT NULL,
    color       TEXT NOT NULL DEFAULT '#0e7490',
    created_at  TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS task_tags (
    task_id TEXT NOT NULL,
    tag_id  TEXT NOT NULL,
    PRIMARY KEY (task_id, tag_id),
    FOREIGN KEY (task_id) REFERENCES tasks(id) ON DELETE CASCADE,
    FOREIGN KEY (tag_id)  REFERENCES tags(id)  ON DELETE CASCADE
) WITHOUT ROWID;

CREATE TABLE IF NOT EXISTS tasks (
    id                 TEXT PRIMARY KEY NOT NULL,
    title              TEXT NOT NULL,
    description        TEXT NOT NULL DEFAULT '',
    start_date         TEXT,
    due_date           TEXT,
    start_time         TEXT,
    end_time           TEXT,
    priority           TEXT NOT NULL DEFAULT 'medium',
    category_id        TEXT REFERENCES categories(id) ON DELETE SET NULL,
    status             TEXT NOT NULL DEFAULT 'todo',
    estimated_duration INTEGER NOT NULL DEFAULT 0,
    actual_duration    INTEGER NOT NULL DEFAULT 0,
    attachments        TEXT NOT NULL DEFAULT '[]',
    linked_note_ids    TEXT NOT NULL DEFAULT '[]',
    created_at         TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at         TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS subtasks (
    id          TEXT PRIMARY KEY NOT NULL,
    task_id     TEXT NOT NULL REFERENCES tasks(id) ON DELETE CASCADE,
    title       TEXT NOT NULL,
    completed   INTEGER NOT NULL DEFAULT 0,
    order_index INTEGER NOT NULL DEFAULT 0,
    created_at  TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS reminders (
    id           TEXT PRIMARY KEY NOT NULL,
    task_id      TEXT NOT NULL REFERENCES tasks(id) ON DELETE CASCADE,
    trigger_type TEXT NOT NULL DEFAULT 'datetime',
    trigger_time TEXT NOT NULL,
    snooze_until TEXT,
    status       TEXT NOT NULL DEFAULT 'pending',
    created_at   TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS recurrence_rules (
    id                 TEXT PRIMARY KEY NOT NULL,
    task_id            TEXT NOT NULL REFERENCES tasks(id) ON DELETE CASCADE,
    frequency          TEXT NOT NULL DEFAULT 'daily',
    interval           INTEGER NOT NULL DEFAULT 1,
    days_of_week       TEXT NOT NULL DEFAULT '[]',
    end_date           TEXT,
    repeat_until_done  INTEGER NOT NULL DEFAULT 0,
    created_at         TEXT NOT NULL DEFAULT (datetime('now'))
);
"#;

/// Migration 3 — Phase 2 completion: reminder channels, notification history,
/// and query indexes.
const MIGRATION_3: &str = r#"
ALTER TABLE reminders ADD COLUMN channel TEXT NOT NULL DEFAULT 'toast';
ALTER TABLE reminders ADD COLUMN repeat_interval_minutes INTEGER NOT NULL DEFAULT 0;
ALTER TABLE reminders ADD COLUMN last_fired_at TEXT;

CREATE TABLE IF NOT EXISTS notification_log (
    id          TEXT PRIMARY KEY NOT NULL,
    reminder_id TEXT,
    task_id     TEXT REFERENCES tasks(id) ON DELETE SET NULL,
    title       TEXT NOT NULL,
    body        TEXT NOT NULL DEFAULT '',
    fired_at    TEXT NOT NULL DEFAULT (datetime('now')),
    action      TEXT NOT NULL DEFAULT 'shown'
);

CREATE INDEX IF NOT EXISTS idx_tasks_due_date ON tasks(due_date);
CREATE INDEX IF NOT EXISTS idx_tasks_status ON tasks(status);
CREATE INDEX IF NOT EXISTS idx_reminders_status_time ON reminders(status, trigger_time);
CREATE INDEX IF NOT EXISTS idx_subtasks_task_id ON subtasks(task_id);
CREATE INDEX IF NOT EXISTS idx_notification_log_fired_at ON notification_log(fired_at DESC);
"#;

/// Migration 4 — Phase 3: Notes (with FTS5 + backlinks) and Habits.
const MIGRATION_4: &str = r#"
CREATE TABLE IF NOT EXISTS note_folders (
    id         TEXT PRIMARY KEY NOT NULL,
    name       TEXT NOT NULL,
    parent_id  TEXT REFERENCES note_folders(id) ON DELETE CASCADE,
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS notes (
    id              TEXT PRIMARY KEY NOT NULL,
    folder_id       TEXT REFERENCES note_folders(id) ON DELETE SET NULL,
    title           TEXT NOT NULL,
    content         TEXT NOT NULL DEFAULT '',
    tags            TEXT NOT NULL DEFAULT '[]',
    is_daily        INTEGER NOT NULL DEFAULT 0,
    daily_date      TEXT,
    attachments     TEXT NOT NULL DEFAULT '[]',
    linked_task_ids TEXT NOT NULL DEFAULT '[]',
    created_at      TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at      TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS note_links (
    source_note_id TEXT NOT NULL REFERENCES notes(id) ON DELETE CASCADE,
    target_note_id TEXT NOT NULL REFERENCES notes(id) ON DELETE CASCADE,
    PRIMARY KEY (source_note_id, target_note_id)
) WITHOUT ROWID;

CREATE VIRTUAL TABLE IF NOT EXISTS notes_fts USING fts5(
    title,
    content,
    tags,
    content='notes',
    content_rowid='rowid'
);

CREATE TRIGGER IF NOT EXISTS notes_ai AFTER INSERT ON notes BEGIN
    INSERT INTO notes_fts(rowid, title, content, tags)
    VALUES (new.rowid, new.title, new.content, new.tags);
END;

CREATE TRIGGER IF NOT EXISTS notes_ad AFTER DELETE ON notes BEGIN
    INSERT INTO notes_fts(notes_fts, rowid, title, content, tags)
    VALUES ('delete', old.rowid, old.title, old.content, old.tags);
END;

CREATE TRIGGER IF NOT EXISTS notes_au AFTER UPDATE ON notes BEGIN
    INSERT INTO notes_fts(notes_fts, rowid, title, content, tags)
    VALUES ('delete', old.rowid, old.title, old.content, old.tags);
    INSERT INTO notes_fts(rowid, title, content, tags)
    VALUES (new.rowid, new.title, new.content, new.tags);
END;

CREATE TABLE IF NOT EXISTS habits (
    id                TEXT PRIMARY KEY NOT NULL,
    name              TEXT NOT NULL,
    description       TEXT NOT NULL DEFAULT '',
    color             TEXT NOT NULL DEFAULT '#4f46e5',
    frequency         TEXT NOT NULL DEFAULT 'daily',
    target_per_period INTEGER NOT NULL DEFAULT 1,
    unit              TEXT NOT NULL DEFAULT '',
    archived          INTEGER NOT NULL DEFAULT 0,
    created_at        TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS habit_logs (
    id         TEXT PRIMARY KEY NOT NULL,
    habit_id   TEXT NOT NULL REFERENCES habits(id) ON DELETE CASCADE,
    log_date   TEXT NOT NULL,
    count      INTEGER NOT NULL DEFAULT 1,
    note       TEXT NOT NULL DEFAULT '',
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    UNIQUE (habit_id, log_date)
);

CREATE INDEX IF NOT EXISTS idx_notes_folder ON notes(folder_id);
CREATE INDEX IF NOT EXISTS idx_notes_daily_date ON notes(daily_date);
CREATE INDEX IF NOT EXISTS idx_habit_logs_habit_date ON habit_logs(habit_id, log_date);
"#;

/// Migration 5 — Working / Study Schedule blocks.
const MIGRATION_5: &str = r#"
CREATE TABLE IF NOT EXISTS schedule_blocks (
    id          TEXT PRIMARY KEY NOT NULL,
    day_of_week INTEGER NOT NULL,
    start_time  TEXT NOT NULL,
    end_time    TEXT NOT NULL,
    title       TEXT NOT NULL,
    topic       TEXT NOT NULL DEFAULT '',
    block_type  TEXT NOT NULL DEFAULT 'study',
    color       TEXT NOT NULL DEFAULT '#4f46e5',
    location    TEXT NOT NULL DEFAULT '',
    created_at  TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE INDEX IF NOT EXISTS idx_schedule_day_time ON schedule_blocks(day_of_week, start_time);
"#;

/// Migration 6 — Phase 4: FSRS Learning (decks, flashcards, review_logs) +
/// Schedule & Habit notification triggers.
const MIGRATION_6: &str = r#"
CREATE TABLE IF NOT EXISTS decks (
    id               TEXT PRIMARY KEY NOT NULL,
    name             TEXT NOT NULL,
    description      TEXT NOT NULL DEFAULT '',
    target_retention REAL NOT NULL DEFAULT 0.90,
    created_at       TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS flashcards (
    id             TEXT PRIMARY KEY NOT NULL,
    deck_id        TEXT NOT NULL REFERENCES decks(id) ON DELETE CASCADE,
    card_type      TEXT NOT NULL DEFAULT 'qa',
    front          TEXT NOT NULL,
    back           TEXT NOT NULL,
    image_path     TEXT NOT NULL DEFAULT '',
    source_note_id TEXT REFERENCES notes(id) ON DELETE SET NULL,
    stability      REAL NOT NULL DEFAULT 0.0,
    difficulty     REAL NOT NULL DEFAULT 0.0,
    elapsed_days   INTEGER NOT NULL DEFAULT 0,
    scheduled_days INTEGER NOT NULL DEFAULT 0,
    reps           INTEGER NOT NULL DEFAULT 0,
    lapses         INTEGER NOT NULL DEFAULT 0,
    state          TEXT NOT NULL DEFAULT 'new',
    due_at         TEXT NOT NULL DEFAULT (datetime('now')),
    last_review_at TEXT,
    created_at     TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS review_logs (
    id             TEXT PRIMARY KEY NOT NULL,
    card_id        TEXT NOT NULL REFERENCES flashcards(id) ON DELETE CASCADE,
    rating         INTEGER NOT NULL,
    reviewed_at    TEXT NOT NULL DEFAULT (datetime('now')),
    elapsed_days   INTEGER NOT NULL DEFAULT 0,
    scheduled_days INTEGER NOT NULL DEFAULT 0
);

ALTER TABLE schedule_blocks ADD COLUMN notify_before_minutes INTEGER NOT NULL DEFAULT 5;
ALTER TABLE schedule_blocks ADD COLUMN last_notified_date TEXT;

ALTER TABLE habits ADD COLUMN reminder_time TEXT;
ALTER TABLE habits ADD COLUMN last_notified_date TEXT;

CREATE INDEX IF NOT EXISTS idx_flashcards_deck_due ON flashcards(deck_id, due_at);
CREATE INDEX IF NOT EXISTS idx_review_logs_reviewed_at ON review_logs(reviewed_at DESC);
"#;

/// Migration 7 — Phase 5: Visual Automation Engine (`automation_rules` & `automation_logs`).
const MIGRATION_7: &str = r#"
CREATE TABLE IF NOT EXISTS automation_rules (
    id                TEXT PRIMARY KEY NOT NULL,
    name              TEXT NOT NULL,
    enabled           INTEGER NOT NULL DEFAULT 1,
    trigger_type      TEXT NOT NULL DEFAULT 'time_of_day',
    trigger_value     TEXT NOT NULL DEFAULT '14:00',
    condition_type    TEXT NOT NULL DEFAULT 'always',
    condition_value   TEXT NOT NULL DEFAULT '',
    action_type       TEXT NOT NULL DEFAULT 'send_notification',
    action_value      TEXT NOT NULL DEFAULT '',
    last_triggered_at TEXT,
    created_at        TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS automation_logs (
    id          TEXT PRIMARY KEY NOT NULL,
    rule_id     TEXT REFERENCES automation_rules(id) ON DELETE SET NULL,
    rule_name   TEXT NOT NULL,
    summary     TEXT NOT NULL DEFAULT '',
    executed_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE INDEX IF NOT EXISTS idx_automation_logs_executed ON automation_logs(executed_at DESC);
"#;

/// Migration 8 — Focus sessions + persistent timer state, and advanced subtasks
/// (due_date, due_time, priority, subtask reminders).
const MIGRATION_8: &str = r#"
CREATE TABLE IF NOT EXISTS focus_sessions (
    id              TEXT PRIMARY KEY NOT NULL,
    task_id         TEXT REFERENCES tasks(id) ON DELETE SET NULL,
    mode            TEXT NOT NULL DEFAULT 'focus',
    planned_minutes INTEGER NOT NULL DEFAULT 25,
    elapsed_seconds INTEGER NOT NULL DEFAULT 0,
    status          TEXT NOT NULL DEFAULT 'completed',
    started_at      TEXT NOT NULL DEFAULT (datetime('now')),
    ended_at        TEXT
);

CREATE TABLE IF NOT EXISTS focus_timer_state (
    id                INTEGER PRIMARY KEY CHECK (id = 1),
    task_id           TEXT,
    mode              TEXT NOT NULL DEFAULT 'focus',
    work_minutes      INTEGER NOT NULL DEFAULT 25,
    break_minutes     INTEGER NOT NULL DEFAULT 5,
    remaining_seconds INTEGER NOT NULL DEFAULT 1500,
    running           INTEGER NOT NULL DEFAULT 0,
    auto_cycle        INTEGER NOT NULL DEFAULT 1,
    completed_cycles  INTEGER NOT NULL DEFAULT 0,
    updated_at        TEXT NOT NULL DEFAULT (datetime('now'))
);

ALTER TABLE subtasks ADD COLUMN due_date TEXT;
ALTER TABLE subtasks ADD COLUMN due_time TEXT;
ALTER TABLE subtasks ADD COLUMN priority TEXT NOT NULL DEFAULT 'medium';

ALTER TABLE reminders ADD COLUMN subtask_id TEXT REFERENCES subtasks(id) ON DELETE CASCADE;

CREATE INDEX IF NOT EXISTS idx_focus_sessions_started ON focus_sessions(started_at DESC);
CREATE INDEX IF NOT EXISTS idx_reminders_subtask ON reminders(subtask_id);
"#;

/// Ordered `(target_version, sql)` pairs. Append entries for new phases and
/// never edit a migration that has already shipped.
fn migrations() -> &'static [(u32, &'static str)] {
    &[
        (1, MIGRATION_1),
        (2, MIGRATION_2),
        (3, MIGRATION_3),
        (4, MIGRATION_4),
        (5, MIGRATION_5),
        (6, MIGRATION_6),
        (7, MIGRATION_7),
        (8, MIGRATION_8),
    ]
}

/// Reads the schema version recorded in the database file.
pub fn current_version(conn: &Connection) -> Result<u32, String> {
    conn.query_row("PRAGMA user_version", [], |row| row.get::<_, i64>(0))
        .map(|version| version as u32)
        .map_err(|e| e.to_string())
}

/// Applies every pending migration in order and returns the resulting version.
///
/// Refuses to touch a database written by a newer OpenTasque build so an older
/// binary can never corrupt newer data.
pub fn run(conn: &mut Connection) -> Result<u32, String> {
    let mut version = current_version(conn)?;

    if version > SCHEMA_VERSION {
        return Err(format!(
            "database schema v{version} is newer than the supported version v{SCHEMA_VERSION}"
        ));
    }

    for (target, sql) in migrations() {
        if *target > version {
            let tx = conn.transaction().map_err(|e| e.to_string())?;
            tx.execute_batch(sql).map_err(|e| e.to_string())?;
            tx.pragma_update(None, "user_version", *target as i64)
                .map_err(|e| e.to_string())?;
            tx.commit().map_err(|e| e.to_string())?;
            version = *target;
        }
    }

    Ok(version)
}
