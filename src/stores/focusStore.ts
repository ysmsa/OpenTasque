import { create } from "zustand";
import { playAlertTone } from "../components/tasks/ReminderAlertModal";
import { api, isTauriRuntime } from "../lib/api";
import type { FocusStats, FocusTimerState } from "../lib/types";

const DEFAULT_TIMER: FocusTimerState = {
  taskId: null,
  mode: "focus",
  workMinutes: 25,
  breakMinutes: 5,
  remainingSeconds: 25 * 60,
  running: false,
  autoCycle: true,
  completedCycles: 0,
  updatedAt: "",
};

interface FocusStore {
  timer: FocusTimerState;
  stats: FocusStats | null;
  hydrated: boolean;

  hydrate: () => Promise<void>;
  tick: () => Promise<void>;
  toggleRunning: () => void;
  setTaskId: (taskId: string | null) => void;
  setPreset: (workMinutes: number, breakMinutes: number) => void;
  setAutoCycle: (enabled: boolean) => void;
  resetTimer: () => void;
  completeEarly: () => Promise<void>;
}

function persist(timer: FocusTimerState) {
  if (!isTauriRuntime()) return;
  void api.saveFocusState(timer);
}

export const useFocusStore = create<FocusStore>((set, get) => ({
  timer: DEFAULT_TIMER,
  stats: null,
  hydrated: false,

  hydrate: async () => {
    if (get().hydrated || !isTauriRuntime()) return;
    try {
      const [timer, stats] = await Promise.all([api.getFocusState(), api.getFocusStats()]);
      set({ timer, stats, hydrated: true });
    } catch {
      set({ hydrated: true });
    }
  },

  tick: async () => {
    const cur = get().timer;
    if (!cur.running) return;

    if (cur.remainingSeconds > 1) {
      const next = { ...cur, remainingSeconds: cur.remainingSeconds - 1 };
      set({ timer: next });
      if (next.remainingSeconds % 15 === 0) {
        persist(next);
      }
      return;
    }

    // Session finished
    playAlertTone();
    const plannedMinutes = cur.mode === "focus" ? cur.workMinutes : cur.breakMinutes;
    const elapsedSeconds = plannedMinutes * 60;

    if (isTauriRuntime()) {
      await api.completeFocusSession({
        taskId: cur.taskId,
        mode: cur.mode,
        plannedMinutes,
        elapsedSeconds,
      });
      const stats = await api.getFocusStats();
      set({ stats });
    }

    const nextMode = cur.mode === "focus" ? "break" : "focus";
    const nextMins = nextMode === "focus" ? cur.workMinutes : cur.breakMinutes;
    const nextCycles = cur.mode === "focus" ? cur.completedCycles + 1 : cur.completedCycles;

    const next: FocusTimerState = {
      ...cur,
      mode: nextMode,
      remainingSeconds: nextMins * 60,
      running: cur.autoCycle,
      completedCycles: nextCycles,
    };
    set({ timer: next });
    persist(next);
  },

  toggleRunning: () => {
    const next = { ...get().timer, running: !get().timer.running };
    set({ timer: next });
    persist(next);
  },

  setTaskId: (taskId) => {
    const next = { ...get().timer, taskId };
    set({ timer: next });
    persist(next);
  },

  setPreset: (workMinutes, breakMinutes) => {
    const next: FocusTimerState = {
      ...get().timer,
      mode: "focus",
      workMinutes,
      breakMinutes,
      remainingSeconds: workMinutes * 60,
      running: false,
    };
    set({ timer: next });
    persist(next);
  },

  setAutoCycle: (autoCycle) => {
    const next = { ...get().timer, autoCycle };
    set({ timer: next });
    persist(next);
  },

  resetTimer: () => {
    const cur = get().timer;
    const mins = cur.mode === "focus" ? cur.workMinutes : cur.breakMinutes;
    const next = { ...cur, remainingSeconds: mins * 60, running: false };
    set({ timer: next });
    persist(next);
  },

  completeEarly: async () => {
    const cur = get().timer;
    const total = (cur.mode === "focus" ? cur.workMinutes : cur.breakMinutes) * 60;
    const elapsed = Math.max(60, total - cur.remainingSeconds);
    if (isTauriRuntime()) {
      await api.completeFocusSession({
        taskId: cur.taskId,
        mode: cur.mode,
        plannedMinutes: cur.mode === "focus" ? cur.workMinutes : cur.breakMinutes,
        elapsedSeconds: elapsed,
      });
      const stats = await api.getFocusStats();
      set({ stats });
    }
    const nextMode = cur.mode === "focus" ? "break" : "focus";
    const nextMins = nextMode === "focus" ? cur.workMinutes : cur.breakMinutes;
    const next: FocusTimerState = {
      ...cur,
      mode: nextMode,
      remainingSeconds: nextMins * 60,
      running: false,
      completedCycles: cur.mode === "focus" ? cur.completedCycles + 1 : cur.completedCycles,
    };
    set({ timer: next });
    persist(next);
  },
}));
