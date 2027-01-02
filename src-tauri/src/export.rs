use std::fs;
use std::path::Path;

use rusqlite::Connection;
use serde::{Deserialize, Serialize};

use crate::automation::{list_rules, AutomationRule};
use crate::focus::{insert_focus_session_raw, list_focus_sessions, FocusSession};
use crate::habits::{list_all_habit_logs, list_habits, Habit, HabitLog};
use crate::learn::{
    insert_deck, insert_flashcard, list_all_flashcards, list_all_review_logs, list_decks, Deck,
    Flashcard, ReviewLogEntry,
};
use crate::notes::{
    insert_folder, insert_note, list_folders, list_notes, Note, NoteFolder,
};
use crate::schedule::{insert_schedule_block, list_schedule_blocks, ScheduleBlock};
use crate::task::{
    insert_category, insert_notification_log, insert_recurrence_rule, insert_reminder,
    insert_subtask, insert_tag, insert_task, list_all_recurrence_rules, list_all_reminders,
    list_all_subtasks, list_all_task_tag_links, list_categories, list_notification_log, list_tags,
    list_tasks, tag_task, Category, NotificationLogEntry, RecurrenceRule, Reminder, Subtask, Tag,
    Task,
};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct TaskTagLink {
    pub task_id: String,
    pub tag_id: String,
}

#[derive(Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct FullExport {
    pub version: u32,
    pub exported_at: String,
    pub categories: Vec<Category>,
    pub tags: Vec<Tag>,
    pub tasks: Vec<Task>,
    pub subtasks: Vec<Subtask>,
    pub task_tags: Vec<TaskTagLink>,
    pub reminders: Vec<Reminder>,
    pub recurrence_rules: Vec<RecurrenceRule>,
    pub notification_log: Vec<NotificationLogEntry>,
    pub schedule_blocks: Vec<ScheduleBlock>,
    pub note_folders: Vec<NoteFolder>,
    pub notes: Vec<Note>,
    pub habits: Vec<Habit>,
    pub habit_logs: Vec<HabitLog>,
    pub decks: Vec<Deck>,
    pub flashcards: Vec<Flashcard>,
    pub review_logs: Vec<ReviewLogEntry>,
    pub automation_rules: Vec<AutomationRule>,
    pub focus_sessions: Vec<FocusSession>,
}

#[derive(Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct ImportReport {
    pub tasks: usize,
    pub subtasks: usize,
    pub notes: usize,
    pub habits: usize,
    pub flashcards: usize,
    pub schedule_blocks: usize,
    pub focus_sessions: usize,
}

pub fn export_all_json(conn: &Connection, dest_path: &Path) -> Result<(), String> {
    let now = chrono::Utc::now().to_rfc3339();
    let task_tags = list_all_task_tag_links(conn)
        .map_err(|e| e.to_string())?
        .into_iter()
        .map(|(task_id, tag_id)| TaskTagLink { task_id, tag_id })
        .collect();

    let payload = FullExport {
        version: 1,
        exported_at: now.clone(),
        categories: list_categories(conn).map_err(|e| e.to_string())?,
        tags: list_tags(conn).map_err(|e| e.to_string())?,
        tasks: list_tasks(conn, true).map_err(|e| e.to_string())?,
        subtasks: list_all_subtasks(conn).map_err(|e| e.to_string())?,
        task_tags,
        reminders: list_all_reminders(conn).map_err(|e| e.to_string())?,
        recurrence_rules: list_all_recurrence_rules(conn).map_err(|e| e.to_string())?,
        notification_log: list_notification_log(conn, 500).map_err(|e| e.to_string())?,
        schedule_blocks: list_schedule_blocks(conn).map_err(|e| e.to_string())?,
        note_folders: list_folders(conn).map_err(|e| e.to_string())?,
        notes: list_notes(conn).map_err(|e| e.to_string())?,
        habits: list_habits(conn, true).map_err(|e| e.to_string())?,
        habit_logs: list_all_habit_logs(conn).map_err(|e| e.to_string())?,
        decks: list_decks(conn, &now).map_err(|e| e.to_string())?,
        flashcards: list_all_flashcards(conn).map_err(|e| e.to_string())?,
        review_logs: list_all_review_logs(conn).map_err(|e| e.to_string())?,
        automation_rules: list_rules(conn).map_err(|e| e.to_string())?,
        focus_sessions: list_focus_sessions(conn).map_err(|e| e.to_string())?,
    };
    let json = serde_json::to_string_pretty(&payload).map_err(|e| e.to_string())?;
    fs::write(dest_path, json).map_err(|e| e.to_string())
}

