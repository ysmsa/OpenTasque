export type ThemeMode = "light" | "dark" | "system";
export type ResolvedTheme = "light" | "dark";
export type Language = "tr" | "en";

/** Mirrors `AppSettings` in `src-tauri/src/settings.rs` (camelCase on the wire). */
export interface AppSettings {
  theme: ThemeMode;
  language: Language;
  sidebarCollapsed: boolean;
  minimizeToTray: boolean;
  hiddenModules: string[];
  notificationsEnabled: boolean;
  notificationSoundEnabled: boolean;
  notificationPopupEnabled: boolean;
  scheduleNotificationsEnabled: boolean;
  habitNotificationsEnabled: boolean;
  customAccentColor: string | null;
  hiddenDashboardWidgets: string[];
}

/** Mirrors `AppInfo` in `src-tauri/src/commands/app.rs`. */
export interface AppInfo {
  appVersion: string;
  schemaVersion: number;
  dbPath: string;
  dbSizeBytes: number;
  os: string;
}

export const DEFAULT_SETTINGS: AppSettings = {
  theme: "system",
  language: "tr",
  sidebarCollapsed: false,
  minimizeToTray: true,
  hiddenModules: [],
  notificationsEnabled: true,
  notificationSoundEnabled: true,
  notificationPopupEnabled: true,
  scheduleNotificationsEnabled: true,
  habitNotificationsEnabled: true,
  customAccentColor: null,
  hiddenDashboardWidgets: [],
};

/*──────────────────────────── Phase 2: Task Management ────────────────────────*/

export type TaskPriority = "low" | "medium" | "high" | "critical";
export type TaskStatus = "todo" | "in_progress" | "completed" | "archived";
export type RecurrenceFrequency =
  | "daily"
  | "weekly"
  | "monthly"
  | "yearly"
  | "minute"
  | "hour";
export type ReminderTriggerType =
  | "datetime"
  | "interval"
  | "app_start"
  | "app_open"
  | "app_close"
  | "task_done";
export type ReminderStatus = "pending" | "fired" | "snoozed" | "dismissed";
export type ReminderChannel = "toast" | "modal" | "sound" | "fullscreen";

export interface Task {
  id: string;
  title: string;
  description: string;
  startDate: string | null;
  dueDate: string | null;
  startTime: string | null;
  endTime: string | null;
  priority: TaskPriority;
  categoryId: string | null;
  status: TaskStatus;
  estimatedDuration: number;
  actualDuration: number;
  attachments: string[];
  linkedNoteIds: string[];
  createdAt: string;
  updatedAt: string;
}

export interface Subtask {
  id: string;
  taskId: string;
  title: string;
  completed: boolean;
  orderIndex: number;
  dueDate: string | null;
  dueTime: string | null;
  priority: TaskPriority;
  createdAt: string;
}

export interface Category {
  id: string;
  name: string;
  color: string;
  createdAt: string;
}

export interface Tag {
  id: string;
  name: string;
  color: string;
  createdAt: string;
}

export interface Reminder {
  id: string;
  taskId: string;
  subtaskId: string | null;
  triggerType: ReminderTriggerType;
  triggerTime: string;
  snoozeUntil: string | null;
  status: ReminderStatus;
  channel: ReminderChannel;
  repeatIntervalMinutes: number;
  lastFiredAt: string | null;
  createdAt: string;
}

export interface NotificationLogEntry {
  id: string;
  reminderId: string | null;
  taskId: string | null;
  title: string;
  body: string;
  firedAt: string;
  action: string;
}

export interface ReminderFiredPayload {
  reminderId: string;
  taskId: string;
  title: string;
  body: string;
  channel: ReminderChannel;
  firedAt: string;
}

export interface RecurrenceRule {
  id: string;
  taskId: string;
  frequency: RecurrenceFrequency;
  interval: number;
  daysOfWeek: number[];
  endDate: string | null;
  repeatUntilDone: boolean;
  createdAt: string;
}

export interface CreateTaskInput {
  id: string;
  title: string;
  description?: string;
  startDate?: string | null;
  dueDate?: string | null;
  startTime?: string | null;
  endTime?: string | null;
  priority?: TaskPriority;
  categoryId?: string | null;
  status?: TaskStatus;
  estimatedDuration?: number;
  actualDuration?: number;
  attachments?: string[];
  linkedNoteIds?: string[];
}

export interface UpdateTaskInput {
  id: string;
  title?: string;
  description?: string;
  startDate?: string | null;
  dueDate?: string | null;
  startTime?: string | null;
  endTime?: string | null;
  priority?: TaskPriority;
  categoryId?: string | null;
  status?: TaskStatus;
  estimatedDuration?: number;
  actualDuration?: number;
  attachments?: string[];
  linkedNoteIds?: string[];
}

export interface CreateSubtaskInput {
  id?: string;
  taskId: string;
  title: string;
  completed?: boolean;
  orderIndex?: number;
  dueDate?: string | null;
  dueTime?: string | null;
  priority?: TaskPriority;
}

