import { useEffect } from "react";
import { useSettingsStore } from "../stores/settingsStore";
import { applyTheme, resolveTheme, systemPrefersDark, SYSTEM_THEME_QUERY } from "./theme";

/**
 * Keeps the `<html data-theme>` attribute and optional custom accent color
 * in sync with the stored settings.
 */
export function useThemeEffect(): void {
  const mode = useSettingsStore((s) => s.settings.theme);
  const accent = useSettingsStore((s) => s.settings.customAccentColor);

  useEffect(() => {
    const apply = () =>
      applyTheme(resolveTheme(mode, systemPrefersDark()), document.documentElement);
    apply();

    if (mode !== "system") return;

    const media = window.matchMedia(SYSTEM_THEME_QUERY);
    const onChange = () => apply();
    media.addEventListener("change", onChange);
    return () => media.removeEventListener("change", onChange);
  }, [mode]);

  useEffect(() => {
    const root = document.documentElement;
    if (accent) {
      root.style.setProperty("--color-primary", accent);
      root.style.setProperty("--color-primary-hover", accent);
    } else {
      root.style.removeProperty("--color-primary");
      root.style.removeProperty("--color-primary-hover");
    }
  }, [accent]);
}
