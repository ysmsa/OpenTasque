use std::fs;
use std::path::Path;

use rusqlite::Connection;
use serde::Serialize;

use crate::automation::list_rules;
use crate::habits::list_habits;
use crate::learn::list_decks;
use crate::notes::list_notes;
use crate::schedule::list_schedule_blocks;
use crate::task::{list_categories, list_tags, list_tasks};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct FullExport {
    exported_at: String,
    tasks: Vec<crate::task::Task>,
    categories: Vec<crate::task::Category>,
    tags: Vec<crate::task::Tag>,
    schedule_blocks: Vec<crate::schedule::ScheduleBlock>,
    notes: Vec<crate::notes::Note>,
    habits: Vec<crate::habits::Habit>,
    decks: Vec<crate::learn::Deck>,
    automation_rules: Vec<crate::automation::AutomationRule>,
}

pub fn export_all_json(conn: &Connection, dest_path: &Path) -> Result<(), String> {
    let now = chrono::Utc::now().to_rfc3339();
    let payload = FullExport {
        exported_at: now.clone(),
        tasks: list_tasks(conn, true).map_err(|e| e.to_string())?,
        categories: list_categories(conn).map_err(|e| e.to_string())?,
        tags: list_tags(conn).map_err(|e| e.to_string())?,
        schedule_blocks: list_schedule_blocks(conn).map_err(|e| e.to_string())?,
        notes: list_notes(conn).map_err(|e| e.to_string())?,
        habits: list_habits(conn, true).map_err(|e| e.to_string())?,
        decks: list_decks(conn, &now).map_err(|e| e.to_string())?,
        automation_rules: list_rules(conn).map_err(|e| e.to_string())?,
    };
    let json = serde_json::to_string_pretty(&payload).map_err(|e| e.to_string())?;
    fs::write(dest_path, json).map_err(|e| e.to_string())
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
    use crate::notes::{insert_note, Note};
    use crate::task::{insert_task, Task};

    #[test]
    fn exports_json_csv_and_markdown() {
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

        let csv_path = dir.join("tasks.csv");
        assert_eq!(export_tasks_csv(&conn, &csv_path).unwrap(), 1);
        assert!(fs::read_to_string(&csv_path).unwrap().contains("\"Write, \"\"clean\"\" code\""));

        let md_dir = dir.join("notes");
        assert_eq!(export_notes_markdown(&conn, &md_dir).unwrap(), 1);
        let _ = fs::remove_dir_all(&dir);
    }
}