export interface CreateCategoryInput {
  id?: string;
  name: string;
  color?: string;
}

export interface CreateTagInput {
  id?: string;
  name: string;
  color?: string;
}

export interface CreateReminderInput {
  id?: string;
  taskId: string;
  subtaskId?: string | null;
  triggerType?: ReminderTriggerType;
  triggerTime: string;
  snoozeUntil?: string | null;
  channel?: ReminderChannel;
  repeatIntervalMinutes?: number;
}

export interface CreateRecurrenceRuleInput {
  id?: string;
  taskId: string;
  frequency?: RecurrenceFrequency;
  interval?: number;
  daysOfWeek?: number[];
  endDate?: string | null;
  repeatUntilDone?: boolean;
}

export const DEFAULT_PRIORITY: TaskPriority = "medium";
export const DEFAULT_STATUS: TaskStatus = "todo";

/*──────────────────────────── Phase 3: Notes & Habits ────────────────────────*/

export interface NoteFolder {
  id: string;
  name: string;
  parentId: string | null;
  createdAt: string;
}

export interface Note {
  id: string;
  folderId: string | null;
  title: string;
  content: string;
  tags: string[];
  isDaily: boolean;
  dailyDate: string | null;
  attachments: string[];
  linkedTaskIds: string[];
  createdAt: string;
  updatedAt: string;
}

export interface NoteSummary {
  id: string;
  title: string;
}

export type HabitFrequency = "daily" | "weekly";

export interface Habit {
  id: string;
  name: string;
  description: string;
  color: string;
  frequency: HabitFrequency;
  targetPerPeriod: number;
  unit: string;
  archived: boolean;
  reminderTime: string | null;
  createdAt: string;
}

export interface HabitLog {
  id: string;
  habitId: string;
  logDate: string;
  count: number;
  note: string;
  createdAt: string;
}

export interface HabitWithStats {
  habit: Habit;
  todayCount: number;
  currentStreak: number;
  bestStreak: number;
  logs: HabitLog[];
}

export type ScheduleBlockType = "study" | "work" | "focus" | "break" | "other";

export interface ScheduleBlock {
  id: string;
  dayOfWeek: number;
  startTime: string;
  endTime: string;
  title: string;
  topic: string;
  blockType: ScheduleBlockType;
  color: string;
  location: string;
  notifyBeforeMinutes: number;
  createdAt: string;
}

/*──────────────────────────── Phase 4: FSRS Learning ────────────────────────*/

export type CardType = "qa" | "vocab" | "image" | "note_auto";
export type CardState = "new" | "learning" | "review" | "relearning";

export interface Deck {
  id: string;
  name: string;
  description: string;
  targetRetention: number;
  createdAt: string;
  totalCards: number;
  dueCards: number;
}

export interface Flashcard {
  id: string;
  deckId: string;
  cardType: CardType;
  front: string;
  back: string;
  imagePath: string;
  sourceNoteId: string | null;
  stability: number;
  difficulty: number;
  elapsedDays: number;
  scheduledDays: number;
  reps: number;
  lapses: number;
  state: CardState;
  dueAt: string;
  lastReviewAt: string | null;
  createdAt: string;
}

export interface LearnStats {
  totalCards: number;
  dueToday: number;
  reviewedToday: number;
  successRate: number;
}

export interface IntervalPreview {
  againDays: number;
  hardDays: number;
  goodDays: number;
  easyDays: number;
}

/*──────────────────────────── Phase 5: Automation ────────────────────────*/

export interface AutomationRule {
  id: string;
  name: string;
  enabled: boolean;
  triggerType: string;
  triggerValue: string;
  conditionType: string;
  conditionValue: string;
  actionType: string;
  actionValue: string;
  lastTriggeredAt: string | null;
  createdAt: string;
}

export interface AutomationLog {
  id: string;
  ruleId: string | null;
  ruleName: string;
  summary: string;
  executedAt: string;
}

/*──────────────────────────── v0.4.0: Focus & Import ────────────────────────*/

export interface FocusSession {
  id: string;
  taskId: string | null;
  mode: string;
  plannedMinutes: number;
  elapsedSeconds: number;
  status: string;
  startedAt: string;
  endedAt: string | null;
}

export interface FocusTimerState {
  taskId: string | null;
  mode: string;
  workMinutes: number;
  breakMinutes: number;
  remainingSeconds: number;
  running: boolean;
  autoCycle: boolean;
  completedCycles: number;
  updatedAt: string;
}

export interface FocusStats {
  todayMinutes: number;
  weekMinutes: number;
  completedSessions: number;
  recentSessions: FocusSession[];
}

export interface ImportReport {
  tasks: number;
  subtasks: number;
  notes: number;
  habits: number;
  flashcards: number;
  scheduleBlocks: number;
  focusSessions: number;
}