fn validate_export(data: &FullExport) -> Result<(), String> {
    if data.exported_at.trim().is_empty()
        && data.tasks.is_empty()
        && data.notes.is_empty()
        && data.habits.is_empty()
        && data.decks.is_empty()
        && data.schedule_blocks.is_empty()
    {
        return Err("JSON file does not appear to be an OpenTasque export".to_string());
    }
    if data.tasks.iter().any(|t| t.id.trim().is_empty() || t.title.trim().is_empty()) {
        return Err("invalid task entry: missing id or title".to_string());
    }
    if data.subtasks.iter().any(|s| s.id.trim().is_empty() || s.task_id.trim().is_empty()) {
        return Err("invalid subtask entry: missing id or taskId".to_string());
    }
    if data.notes.iter().any(|n| n.id.trim().is_empty()) {
        return Err("invalid note entry: missing id".to_string());
    }
    Ok(())
}

/// Validates and atomically merges an OpenTasque JSON export without overwriting existing records.
pub fn import_all_json(conn: &mut Connection, src_path: &Path) -> Result<ImportReport, String> {
    let raw = fs::read_to_string(src_path).map_err(|e| e.to_string())?;
    let data: FullExport =
        serde_json::from_str(&raw).map_err(|e| format!("invalid JSON export: {e}"))?;
    validate_export(&data)?;

    let tx = conn.transaction().map_err(|e| e.to_string())?;
    let mut report = ImportReport::default();

    for cat in &data.categories {
        let exists: bool = tx
            .query_row("SELECT EXISTS(SELECT 1 FROM categories WHERE id = ?1)", [&cat.id], |r| r.get(0))
            .map_err(|e| e.to_string())?;
        if !exists {
            insert_category(&tx, cat).map_err(|e| e.to_string())?;
        }
    }

    for tag in &data.tags {
        let exists: bool = tx
            .query_row("SELECT EXISTS(SELECT 1 FROM tags WHERE id = ?1)", [&tag.id], |r| r.get(0))
            .map_err(|e| e.to_string())?;
        if !exists {
            insert_tag(&tx, tag).map_err(|e| e.to_string())?;
        }
    }

    for task in &data.tasks {
        let exists: bool = tx
            .query_row("SELECT EXISTS(SELECT 1 FROM tasks WHERE id = ?1)", [&task.id], |r| r.get(0))
            .map_err(|e| e.to_string())?;
        if !exists {
            insert_task(&tx, task).map_err(|e| e.to_string())?;
            report.tasks += 1;
        }
    }

    for sub in &data.subtasks {
        let exists: bool = tx
            .query_row("SELECT EXISTS(SELECT 1 FROM subtasks WHERE id = ?1)", [&sub.id], |r| r.get(0))
            .map_err(|e| e.to_string())?;
        if !exists {
            let parent_exists: bool = tx
                .query_row("SELECT EXISTS(SELECT 1 FROM tasks WHERE id = ?1)", [&sub.task_id], |r| r.get(0))
                .map_err(|e| e.to_string())?;
            if parent_exists {
                insert_subtask(&tx, sub).map_err(|e| e.to_string())?;
                report.subtasks += 1;
            }
        }
    }

    for link in &data.task_tags {
        let _ = tag_task(&tx, &link.task_id, &link.tag_id);
    }

    for rem in &data.reminders {
        let exists: bool = tx
            .query_row("SELECT EXISTS(SELECT 1 FROM reminders WHERE id = ?1)", [&rem.id], |r| r.get(0))
            .map_err(|e| e.to_string())?;
        if !exists {
            let parent_exists: bool = tx
                .query_row("SELECT EXISTS(SELECT 1 FROM tasks WHERE id = ?1)", [&rem.task_id], |r| r.get(0))
                .map_err(|e| e.to_string())?;
            if parent_exists {
                insert_reminder(&tx, rem).map_err(|e| e.to_string())?;
            }
        }
    }

    for rule in &data.recurrence_rules {
        let exists: bool = tx
            .query_row("SELECT EXISTS(SELECT 1 FROM recurrence_rules WHERE id = ?1)", [&rule.id], |r| r.get(0))
            .map_err(|e| e.to_string())?;
        if !exists {
            let parent_exists: bool = tx
                .query_row("SELECT EXISTS(SELECT 1 FROM tasks WHERE id = ?1)", [&rule.task_id], |r| r.get(0))
                .map_err(|e| e.to_string())?;
            if parent_exists {
                insert_recurrence_rule(&tx, rule).map_err(|e| e.to_string())?;
            }
        }
    }

    for log in &data.notification_log {
        let exists: bool = tx
            .query_row("SELECT EXISTS(SELECT 1 FROM notification_log WHERE id = ?1)", [&log.id], |r| r.get(0))
            .map_err(|e| e.to_string())?;
        if !exists {
            let _ = insert_notification_log(&tx, log);
        }
    }

    for block in &data.schedule_blocks {
        let exists: bool = tx
            .query_row("SELECT EXISTS(SELECT 1 FROM schedule_blocks WHERE id = ?1)", [&block.id], |r| r.get(0))
            .map_err(|e| e.to_string())?;
        if !exists {
            insert_schedule_block(&tx, block).map_err(|e| e.to_string())?;
            report.schedule_blocks += 1;
        }
    }

    for folder in &data.note_folders {
        let exists: bool = tx
            .query_row("SELECT EXISTS(SELECT 1 FROM note_folders WHERE id = ?1)", [&folder.id], |r| r.get(0))
            .map_err(|e| e.to_string())?;
        if !exists {
            insert_folder(&tx, folder).map_err(|e| e.to_string())?;
        }
    }

    for note in &data.notes {
        let exists: bool = tx
            .query_row("SELECT EXISTS(SELECT 1 FROM notes WHERE id = ?1)", [&note.id], |r| r.get(0))
            .map_err(|e| e.to_string())?;
        if !exists {
            insert_note(&tx, note).map_err(|e| e.to_string())?;
            report.notes += 1;
        }
    }

    for habit in &data.habits {
        let exists: bool = tx
            .query_row("SELECT EXISTS(SELECT 1 FROM habits WHERE id = ?1)", [&habit.id], |r| r.get(0))
            .map_err(|e| e.to_string())?;
        if !exists {
            crate::habits::insert_habit(&tx, habit).map_err(|e| e.to_string())?;
            report.habits += 1;
        }
    }

    for hlog in &data.habit_logs {
        tx.execute(
            "INSERT OR IGNORE INTO habit_logs (id, habit_id, log_date, count, note, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            rusqlite::params![&hlog.id, &hlog.habit_id, &hlog.log_date, hlog.count, &hlog.note, &hlog.created_at],
        )
        .map_err(|e| e.to_string())?;
    }

    for deck in &data.decks {
        let exists: bool = tx
            .query_row("SELECT EXISTS(SELECT 1 FROM decks WHERE id = ?1)", [&deck.id], |r| r.get(0))
            .map_err(|e| e.to_string())?;
        if !exists {
            insert_deck(&tx, deck).map_err(|e| e.to_string())?;
        }
    }

    for card in &data.flashcards {
        let exists: bool = tx
            .query_row("SELECT EXISTS(SELECT 1 FROM flashcards WHERE id = ?1)", [&card.id], |r| r.get(0))
            .map_err(|e| e.to_string())?;
        if !exists {
            insert_flashcard(&tx, card).map_err(|e| e.to_string())?;
            report.flashcards += 1;
        }
    }

    for rlog in &data.review_logs {
        tx.execute(
            "INSERT OR IGNORE INTO review_logs (id, card_id, rating, reviewed_at, elapsed_days, scheduled_days)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            rusqlite::params![&rlog.id, &rlog.card_id, rlog.rating, &rlog.reviewed_at, rlog.elapsed_days, rlog.scheduled_days],
        )
        .map_err(|e| e.to_string())?;
    }

    for arule in &data.automation_rules {
        let exists: bool = tx
            .query_row("SELECT EXISTS(SELECT 1 FROM automation_rules WHERE id = ?1)", [&arule.id], |r| r.get(0))
            .map_err(|e| e.to_string())?;
        if !exists {
            crate::automation::insert_rule(&tx, arule).map_err(|e| e.to_string())?;
        }
    }

    for fsess in &data.focus_sessions {
        let exists: bool = tx
            .query_row("SELECT EXISTS(SELECT 1 FROM focus_sessions WHERE id = ?1)", [&fsess.id], |r| r.get(0))
            .map_err(|e| e.to_string())?;
        if !exists {
            insert_focus_session_raw(&tx, fsess).map_err(|e| e.to_string())?;
            report.focus_sessions += 1;
        }
    }

    tx.commit().map_err(|e| e.to_string())?;
    Ok(report)
}

