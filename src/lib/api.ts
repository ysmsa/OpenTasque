import { invoke } from "@tauri-apps/api/core";
import type {
  AppInfo,
  AppSettings,
  AutomationLog,
  AutomationRule,
  Category,
  CreateCategoryInput,
  CreateRecurrenceRuleInput,
  CreateReminderInput,
  CreateSubtaskInput,
  CreateTagInput,
  CreateTaskInput,
  Deck,
  Flashcard,
  FocusSession,
  FocusStats,
  FocusTimerState,
  Habit,
  HabitLog,
  HabitWithStats,
  ImportReport,
  IntervalPreview,
  LearnStats,
  Note,
  NoteFolder,
  NoteSummary,
  NotificationLogEntry,
  ScheduleBlock,
  RecurrenceRule,
  Reminder,
  Subtask,
  Tag,
  Task,
  UpdateTaskInput,
} from "./types";

/** True when the UI runs inside the Tauri WebView (as opposed to a plain browser). */
export function isTauriRuntime(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

async function call<T>(command: string, args?: Record<string, unknown>): Promise<T> {
  if (!isTauriRuntime()) {
    throw new Error("Tauri runtime is not available");
  }
  return invoke<T>(command, args);
}

/** Typed wrappers around the Rust commands — the only place that knows command names. */
export const api = {
  getAppInfo: () => call<AppInfo>("get_app_info"),
  sendTestNotification: (title: string, body: string) =>
    call<void>("send_test_notification", { title, body }),
  getAutostartEnabled: () => call<boolean>("get_autostart_enabled"),
  setAutostartEnabled: (enabled: boolean) => call<boolean>("set_autostart_enabled", { enabled }),
  getSettings: () => call<AppSettings>("get_settings"),
  updateSettings: (settings: AppSettings) =>
    call<AppSettings>("update_settings", { settings }),

  /*──────────────────────────── Tasks ────────────────────────────*/
  createTask: (input: CreateTaskInput) => call<Task>("create_task", { input }),
  getTask: (id: string) => call<Task | null>("get_task_command", { id }),
  listTasks: (includeArchived = false) =>
    call<{ tasks: Task[] }>("list_tasks_command", { includeArchived }),
  updateTask: (input: UpdateTaskInput) => call<Task>("update_task_command", { input }),
  deleteTask: (id: string) => call<void>("delete_task_command", { id }),

  /*──────────────────────────── Subtasks ────────────────────────────*/
  createSubtask: (input: CreateSubtaskInput) => call<Subtask>("create_subtask", { input }),
  listSubtasks: (taskId: string) => call<Subtask[]>("list_subtasks_command", { taskId }),
  toggleSubtask: (id: string, completed: boolean) =>
    call<void>("toggle_subtask_command", { id, completed }),
  updateSubtask: (input: {
    id: string;
    title: string;
    completed: boolean;
    orderIndex: number;
    dueDate?: string | null;
    dueTime?: string | null;
    priority?: string;
  }) => call<void>("update_subtask_command", input),
  listAllSubtasks: () => call<Subtask[]>("list_all_subtasks_command", {}),
  deleteSubtask: (id: string) => call<void>("delete_subtask_command", { id }),

  /*──────────────────────────── Categories ────────────────────────────*/
  createCategory: (input: CreateCategoryInput) => call<Category>("create_category", { input }),
  listCategories: () => call<Category[]>("list_categories_command", {}),
  updateCategory: (id: string, name: string, color: string) =>
    call<void>("update_category_command", { id, name, color }),
  deleteCategory: (id: string) => call<void>("delete_category_command", { id }),

  /*──────────────────────────── Tags ────────────────────────────*/
  createTag: (input: CreateTagInput) => call<Tag>("create_tag", { input }),
  listTags: () => call<Tag[]>("list_tags_command", {}),
  updateTag: (id: string, name: string, color: string) =>
    call<void>("update_tag_command", { id, name, color }),
  deleteTag: (id: string) => call<void>("delete_tag_command", { id }),
  tagTask: (taskId: string, tagId: string) =>
    call<void>("tag_task_command", { taskId, tagId }),
  untagTask: (taskId: string, tagId: string) =>
    call<void>("untag_task_command", { taskId, tagId }),
  listTaskTagIds: (taskId: string) =>
    call<string[]>("list_task_tag_ids_command", { taskId }),
  listAllTaskTags: () =>
    call<Record<string, string[]>>("list_all_task_tags_command", {}),

  /*──────────────────────────── Reminders & Logs ────────────────────────────*/
  createReminder: (input: CreateReminderInput) => call<Reminder>("create_reminder", { input }),
  listReminders: (taskId: string) => call<Reminder[]>("list_reminders_command", { taskId }),
  listAllReminders: () => call<Reminder[]>("list_all_reminders_command", {}),
  deleteReminder: (id: string) => call<void>("delete_reminder_command", { id }),
  snoozeReminder: (id: string, minutes: number) =>
    call<void>("snooze_reminder_command", { id, minutes }),
  dismissReminder: (id: string) => call<void>("dismiss_reminder_command", { id }),
  listNotificationLog: (limit = 50) =>
    call<NotificationLogEntry[]>("list_notification_log_command", { limit }),
  clearNotificationLog: () => call<void>("clear_notification_log_command", {}),

  /*──────────────────────────── Recurrence rules ────────────────────────────*/
  createRecurrenceRule: (input: CreateRecurrenceRuleInput) =>
    call<RecurrenceRule>("create_recurrence_rule", { input }),
  listRecurrenceRules: (taskId: string) =>
    call<RecurrenceRule[]>("list_recurrence_rules_command", { taskId }),
  updateRecurrenceRule: (input: {
    id: string;
    taskId: string;
    frequency: string;
    interval: number;
    daysOfWeek: number[];
    endDate: string | null;
    repeatUntilDone: boolean;
  }) => call<void>("update_recurrence_rule_command", { input }),
  deleteRecurrenceRule: (id: string) => call<void>("delete_recurrence_rule_command", { id }),

  /*──────────────────────────── Notes & Knowledge Base ────────────────────────────*/
  createNoteFolder: (name: string, parentId?: string | null) =>
    call<NoteFolder>("create_note_folder_command", { input: { name, parentId: parentId ?? null } }),
  listNoteFolders: () => call<NoteFolder[]>("list_note_folders_command", {}),
  deleteNoteFolder: (id: string) => call<void>("delete_note_folder_command", { id }),

  createNote: (input: {
    folderId?: string | null;
    title: string;
    content?: string;
    tags?: string[];
    linkedTaskIds?: string[];
  }) => call<Note>("create_note_command", { input }),
  listNotes: () => call<Note[]>("list_notes_command", {}),
  updateNote: (input: {
    id: string;
    folderId?: string | null;
    clearFolder?: boolean;
    title?: string;
    content?: string;
    tags?: string[];
    linkedTaskIds?: string[];
  }) => call<Note>("update_note_command", { input }),
  deleteNote: (id: string) => call<void>("delete_note_command", { id }),
  getOrCreateDailyNote: (dateIso: string) =>
    call<Note>("get_or_create_daily_note_command", { dateIso }),
  searchNotes: (query: string) => call<Note[]>("search_notes_command", { query }),
  listNoteBacklinks: (noteId: string) =>
    call<NoteSummary[]>("list_note_backlinks_command", { noteId }),

  /*──────────────────────────── Habits ────────────────────────────*/
  createHabit: (input: {
    name: string;
    description?: string;
    color?: string;
    frequency?: string;
    targetPerPeriod?: number;
    unit?: string;
    reminderTime?: string | null;
  }) => call<Habit>("create_habit_command", { input }),
  updateHabit: (input: Habit) => call<Habit>("update_habit_command", { input }),
  deleteHabit: (id: string) => call<void>("delete_habit_command", { id }),
  listHabits: (todayIso: string, includeArchived = false) =>
    call<HabitWithStats[]>("list_habits_command", { todayIso, includeArchived }),
  logHabit: (habitId: string, logDate: string, count: number, note = "") =>
    call<HabitLog>("log_habit_command", { habitId, logDate, count, note }),

  /*──────────────────────────── Working Schedule ────────────────────────────*/
  createScheduleBlock: (input: {
    dayOfWeek: number;
    startTime: string;
    endTime: string;
    title: string;
    topic?: string;
    blockType?: string;
    color?: string;
    location?: string;
    notifyBeforeMinutes?: number;
  }) => call<ScheduleBlock>("create_schedule_block_command", { input }),
  updateScheduleBlock: (input: Omit<ScheduleBlock, "createdAt">) =>
    call<ScheduleBlock>("update_schedule_block_command", { input }),
  deleteScheduleBlock: (id: string) => call<void>("delete_schedule_block_command", { id }),
  listScheduleBlocks: () => call<ScheduleBlock[]>("list_schedule_blocks_command", {}),

  /*──────────────────────────── FSRS Learning ────────────────────────────*/
  createDeck: (input: { name: string; description?: string; targetRetention?: number }) =>
    call<Deck>("create_deck_command", { input }),
  updateDeck: (id: string, name: string, description: string, targetRetention: number) =>
    call<void>("update_deck_command", { id, name, description, targetRetention }),
  deleteDeck: (id: string) => call<void>("delete_deck_command", { id }),
  listDecks: () => call<Deck[]>("list_decks_command", {}),
  createFlashcard: (input: {
    deckId: string;
    cardType?: string;
    front: string;
    back: string;
    imagePath?: string;
  }) => call<Flashcard>("create_flashcard_command", { input }),
  listFlashcards: (deckId: string) =>
    call<Flashcard[]>("list_flashcards_command", { deckId }),
  listDueFlashcards: (deckId: string) =>
    call<Flashcard[]>("list_due_flashcards_command", { deckId }),
  deleteFlashcard: (id: string) => call<void>("delete_flashcard_command", { id }),
  previewCardIntervals: (cardId: string) =>
    call<IntervalPreview | null>("preview_card_intervals_command", { cardId }),
  reviewFlashcard: (cardId: string, rating: number) =>
    call<Flashcard | null>("review_flashcard_command", { cardId, rating }),
  generateCardsFromNote: (deckId: string, noteId: string) =>
    call<Flashcard[]>("generate_cards_from_note_command", { deckId, noteId }),
  getLearnStats: () => call<LearnStats>("get_learn_stats_command", {}),

  /*──────────────────────────── Automation ────────────────────────────*/
  createAutomationRule: (input: {
    name: string;
    triggerType: string;
    triggerValue: string;
    conditionType: string;
    conditionValue?: string;
    actionType: string;
    actionValue: string;
  }) => call<AutomationRule>("create_automation_rule_command", { input }),
  listAutomationRules: () => call<AutomationRule[]>("list_automation_rules_command", {}),
  toggleAutomationRule: (id: string, enabled: boolean) =>
    call<void>("toggle_automation_rule_command", { id, enabled }),
  deleteAutomationRule: (id: string) => call<void>("delete_automation_rule_command", { id }),
  listAutomationLogs: (limit = 30) =>
    call<AutomationLog[]>("list_automation_logs_command", { limit }),
  runAutomationRuleNow: (id: string) =>
    call<void>("run_automation_rule_now_command", { id }),

  /*──────────────────────────── Backup & Export ────────────────────────────*/
  createEncryptedBackup: (password: string) =>
    call<string>("create_encrypted_backup_command", { password }),
  restoreEncryptedBackup: (backupPath: string, password: string) =>
    call<void>("restore_encrypted_backup_command", { backupPath, password }),
  exportData: (format: "json" | "csv" | "markdown") =>
    call<string>("export_data_command", { format }),
  importJson: (jsonPath: string) => call<ImportReport>("import_json_command", { jsonPath }),

  /*──────────────────────────── Focus System ────────────────────────────*/
  getFocusState: () => call<FocusTimerState>("get_focus_state_command", {}),
  saveFocusState: (timerState: FocusTimerState) =>
    call<void>("save_focus_state_command", { timerState }),
  completeFocusSession: (input: {
    taskId: string | null;
    mode: string;
    plannedMinutes: number;
    elapsedSeconds: number;
  }) => call<FocusSession>("complete_focus_session_command", input),
  getFocusStats: () => call<FocusStats>("get_focus_stats_command", {}),
};
