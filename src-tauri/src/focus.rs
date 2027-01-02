use chrono::{Duration, Local};
use rusqlite::{Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct FocusSession {
    pub id: String,
    pub task_id: Option<String>,
    pub mode: String,
    pub planned_minutes: i32,
    pub elapsed_seconds: i32,
    pub status: String,
    pub started_at: String,
    pub ended_at: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct FocusTimerState {
    pub task_id: Option<String>,
    pub mode: String,
    pub work_minutes: i32,
    pub break_minutes: i32,
    pub remaining_seconds: i32,
    pub running: bool,
    pub auto_cycle: bool,
    pub completed_cycles: i32,
    pub updated_at: String,
}

impl Default for FocusTimerState {
    fn default() -> Self {
        Self {
            task_id: None,
            mode: "focus".to_string(),
            work_minutes: 25,
            break_minutes: 5,
            remaining_seconds: 25 * 60,
            running: false,
            auto_cycle: true,
            completed_cycles: 0,
            updated_at: String::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct FocusStats {
    pub today_minutes: i32,
    pub week_minutes: i32,
    pub completed_sessions: i32,
    pub recent_sessions: Vec<FocusSession>,
}

pub fn load_timer_state(conn: &Connection) -> rusqlite::Result<FocusTimerState> {
    let row = conn
        .query_row(
            "SELECT task_id, mode, work_minutes, break_minutes, remaining_seconds,
                    running, auto_cycle, completed_cycles, updated_at
             FROM focus_timer_state WHERE id = 1",
            [],
            |r| {
                Ok(FocusTimerState {
                    task_id: r.get(0)?,
                    mode: r.get(1)?,
                    work_minutes: r.get(2)?,
                    break_minutes: r.get(3)?,
                    remaining_seconds: r.get(4)?,
                    running: r.get::<_, i32>(5)? != 0,
                    auto_cycle: r.get::<_, i32>(6)? != 0,
                    completed_cycles: r.get(7)?,
                    updated_at: r.get(8)?,
                })
            },
        )
        .optional()?;
    Ok(row.unwrap_or_default())
}

pub fn save_timer_state(conn: &Connection, state: &FocusTimerState) -> rusqlite::Result<()> {
    let now = chrono::Utc::now().to_rfc3339();
    conn.execute(
        "INSERT INTO focus_timer_state (id, task_id, mode, work_minutes, break_minutes,
             remaining_seconds, running, auto_cycle, completed_cycles, updated_at)
         VALUES (1, ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
         ON CONFLICT(id) DO UPDATE SET
             task_id = excluded.task_id,
             mode = excluded.mode,
             work_minutes = excluded.work_minutes,
             break_minutes = excluded.break_minutes,
             remaining_seconds = excluded.remaining_seconds,
             running = excluded.running,
             auto_cycle = excluded.auto_cycle,
             completed_cycles = excluded.completed_cycles,
             updated_at = excluded.updated_at",
        rusqlite::params![
            &state.task_id,
            &state.mode,
            state.work_minutes.max(1),
            state.break_minutes.max(1),
            state.remaining_seconds.max(0),
            state.running as i32,
            state.auto_cycle as i32,
            state.completed_cycles.max(0),
            &now,
        ],
    )?;
    Ok(())
}

/// Logs a completed focus/break session and adds elapsed minutes to the linked task's `actual_duration`.
pub fn complete_session(
    conn: &mut Connection,
    task_id: Option<&str>,
    mode: &str,
    planned_minutes: i32,
    elapsed_seconds: i32,
) -> rusqlite::Result<FocusSession> {
    let tx = conn.transaction()?;
    let now = chrono::Utc::now();
    let ended_at = now.to_rfc3339();
    let started_at = (now - Duration::seconds(elapsed_seconds.max(0) as i64)).to_rfc3339();
    let session = FocusSession {
        id: Uuid::new_v4().to_string(),
        task_id: task_id.map(|s| s.to_string()),
        mode: mode.to_string(),
        planned_minutes: planned_minutes.max(1),
        elapsed_seconds: elapsed_seconds.max(0),
        status: "completed".to_string(),
        started_at,
        ended_at: Some(ended_at.clone()),
    };

    tx.execute(
        "INSERT INTO focus_sessions (id, task_id, mode, planned_minutes, elapsed_seconds, status, started_at, ended_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        rusqlite::params![
            &session.id,
            &session.task_id,
            &session.mode,
            session.planned_minutes,
            session.elapsed_seconds,
            &session.status,
            &session.started_at,
            &session.ended_at,
        ],
    )?;

    if mode == "focus" {
        if let Some(tid) = task_id {
            let add_mins = ((elapsed_seconds as f64) / 60.0).round().max(1.0) as i64;
            tx.execute(
                "UPDATE tasks SET actual_duration = actual_duration + ?2, updated_at = ?3 WHERE id = ?1",
                rusqlite::params![tid, add_mins, &ended_at],
            )?;
        }
    }

    tx.commit()?;
    Ok(session)
}

pub fn list_focus_sessions(conn: &Connection) -> rusqlite::Result<Vec<FocusSession>> {
    let mut stmt = conn.prepare(
        "SELECT id, task_id, mode, planned_minutes, elapsed_seconds, status, started_at, ended_at
         FROM focus_sessions ORDER BY started_at DESC",
    )?;
    let rows = stmt.query_map([], |r| {
        Ok(FocusSession {
            id: r.get(0)?,
            task_id: r.get(1)?,
            mode: r.get(2)?,
            planned_minutes: r.get(3)?,
            elapsed_seconds: r.get(4)?,
            status: r.get(5)?,
            started_at: r.get(6)?,
            ended_at: r.get(7)?,
        })
    })?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row?);
    }
    Ok(out)
}

pub fn insert_focus_session_raw(conn: &Connection, s: &FocusSession) -> rusqlite::Result<()> {
    conn.execute(
        "INSERT OR IGNORE INTO focus_sessions (id, task_id, mode, planned_minutes, elapsed_seconds, status, started_at, ended_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        rusqlite::params![
            &s.id,
            &s.task_id,
            &s.mode,
            s.planned_minutes,
            s.elapsed_seconds,
            &s.status,
            &s.started_at,
            &s.ended_at,
        ],
    )?;
    Ok(())
}

pub fn get_focus_stats(conn: &Connection) -> rusqlite::Result<FocusStats> {
    let now_local = Local::now();
    let today_prefix = now_local.format("%Y-%m-%d").to_string();
    let week_start = (now_local - Duration::days(6)).format("%Y-%m-%d").to_string();

    let all = list_focus_sessions(conn)?;
    let mut today_secs = 0i64;
    let mut week_secs = 0i64;
    let mut completed_sessions = 0i32;

    for s in &all {
        if s.mode != "focus" || s.status != "completed" {
            continue;
        }
        completed_sessions += 1;
        let date_part = s.started_at.get(..10).unwrap_or("");
        if date_part == today_prefix {
            today_secs += s.elapsed_seconds as i64;
        }
        if date_part >= week_start.as_str() {
            week_secs += s.elapsed_seconds as i64;
        }
    }

    Ok(FocusStats {
        today_minutes: (today_secs / 60) as i32,
        week_minutes: (week_secs / 60) as i32,
        completed_sessions,
        recent_sessions: all.into_iter().take(10).collect(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::open_in_memory;
    use crate::task::{get_task, insert_task, Task};

    #[test]
    fn focus_session_updates_task_actual_duration_and_persists_state() {
        let mut conn = open_in_memory();
        insert_task(
            &conn,
            &Task {
                id: "t1".into(),
                title: "Study Rust".into(),
                created_at: "2027-01-02T00:00:00Z".into(),
                updated_at: "2027-01-02T00:00:00Z".into(),
                ..Default::default()
            },
        )
        .unwrap();

        let st = FocusTimerState {
            task_id: Some("t1".into()),
            mode: "focus".into(),
            work_minutes: 25,
            break_minutes: 5,
            remaining_seconds: 1200,
            running: true,
            auto_cycle: true,
            completed_cycles: 1,
            updated_at: String::new(),
        };
        save_timer_state(&conn, &st).unwrap();
        let loaded = load_timer_state(&conn).unwrap();
        assert_eq!(loaded.remaining_seconds, 1200);
        assert_eq!(loaded.task_id.as_deref(), Some("t1"));

        complete_session(&mut conn, Some("t1"), "focus", 25, 1500).unwrap();
        let task = get_task(&conn, "t1").unwrap().unwrap();
        assert_eq!(task.actual_duration, 25);

        let stats = get_focus_stats(&conn).unwrap();
        assert_eq!(stats.completed_sessions, 1);
        assert_eq!(stats.today_minutes, 25);
    }
}