fn csv_escape(raw: &str) -> String {
    if raw.contains(',') || raw.contains('"') || raw.contains('\n') || raw.contains('\r') {
        format!("\"{}\"", raw.replace('"', "\"\""))
    } else {
        raw.to_string()
    }
}

pub fn export_tasks_csv(conn: &Connection, dest_path: &Path) -> Result<usize, String> {
    let tasks = list_tasks(conn, true).map_err(|e| e.to_string())?;
    let mut lines = vec!["id,title,status,priority,due_date,estimated_duration,description".to_string()];
    for t in &tasks {
        let status = serde_json::to_string(&t.status).unwrap_or_default().replace('"', "");
        let priority = serde_json::to_string(&t.priority).unwrap_or_default().replace('"', "");
        lines.push(format!(
            "{},{},{},{},{},{},{}",
            csv_escape(&t.id),
            csv_escape(&t.title),
            csv_escape(&status),
            csv_escape(&priority),
            csv_escape(t.due_date.as_deref().unwrap_or("")),
            t.estimated_duration,
            csv_escape(&t.description),
        ));
    }
    fs::write(dest_path, lines.join("\n")).map_err(|e| e.to_string())?;
    Ok(tasks.len())
}

fn sanitize_filename(raw: &str) -> String {
    let cleaned: String = raw
        .chars()
        .map(|c| match c {
            '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*' => '_',
            _ => c,
        })
        .collect();
    let trimmed = cleaned.trim();
    if trimmed.is_empty() {
        "untitled".to_string()
    } else {
        trimmed.to_string()
    }
}

