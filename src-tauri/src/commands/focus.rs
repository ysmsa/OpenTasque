use tauri::State;

use crate::focus::{
    complete_session, get_focus_stats, load_timer_state, save_timer_state, FocusSession,
    FocusStats, FocusTimerState,
};
use crate::state::AppState;

#[tauri::command]
pub fn get_focus_state_command(state: State<'_, AppState>) -> Result<FocusTimerState, String> {
    let conn = state.db.lock().map_err(|_| "database lock is poisoned".to_string())?;
    load_timer_state(&conn).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn save_focus_state_command(
    state: State<'_, AppState>,
    timer_state: FocusTimerState,
) -> Result<(), String> {
    let conn = state.db.lock().map_err(|_| "database lock is poisoned".to_string())?;
    save_timer_state(&conn, &timer_state).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn complete_focus_session_command(
    state: State<'_, AppState>,
    task_id: Option<String>,
    mode: String,
    planned_minutes: i32,
    elapsed_seconds: i32,
) -> Result<FocusSession, String> {
    let mut conn = state.db.lock().map_err(|_| "database lock is poisoned".to_string())?;
    complete_session(&mut conn, task_id.as_deref(), &mode, planned_minutes, elapsed_seconds)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_focus_stats_command(state: State<'_, AppState>) -> Result<FocusStats, String> {
    let conn = state.db.lock().map_err(|_| "database lock is poisoned".to_string())?;
    get_focus_stats(&conn).map_err(|e| e.to_string())
}
