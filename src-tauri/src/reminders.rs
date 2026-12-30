//! Unified background notification scheduler.
//!
//! Runs a lightweight loop checking SQLite every 15 seconds for:
//! 1. Due task reminders (`datetime`, `interval`, `snooze_until`)
//! 2. Upcoming Working Schedule blocks (`notify_before_minutes`)
//! 3. Daily Habit reminders (`reminder_time`, skipped if already completed today)

use std::time::Duration;

use chrono::{Datelike, Local, NaiveTime};
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_notification::NotificationExt;
use uuid::Uuid;

use crate::automation::{
    evaluate_condition, list_rules, record_execution, should_fire_periodic, system_idle_minutes,
    AutomationRule,
};
use crate::commands::automation::dispatch_rule_action;
use crate::habits::{list_habits_with_stats, mark_habit_notified};
use crate::schedule::{list_schedule_blocks, mark_schedule_block_notified};
use crate::state::AppState;
use crate::task::{
    get_task, insert_notification_log, list_due_reminders, mark_reminder_fired,
    reminder_channel_key, NotificationLogEntry, ReminderTriggerType,
};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReminderFiredPayload {
    pub reminder_id: String,
    pub task_id: String,
    pub title: String,
    pub body: String,
    pub channel: String,
    pub fired_at: String,
}

#[derive(Debug)]
struct ToastDispatch {
    title: String,
    body: String,
    modal_payload: Option<ReminderFiredPayload>,
}

/// Starts the background reminder polling thread.
pub fn start_scheduler(app: AppHandle) {
    std::thread::spawn(move || loop {
        std::thread::sleep(Duration::from_secs(15));
        process_due_notifications(&app);
    });
}

fn parse_hhmm(raw: &str) -> Option<NaiveTime> {
    NaiveTime::parse_from_str(raw.trim(), "%H:%M").ok()
}