pub fn export_notes_markdown(conn: &Connection, dir_path: &Path) -> Result<usize, String> {
    fs::create_dir_all(dir_path).map_err(|e| e.to_string())?;
    let notes = list_notes(conn).map_err(|e| e.to_string())?;
    for (idx, note) in notes.iter().enumerate() {
        let base = sanitize_filename(&note.title);
        let file = dir_path.join(format!("{base}-{}.md", idx + 1));
        let body = format!("# {}\n\n{}\n", note.title, note.content);
        fs::write(file, body).map_err(|e| e.to_string())?;
    }
    Ok(notes.len())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::open_in_memory;
    use crate::notes::Note;
    use crate::task::{insert_subtask, insert_task, Subtask, Task};

    #[test]
    fn exports_and_imports_json_atomically_without_overwriting() {
        let conn = open_in_memory();
        insert_task(
            &conn,
            &Task {
                id: "t1".into(),
                title: "Write, \"clean\" code".into(),
                created_at: "2026-12-30T00:00:00Z".into(),
                updated_at: "2026-12-30T00:00:00Z".into(),
                ..Default::default()
            },
        )
        .unwrap();
        insert_subtask(
            &conn,
            &Subtask {
                id: "s1".into(),
                task_id: "t1".into(),
                title: "Sub".into(),
                due_date: Some("2027-01-05".into()),
                ..Default::default()
            },
        )
        .unwrap();
        insert_note(
            &conn,
            &Note {
                id: "n1".into(),
                title: "Spec/Draft".into(),
                content: "Hello".into(),
                created_at: "2026-12-30T00:00:00Z".into(),
                updated_at: "2026-12-30T00:00:00Z".into(),
                ..Default::default()
            },
        )
        .unwrap();

        let dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("target")
            .join("test_export_tmp");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();

        let json_path = dir.join("all.json");
        export_all_json(&conn, &json_path).unwrap();
        assert!(fs::read_to_string(&json_path).unwrap().contains("Spec/Draft"));

        // Import into a fresh database
        let mut fresh = open_in_memory();
        insert_task(
            &fresh,
            &Task {
                id: "t1".into(),
                title: "Existing Local Title".into(),
                created_at: "2027-01-01T00:00:00Z".into(),
                updated_at: "2027-01-01T00:00:00Z".into(),
                ..Default::default()
            },
        )
        .unwrap();

        let report = import_all_json(&mut fresh, &json_path).unwrap();
        // t1 already existed so it must NOT be overwritten
        assert_eq!(report.tasks, 0);
        assert_eq!(report.subtasks, 1);
        assert_eq!(report.notes, 1);
        assert_eq!(
            crate::task::get_task(&fresh, "t1").unwrap().unwrap().title,
            "Existing Local Title"
        );

        // Corrupted JSON must be rejected
        let bad_path = dir.join("bad.json");
        fs::write(&bad_path, "{broken json").unwrap();
        assert!(import_all_json(&mut fresh, &bad_path).is_err());

        let csv_path = dir.join("tasks.csv");
        assert_eq!(export_tasks_csv(&conn, &csv_path).unwrap(), 1);
        assert!(fs::read_to_string(&csv_path).unwrap().contains("\"Write, \"\"clean\"\" code\""));

        let md_dir = dir.join("notes");
        assert_eq!(export_notes_markdown(&conn, &md_dir).unwrap(), 1);
        let _ = fs::remove_dir_all(&dir);
    }
}
