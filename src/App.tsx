import { useEffect, useState } from "react";
import { RouterProvider } from "react-router-dom";
import { ReminderAlertModal } from "./components/tasks/ReminderAlertModal";
import i18n from "./i18n";
import { isTauriRuntime } from "./lib/api";
import { router } from "./router";
import { useSettingsStore } from "./stores/settingsStore";
import { useFocusStore } from "./stores/focusStore";
import { useThemeEffect } from "./theme/useTheme";

export function App() {
  const load = useSettingsStore((s) => s.load);
  const language = useSettingsStore((s) => s.settings.language);
  const hydrateFocus = useFocusStore((s) => s.hydrate);
  const tickFocus = useFocusStore((s) => s.tick);
  const focusRunning = useFocusStore((s) => s.timer.running);
  const [focusBanner, setFocusBanner] = useState<string | null>(null);

  useEffect(() => {
    void load();
    void hydrateFocus();
  }, [load, hydrateFocus]);

  useEffect(() => {
    if (!focusRunning) return;
    const id = window.setInterval(() => {
      void tickFocus();
    }, 1000);
    return () => window.clearInterval(id);
  }, [focusRunning, tickFocus]);

  useThemeEffect();

  useEffect(() => {
    document.documentElement.lang = language;
    if (i18n.language !== language) {
      void i18n.changeLanguage(language);
    }
  }, [language]);

  useEffect(() => {
    if (!isTauriRuntime()) return;
    const unlisteners: Array<() => void> = [];
    void (async () => {
      const { listen } = await import("@tauri-apps/api/event");
      unlisteners.push(
        await listen("tray:new-task", () => {
          void router.navigate("/tasks");
        }),
      );
      unlisteners.push(
        await listen<string>("automation:navigate", (ev) => {
          if (ev.payload) void router.navigate(ev.payload);
        }),
      );
      unlisteners.push(
        await listen<string>("automation:focus", (ev) => {
          setFocusBanner(ev.payload || "Focus mode");
        }),
      );
    })();
    return () => {
      unlisteners.forEach((fn) => fn());
    };
  }, []);

  return (
    <>
      {focusBanner ? (
        <div
          style={{
            position: "fixed",
            bottom: "16px",
            right: "16px",
            zIndex: 60,
            background: "var(--color-primary)",
            color: "var(--color-on-primary)",
            padding: "8px 14px",
            borderRadius: "8px",
            display: "flex",
            alignItems: "center",
            gap: "10px",
            boxShadow: "var(--shadow-md)",
          }}
        >
          <span>{focusBanner}</span>
          <button
            type="button"
            onClick={() => setFocusBanner(null)}
            style={{ background: "transparent", border: "none", color: "inherit", cursor: "pointer" }}
          >
            ×
          </button>
        </div>
      ) : null}
      <RouterProvider router={router} />
      <ReminderAlertModal />
    </>
  );
}