fn process_due_notifications(app: &AppHandle) {
    let state = app.state::<AppState>();
    let now_utc = chrono::Utc::now();
    let now_iso = now_utc.to_rfc3339();
    let now_local = Local::now();
    let today_iso = now_local.format("%Y-%m-%d").to_string();
    let local_time = now_local.time();
    let today_weekday = now_local.weekday().number_from_monday() as i32;

    let (dispatches, triggered_rules): (Vec<ToastDispatch>, Vec<AutomationRule>) = {
        let Ok(conn) = state.db.lock() else {
            return;
        };

        let settings = crate::settings::load(&conn);
        if !settings.notifications_enabled {
            return;
        }

        let mut out = Vec::new();

        // 1. Task reminders
        if let Ok(due) = list_due_reminders(&conn, &now_iso) {
            for rem in due {
                let Ok(Some(task)) = get_task(&conn, &rem.task_id) else {
                    continue;
                };

                let next_trigger = if rem.trigger_type == ReminderTriggerType::Interval
                    && rem.repeat_interval_minutes > 0
                {
                    Some(
                        (now_utc + chrono::Duration::minutes(rem.repeat_interval_minutes as i64))
                            .to_rfc3339(),
                    )
                } else {
                    None
                };

                if mark_reminder_fired(&conn, &rem.id, &now_iso, next_trigger.as_deref()).is_err() {
                    continue;
                }

                let body = if task.description.trim().is_empty() {
                    task.due_date.clone().unwrap_or_default()
                } else {
                    task.description.clone()
                };

                let _ = insert_notification_log(
                    &conn,
                    &NotificationLogEntry {
                        id: Uuid::new_v4().to_string(),
                        reminder_id: Some(rem.id.clone()),
                        task_id: Some(task.id.clone()),
                        title: task.title.clone(),
                        body: body.clone(),
                        fired_at: now_iso.clone(),
                        action: "shown".to_string(),
                    },
                );

                out.push(ToastDispatch {
                    title: task.title.clone(),
                    body: body.clone(),
                    modal_payload: Some(ReminderFiredPayload {
                        reminder_id: rem.id,
                        task_id: task.id,
                        title: task.title,
                        body,
                        channel: reminder_channel_key(rem.channel).to_string(),
                        fired_at: now_iso.clone(),
                    }),
                });
            }
        }

        // 2. Working Schedule blocks
        let default_channel = if settings.notification_popup_enabled {
            "modal"
        } else if settings.notification_sound_enabled {
            "sound"
        } else {
            "toast"
        };

        if settings.schedule_notifications_enabled {
            if let Ok(blocks) = list_schedule_blocks(&conn) {
                for block in blocks {
                    if block.day_of_week != today_weekday || block.notify_before_minutes < 0 {
                        continue;
                    }
                    if block.last_notified_date.as_deref() == Some(today_iso.as_str()) {
                        continue;
                    }
                    let Some(start) = parse_hhmm(&block.start_time) else {
                        continue;
                    };
                    let trigger_at =
                        start - chrono::Duration::minutes(block.notify_before_minutes as i64);
                    let window_end = start + chrono::Duration::minutes(15);
                    if local_time >= trigger_at && local_time <= window_end {
                        if mark_schedule_block_notified(&conn, &block.id, &today_iso).is_err() {
                            continue;
                        }
                        let title = format!("{} ({}–{})", block.title, block.start_time, block.end_time);
                        let body = if block.topic.trim().is_empty() {
                            block.location.clone()
                        } else {
                            block.topic.clone()
                        };
                        let _ = insert_notification_log(
                            &conn,
                            &NotificationLogEntry {
                                id: Uuid::new_v4().to_string(),
                                reminder_id: None,
                                task_id: None,
                                title: title.clone(),
                                body: body.clone(),
                                fired_at: now_iso.clone(),
                                action: "schedule".to_string(),
                            },
                        );
                        out.push(ToastDispatch {
                            title: title.clone(),
                            body: body.clone(),
                            modal_payload: Some(ReminderFiredPayload {
                                reminder_id: format!("schedule:{}", block.id),
                                task_id: String::new(),
                                title,
                                body,
                                channel: default_channel.to_string(),
                                fired_at: now_iso.clone(),
                            }),
                        });
                    }
                }
            }
        }

        // 3. Habit reminders
        if settings.habit_notifications_enabled {
            if let Ok(habits) = list_habits_with_stats(&conn, false, &today_iso) {
                for item in habits {
                    let h = item.habit;
                    if h.last_notified_date.as_deref() == Some(today_iso.as_str()) {
                        continue;
                    }
                    if item.today_count >= h.target_per_period.max(1) {
                        continue;
                    }
                    let Some(ref rem_time_str) = h.reminder_time else {
                        continue;
                    };
                    let Some(rem_time) = parse_hhmm(rem_time_str) else {
                        continue;
                    };
                    let window_end = rem_time + chrono::Duration::minutes(30);
                    if local_time >= rem_time && local_time <= window_end {
                        if mark_habit_notified(&conn, &h.id, &today_iso).is_err() {
                            continue;
                        }
                        let title = h.name.clone();
                        let body = format!("{}/{} {}", item.today_count, h.target_per_period, h.unit)
                            .trim()
                            .to_string();
                        let _ = insert_notification_log(
                            &conn,
                            &NotificationLogEntry {
                                id: Uuid::new_v4().to_string(),
                                reminder_id: None,
                                task_id: None,
                                title: title.clone(),
                                body: body.clone(),
                                fired_at: now_iso.clone(),
                                action: "habit".to_string(),
                            },
                        );
                        out.push(ToastDispatch {
                            title: title.clone(),
                            body: body.clone(),
                            modal_payload: Some(ReminderFiredPayload {
                                reminder_id: format!("habit:{}", h.id),
                                task_id: String::new(),
                                title,
                                body,
                                channel: default_channel.to_string(),
                                fired_at: now_iso.clone(),
                            }),
                        });
                    }
                }
            }
        }

        // 4. Automation rules
        let mut fired_rules = Vec::new();
        let idle_mins = system_idle_minutes();
        if let Ok(rules) = list_rules(&conn) {
            for rule in rules {
                if should_fire_periodic(&rule, idle_mins)
                    && evaluate_condition(&conn, &rule, &now_iso)
                {
                    record_execution(&conn, &rule, &rule.action_type);
                    fired_rules.push(rule);
                }
            }
        }

        (out, fired_rules)
    };

    for item in dispatches {
        let _ = app
            .notification()
            .builder()
            .title(&item.title)
            .body(&item.body)
            .show();

        if let Some(payload) = item.modal_payload {
            let _ = app.emit("reminder:fired", &payload);
        }
    }

    for rule in triggered_rules {
        dispatch_rule_action(app, &rule);
    }
}
