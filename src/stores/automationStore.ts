import { create } from "zustand";
import { api, isTauriRuntime } from "../lib/api";
import { errorMessage } from "../lib/errors";
import type { AutomationLog, AutomationRule } from "../lib/types";

interface AutomationState {
  rules: AutomationRule[];
  logs: AutomationLog[];
  loading: boolean;
  error: string | null;
  runtimeAvailable: boolean;

  loadAll: () => Promise<void>;
  createRule: (input: {
    name: string;
    triggerType: string;
    triggerValue: string;
    conditionType: string;
    actionType: string;
    actionValue: string;
  }) => Promise<void>;
  toggleRule: (id: string, enabled: boolean) => Promise<void>;
  deleteRule: (id: string) => Promise<void>;
  runNow: (id: string) => Promise<void>;
}

export const useAutomationStore = create<AutomationState>((set, get) => ({
  rules: [],
  logs: [],
  loading: false,
  error: null,
  runtimeAvailable: isTauriRuntime(),

  loadAll: async () => {
    if (!isTauriRuntime()) {
      set({ runtimeAvailable: false, loading: false });
      return;
    }
    set({ loading: true, error: null, runtimeAvailable: true });
    try {
      const [rules, logs] = await Promise.all([
        api.listAutomationRules(),
        api.listAutomationLogs(30),
      ]);
      set({ rules, logs, loading: false });
    } catch (err) {
      set({ error: errorMessage(err), loading: false });
    }
  },

  createRule: async (input) => {
    await api.createAutomationRule(input);
    await get().loadAll();
  },

  toggleRule: async (id, enabled) => {
    await api.toggleAutomationRule(id, enabled);
    set((s) => ({
      rules: s.rules.map((r) => (r.id === id ? { ...r, enabled } : r)),
    }));
  },

  deleteRule: async (id) => {
    await api.deleteAutomationRule(id);
    set((s) => ({ rules: s.rules.filter((r) => r.id !== id) }));
  },

  runNow: async (id) => {
    await api.runAutomationRuleNow(id);
    await get().loadAll();
  },
}));
