//! OpenTasque — local-first personal management and productivity center.
//!
//! Tauri entry point: installs plugins, opens the SQLite database inside the
//! per-user app data directory and registers the command handlers exposed to
//! the React frontend.

mod automation;
mod backup;
mod commands;
mod db;
mod export;
mod focus;
mod fsrs;
mod habits;
mod learn;
mod notes;
mod recurrence;
mod reminders;
mod schedule;
mod settings;
mod state;
mod task;

use std::sync::Mutex;

use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    Emitter, Manager, WindowEvent,
};

use crate::state::AppState;

fn show_main_window(app: &tauri::AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            Some(vec!["--minimized"]),
        ))
        .plugin(tauri_plugin_notification::init())
        .setup(|app| {
            let data_dir = app.path().app_data_dir()?;
            std::fs::create_dir_all(&data_dir)?;

            let db_path = data_dir.join("opentasque.db");
            let _ = backup::auto_backup_on_startup(&data_dir, &db_path);
            let conn = db::open(&db_path)
                .map_err(|message| -> Box<dyn std::error::Error> { message.into() })?;

            app.manage(AppState {
                db: Mutex::new(conn),
                db_path,
            });

            let show_item = MenuItem::with_id(app, "show", "OpenTasque", true, None::<&str>)?;
            let new_task_item = MenuItem::with_id(app, "new_task", "New Task", true, None::<&str>)?;
            let quit_item = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
            let tray_menu = Menu::with_items(app, &[&show_item, &new_task_item, &quit_item])?;

            let mut tray_builder = TrayIconBuilder::with_id("main-tray")
                .menu(&tray_menu)
                .tooltip("OpenTasque")
                .show_menu_on_left_click(false)
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "show" => show_main_window(app),
                    "new_task" => {
                        show_main_window(app);
                        let _ = app.emit("tray:new-task", ());
                    }
                    "quit" => app.exit(0),
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        show_main_window(tray.app_handle());
                    }
                });

            if let Some(icon) = app.default_window_icon() {
                tray_builder = tray_builder.icon(icon.clone());
            }
            tray_builder.build(app)?;

            reminders::start_scheduler(app.handle().clone());
            if std::env::args().any(|a| a == "--minimized") {
                if let Some(window) = app.get_webview_window("main") {
                    let _ = window.hide();
                }
            }
            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                let minimize_to_tray = {
                    let state = window.state::<AppState>();
                    state
                        .db
                        .lock()
                        .map(|conn| crate::settings::load(&conn).minimize_to_tray)
                        .unwrap_or(true)
                };
                if minimize_to_tray {
                    api.prevent_close();
                    let _ = window.hide();
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::app::get_app_info,
            commands::app::send_test_notification,
            commands::app::get_autostart_enabled,
            commands::app::set_autostart_enabled,
            commands::settings::get_settings,
            commands::settings::update_settings,
            commands::tasks::create_task,
            commands::tasks::get_task_command,
            commands::tasks::list_tasks_command,
            commands::tasks::update_task_command,
            commands::tasks::delete_task_command,
            commands::tasks::create_subtask,
            commands::tasks::list_subtasks_command,
            commands::tasks::toggle_subtask_command,
            commands::tasks::update_subtask_command,
            commands::tasks::delete_subtask_command,
            commands::tasks::list_all_subtasks_command,
            commands::tasks::create_category,
            commands::tasks::list_categories_command,
            commands::tasks::update_category_command,
            commands::tasks::delete_category_command,
            commands::tasks::create_tag,
            commands::tasks::list_tags_command,
            commands::tasks::update_tag_command,
            commands::tasks::delete_tag_command,
            commands::tasks::tag_task_command,
            commands::tasks::untag_task_command,
            commands::tasks::list_task_tag_ids_command,
            commands::tasks::list_all_task_tags_command,
            commands::tasks::create_reminder,
            commands::tasks::list_reminders_command,
            commands::tasks::list_all_reminders_command,
            commands::tasks::delete_reminder_command,
            commands::tasks::snooze_reminder_command,
            commands::tasks::dismiss_reminder_command,
            commands::tasks::list_notification_log_command,
            commands::tasks::clear_notification_log_command,
            commands::tasks::create_recurrence_rule,
            commands::tasks::list_recurrence_rules_command,
            commands::tasks::update_recurrence_rule_command,
            commands::tasks::delete_recurrence_rule_command,
            commands::notes::create_note_folder_command,
            commands::notes::list_note_folders_command,
            commands::notes::delete_note_folder_command,
            commands::notes::create_note_command,
            commands::notes::list_notes_command,
            commands::notes::update_note_command,
            commands::notes::delete_note_command,
            commands::notes::get_or_create_daily_note_command,
            commands::notes::search_notes_command,
            commands::notes::list_note_backlinks_command,
            commands::habits::create_habit_command,
            commands::habits::update_habit_command,
            commands::habits::delete_habit_command,
            commands::habits::list_habits_command,
            commands::habits::log_habit_command,
            commands::schedule::create_schedule_block_command,
            commands::schedule::update_schedule_block_command,
            commands::schedule::delete_schedule_block_command,
            commands::schedule::list_schedule_blocks_command,
            commands::learn::create_deck_command,
            commands::learn::update_deck_command,
            commands::learn::delete_deck_command,
            commands::learn::list_decks_command,
            commands::learn::create_flashcard_command,
            commands::learn::list_flashcards_command,
            commands::learn::list_due_flashcards_command,
            commands::learn::delete_flashcard_command,
            commands::learn::preview_card_intervals_command,
            commands::learn::review_flashcard_command,
            commands::learn::generate_cards_from_note_command,
            commands::learn::get_learn_stats_command,
            commands::automation::create_automation_rule_command,
            commands::automation::list_automation_rules_command,
            commands::automation::toggle_automation_rule_command,
            commands::automation::delete_automation_rule_command,
            commands::automation::list_automation_logs_command,
            commands::automation::run_automation_rule_now_command,
            commands::data::create_encrypted_backup_command,
            commands::data::restore_encrypted_backup_command,
            commands::data::export_data_command,
            commands::data::import_json_command,
            commands::focus::get_focus_state_command,
            commands::focus::save_focus_state_command,
            commands::focus::complete_focus_session_command,
            commands::focus::get_focus_stats_command,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
