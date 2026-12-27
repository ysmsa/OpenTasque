//! Local Trigger -> Condition -> Action automation engine.

use chrono::{Datelike, Local, NaiveTime};
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct AutomationRule {
    pub id: String,
    pub name: String,
    pub enabled: bool,
    /// `time_of_day` | `idle_minutes` | `app_start`
    pub trigger_type: String,
    pub trigger_value: String,
    /// `always` | `has_due_cards` | `has_open_tasks` | `weekday_only`
    pub condition_type: String,
    pub condition_value: String,
    /// `send_notification` | `open_route` | `start_focus_mode`
    pub action_type: String,
    pub action_value: String,
    pub last_triggered_at: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct AutomationLog {
    pub id: String,
    pub rule_id: Option<String>,
    pub rule_name: String,
    pub summary: String,
    pub executed_at: String,
}

pub fn insert_rule(conn: &Connection, rule: &AutomationRule) -> rusqlite::Result<AutomationRule> {
    conn.execute(
        "INSERT INTO automation_rules (id, name, enabled, trigger_type, trigger_value,
             condition_type, condition_value, action_type, action_value, last_triggered_at, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
        rusqlite::params![
            &rule.id,
            &rule.name,
            rule.enabled as i32,
            &rule.trigger_type,
            &rule.trigger_value,
            &rule.condition_type,
            &rule.condition_value,
            &rule.action_type,
            &rule.action_value,
            &rule.last_triggered_at,
            &rule.created_at,
        ],
    )?;
    Ok(rule.clone())
}

pub fn list_rules(conn: &Connection) -> rusqlite::Result<Vec<AutomationRule>> {
    let mut stmt = conn.prepare(
        "SELECT id, name, enabled, trigger_type, trigger_value, condition_type, condition_value,
                action_type, action_value, last_triggered_at, created_at
         FROM automation_rules ORDER BY created_at ASC",
    )?;
    let rows = stmt.query_map([], |row| {
        Ok(AutomationRule {
            id: row.get(0)?,
            name: row.get(1)?,
            enabled: row.get::<_, i32>(2)? != 0,
            trigger_type: row.get(3)?,
            trigger_value: row.get(4)?,
            condition_type: row.get(5)?,
            condition_value: row.get(6)?,
            action_type: row.get(7)?,
            action_value: row.get(8)?,
            last_triggered_at: row.get(9)?,
            created_at: row.get(10)?,
        })
    })?;
    let mut out = Vec::new();
    for r in rows {
        out.push(r?);
    }
    Ok(out)
}

pub fn set_rule_enabled(conn: &Connection, id: &str, enabled: bool) -> rusqlite::Result<usize> {
    conn.execute(
        "UPDATE automation_rules SET enabled = ?2 WHERE id = ?1",
        (id, enabled as i32),
    )
}

pub fn delete_rule(conn: &Connection, id: &str) -> rusqlite::Result<usize> {
    conn.execute("DELETE FROM automation_rules WHERE id = ?1", [id])
}

pub fn mark_rule_triggered(conn: &Connection, id: &str, at_iso: &str) -> rusqlite::Result<usize> {
    conn.execute(
        "UPDATE automation_rules SET last_triggered_at = ?2 WHERE id = ?1",
        [id, at_iso],
    )
}

pub fn insert_log(conn: &Connection, log: &AutomationLog) -> rusqlite::Result<()> {
    conn.execute(
        "INSERT INTO automation_logs (id, rule_id, rule_name, summary, executed_at)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        (&log.id, &log.rule_id, &log.rule_name, &log.summary, &log.executed_at),
    )?;
    Ok(())
}

pub fn list_logs(conn: &Connection, limit: i64) -> rusqlite::Result<Vec<AutomationLog>> {
    let mut stmt = conn.prepare(
        "SELECT id, rule_id, rule_name, summary, executed_at
         FROM automation_logs ORDER BY executed_at DESC LIMIT ?1",
    )?;
    let rows = stmt.query_map([limit], |row| {
        Ok(AutomationLog {
            id: row.get(0)?,
            rule_id: row.get(1)?,
            rule_name: row.get(2)?,
            summary: row.get(3)?,
            executed_at: row.get(4)?,
        })
    })?;
    let mut out = Vec::new();
    for r in rows {
        out.push(r?);
    }
    Ok(out)
}

/// Evaluates whether a rule's condition holds right now.
pub fn evaluate_condition(conn: &Connection, rule: &AutomationRule, now_iso: &str) -> bool {
    match rule.condition_type.as_str() {
        "has_due_cards" => {
            let count: i64 = conn
                .query_row(
                    "SELECT COUNT(*) FROM flashcards WHERE due_at <= ?1",
                    [now_iso],
                    |r| r.get(0),
                )
                .unwrap_or(0);
            count > 0
        }
        "has_open_tasks" => {
            let count: i64 = conn
                .query_row(
                    "SELECT COUNT(*) FROM tasks WHERE status IN ('todo', 'in_progress')",
                    [],
                    |r| r.get(0),
                )
                .unwrap_or(0);
            count > 0
        }
        "weekday_only" => {
            let wd = Local::now().weekday().number_from_monday();
            wd <= 5
        }
        _ => true,
    }
}

/// Returns system idle duration in minutes on Windows (0 on non-Windows).
#[cfg(windows)]
pub fn system_idle_minutes() -> u32 {
    #[repr(C)]
    struct LastInputInfo {
        cb_size: u32,
        dw_time: u32,
    }
    unsafe extern "system" {
        fn GetLastInputInfo(plii: *mut LastInputInfo) -> i32;
        fn GetTickCount() -> u32;
    }
    unsafe {
        let mut info = LastInputInfo {
            cb_size: std::mem::size_of::<LastInputInfo>() as u32,
            dw_time: 0,
        };
        if GetLastInputInfo(&mut info) != 0 {
            let elapsed_ms = GetTickCount().wrapping_sub(info.dw_time);
            return elapsed_ms / 60_000;
        }
    }
    0
}

#[cfg(not(windows))]
pub fn system_idle_minutes() -> u32 {
    0
}

/// Checks if a rule should fire during periodic background polling.
pub fn should_fire_periodic(rule: &AutomationRule, idle_mins: u32) -> bool {
    if !rule.enabled {
        return false;
    }
    let now_local = Local::now();
    let today_prefix = now_local.format("%Y-%m-%d").to_string();
    let already_today = rule
        .last_triggered_at
        .as_deref()
        .map(|s| s.starts_with(&today_prefix))
        .unwrap_or(false);

    match rule.trigger_type.as_str() {
        "time_of_day" => {
            if already_today {
                return false;
            }
            if let Ok(target) = NaiveTime::parse_from_str(rule.trigger_value.trim(), "%H:%M") {
                let now_t = now_local.time();
                let end_t = target + chrono::Duration::minutes(5);
                return now_t >= target && now_t <= end_t;
            }
            false
        }
        "idle_minutes" => {
            let threshold: u32 = rule.trigger_value.trim().parse().unwrap_or(15).max(1);
            if idle_mins < threshold {
                return false;
            }
            // Cooldown: at least 30 minutes between idle triggers
            if let Some(ref prev) = rule.last_triggered_at {
                if let Ok(prev_dt) = chrono::DateTime::parse_from_rfc3339(prev) {
                    let mins_since = (chrono::Utc::now() - prev_dt.with_timezone(&chrono::Utc))
                        .num_minutes();
                    if mins_since < 30 {
                        return false;
                    }
                }
            }
            true
        }
        _ => false,
    }
}

pub fn record_execution(conn: &Connection, rule: &AutomationRule, summary: &str) {
    let now = chrono::Utc::now().to_rfc3339();
    let _ = mark_rule_triggered(conn, &rule.id, &now);
    let _ = insert_log(
        conn,
        &AutomationLog {
            id: Uuid::new_v4().to_string(),
            rule_id: Some(rule.id.clone()),
            rule_name: rule.name.clone(),
            summary: summary.to_string(),
            executed_at: now,
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::open_in_memory;

    #[test]
    fn rule_crud_and_conditions() {
        let conn = open_in_memory();
        let rule = AutomationRule {
            id: "a1".into(),
            name: "Daily FSRS".into(),
            enabled: true,
            trigger_type: "time_of_day".into(),
            trigger_value: "14:00".into(),
            condition_type: "has_open_tasks".into(),
            action_type: "open_route".into(),
            action_value: "/learn".into(),
            created_at: "2026-12-27T00:00:00Z".into(),
            ..Default::default()
        };
        insert_rule(&conn, &rule).unwrap();
        assert_eq!(list_rules(&conn).unwrap().len(), 1);
        assert!(!evaluate_condition(&conn, &rule, "2026-12-27T14:00:00Z"));

        set_rule_enabled(&conn, "a1", false).unwrap();
        assert!(!list_rules(&conn).unwrap()[0].enabled);

        record_execution(&conn, &rule, "Navigated to /learn");
        assert_eq!(list_logs(&conn, 10).unwrap().len(), 1);

        delete_rule(&conn, "a1").unwrap();
        assert!(list_rules(&conn).unwrap().is_empty());
    }
}
