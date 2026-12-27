use serde::Deserialize;
use tauri::{AppHandle, Emitter, State};
use tauri_plugin_notification::NotificationExt;
use uuid::Uuid;

use crate::automation::{
    delete_rule, insert_rule, list_logs, list_rules, record_execution, set_rule_enabled,
    AutomationLog, AutomationRule,
};
use crate::state::AppState;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateRuleInput {
    pub name: String,
    pub trigger_type: String,
    pub trigger_value: String,
    pub condition_type: String,
    pub condition_value: Option<String>,
    pub action_type: String,
    pub action_value: String,
}

#[tauri::command]
pub fn create_automation_rule_command(
    state: State<'_, AppState>,
    input: CreateRuleInput,
) -> Result<AutomationRule, String> {
    let conn = state.db.lock().map_err(|_| "database lock is poisoned".to_string())?;
    let rule = AutomationRule {
        id: Uuid::new_v4().to_string(),
        name: input.name,
        enabled: true,
        trigger_type: input.trigger_type,
        trigger_value: input.trigger_value,
        condition_type: input.condition_type,
        condition_value: input.condition_value.unwrap_or_default(),
        action_type: input.action_type,
        action_value: input.action_value,
        last_triggered_at: None,
        created_at: chrono::Utc::now().to_rfc3339(),
    };
    insert_rule(&conn, &rule).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn list_automation_rules_command(state: State<'_, AppState>) -> Result<Vec<AutomationRule>, String> {
    let conn = state.db.lock().map_err(|_| "database lock is poisoned".to_string())?;
    list_rules(&conn).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn toggle_automation_rule_command(
    state: State<'_, AppState>,
    id: String,
    enabled: bool,
) -> Result<(), String> {
    let conn = state.db.lock().map_err(|_| "database lock is poisoned".to_string())?;
    set_rule_enabled(&conn, &id, enabled).map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn delete_automation_rule_command(state: State<'_, AppState>, id: String) -> Result<(), String> {
    let conn = state.db.lock().map_err(|_| "database lock is poisoned".to_string())?;
    delete_rule(&conn, &id).map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn list_automation_logs_command(
    state: State<'_, AppState>,
    limit: Option<i64>,
) -> Result<Vec<AutomationLog>, String> {
    let conn = state.db.lock().map_err(|_| "database lock is poisoned".to_string())?;
    list_logs(&conn, limit.unwrap_or(30)).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn run_automation_rule_now_command(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
) -> Result<(), String> {
    let rule = {
        let conn = state.db.lock().map_err(|_| "database lock is poisoned".to_string())?;
        let rules = list_rules(&conn).map_err(|e| e.to_string())?;
        let found = rules
            .into_iter()
            .find(|r| r.id == id)
            .ok_or_else(|| format!("rule not found: {id}"))?;
        record_execution(&conn, &found, "Manual run");
        found
    };

    dispatch_rule_action(&app, &rule);
    Ok(())
}

pub fn dispatch_rule_action(app: &AppHandle, rule: &AutomationRule) {
    match rule.action_type.as_str() {
        "open_route" => {
            let _ = app.emit("automation:navigate", &rule.action_value);
            let _ = app
                .notification()
                .builder()
                .title(&rule.name)
                .body(&rule.action_value)
                .show();
        }
        "start_focus_mode" => {
            let _ = app.emit("automation:focus", &rule.name);
            let _ = app
                .notification()
                .builder()
                .title(&rule.name)
                .body(if rule.action_value.is_empty() {
                    "Focus mode activated"
                } else {
                    &rule.action_value
                })
                .show();
        }
        _ => {
            let _ = app
                .notification()
                .builder()
                .title(&rule.name)
                .body(&rule.action_value)
                .show();
        }
    }
}
