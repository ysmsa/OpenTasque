use std::path::PathBuf;

use tauri::{Manager, State};

use crate::backup::{create_encrypted_backup, restore_encrypted_backup};
use crate::export::{
    export_all_json, export_notes_markdown, export_tasks_csv, import_all_json, ImportReport,
};
use crate::state::AppState;

fn exports_dir(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    let base = app
        .path()
        .document_dir()
        .or_else(|_| app.path().app_data_dir())
        .map_err(|e| e.to_string())?;
    let dir = base.join("OpenTasque Exports");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir)
}

#[tauri::command]
pub fn create_encrypted_backup_command(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    password: String,
) -> Result<String, String> {
    let dir = exports_dir(&app)?;
    let stamp = chrono::Local::now().format("%Y%m%d-%H%M%S");
    let dest = dir.join(format!("opentasque-backup-{stamp}.otbak"));
    let _conn = state.db.lock().map_err(|_| "database lock is poisoned".to_string())?;
    create_encrypted_backup(&state.db_path, &password, &dest)?;
    Ok(dest.to_string_lossy().into_owned())
}

#[tauri::command]
pub fn restore_encrypted_backup_command(
    state: State<'_, AppState>,
    backup_path: String,
    password: String,
) -> Result<(), String> {
    let _conn = state.db.lock().map_err(|_| "database lock is poisoned".to_string())?;
    restore_encrypted_backup(PathBuf::from(backup_path).as_path(), &password, &state.db_path)
}

#[tauri::command]
pub fn export_data_command(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    format: String,
) -> Result<String, String> {
    let dir = exports_dir(&app)?;
    let stamp = chrono::Local::now().format("%Y%m%d-%H%M%S");
    let conn = state.db.lock().map_err(|_| "database lock is poisoned".to_string())?;

    match format.as_str() {
        "csv" => {
            let dest = dir.join(format!("opentasque-tasks-{stamp}.csv"));
            export_tasks_csv(&conn, &dest)?;
            Ok(dest.to_string_lossy().into_owned())
        }
        "markdown" => {
            let dest = dir.join(format!("opentasque-notes-{stamp}"));
            export_notes_markdown(&conn, &dest)?;
            Ok(dest.to_string_lossy().into_owned())
        }
        _ => {
            let dest = dir.join(format!("opentasque-export-{stamp}.json"));
            export_all_json(&conn, &dest)?;
            Ok(dest.to_string_lossy().into_owned())
        }
    }
}

#[tauri::command]
pub fn import_json_command(
    state: State<'_, AppState>,
    json_path: String,
) -> Result<ImportReport, String> {
    let mut conn = state.db.lock().map_err(|_| "database lock is poisoned".to_string())?;
    import_all_json(&mut conn, PathBuf::from(json_path).as_path())
}
