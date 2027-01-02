import { useCallback, useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import {
  Bell,
  CircleAlert,
  Download,
  Languages,
  Lock,
  Monitor,
  Moon,
  Palette,
  Sun,
  TriangleAlert,
  Upload,
} from "lucide-react";
import { playAlertTone } from "../components/tasks/ReminderAlertModal";
import { PageHeader, SectionCard } from "../components/ui/primitives";
import { api, isTauriRuntime } from "../lib/api";
import { errorMessage } from "../lib/errors";
import { formatBytes, localeTag } from "../lib/format";
import type { AppInfo, Language, ThemeMode } from "../lib/types";
import { primaryNav } from "../navigation/navigation";
import { useSettingsStore } from "../stores/settingsStore";

const THEME_OPTIONS: { value: ThemeMode; labelKey: string; icon: typeof Sun }[] = [
  { value: "light", labelKey: "theme.light", icon: Sun },
  { value: "dark", labelKey: "theme.dark", icon: Moon },
  { value: "system", labelKey: "theme.system", icon: Monitor },
];

const LANGUAGE_OPTIONS: { value: Language; labelKey: string }[] = [
  { value: "tr", labelKey: "languages.tr" },
  { value: "en", labelKey: "languages.en" },
];

export function Settings() {
  const { t, i18n } = useTranslation();
  const settings = useSettingsStore((s) => s.settings);
  const update = useSettingsStore((s) => s.update);
  const settingsError = useSettingsStore((s) => s.error);

  const [info, setInfo] = useState<AppInfo | null>(null);
  const [infoError, setInfoError] = useState<string | null>(null);
  const [backupPassword, setBackupPassword] = useState("");
  const [restorePath, setRestorePath] = useState("");
  const [importJsonText, setImportJsonText] = useState("");
  const [autostartEnabled, setAutostartEnabled] = useState(false);
  const [dataMessage, setDataMessage] = useState<string | null>(null);
  const [dataError, setDataError] = useState<string | null>(null);

  const loadInfo = useCallback(async () => {
    try {
      setInfoError(null);
      setInfo(await api.getAppInfo());
      if (isTauriRuntime()) {
        setAutostartEnabled(await api.getAutostartEnabled());
      }
    } catch (err) {
      setInfoError(errorMessage(err));
    }
  }, []);

  useEffect(() => {
    void loadInfo();
  }, [loadInfo]);

  return (
    <div className="page">
      <PageHeader title={t("settings.title")} description={t("settings.subtitle")} />

      {settingsError ? (
        <div className="alert" role="alert">
          <TriangleAlert size={18} aria-hidden="true" />
          <div className="alert__body">
            <p className="alert__title">{t("settings.saveFailed")}</p>
            <p className="alert__detail">{settingsError}</p>
          </div>
        </div>
      ) : null}

      <SectionCard
        title={t("settings.appearance")}
        description={t("settings.appearanceDescription")}
      >
        <div className="setting-block">
          <h3 className="setting-block__label">
            <Palette size={15} aria-hidden="true" />
            {t("settings.theme")}
          </h3>
          <div className="option-grid" role="group" aria-label={t("settings.theme")}>
            {THEME_OPTIONS.map((option) => {
              const Icon = option.icon;
              const active = settings.theme === option.value;
              return (
                <button
                  key={option.value}
                  type="button"
                  className={`option-card${active ? " option-card--active" : ""}`}
                  aria-pressed={active}
                  onClick={() => void update({ theme: option.value })}
                >
                  <span className="option-card__icon" aria-hidden="true">
                    <Icon size={20} />
                  </span>
                  <span className="option-card__body">
                    <span className="option-card__title">{t(option.labelKey)}</span>
                    {option.value === "system" ? (
                      <span className="option-card__hint">{t("theme.systemHint")}</span>
                    ) : null}
                  </span>
                </button>
              );
            })}
          </div>
        </div>

        <div className="setting-block">
          <h3 className="setting-block__label">
            <Languages size={15} aria-hidden="true" />
            {t("settings.language")}
          </h3>
          <div
            className="option-grid option-grid--compact"
            role="group"
            aria-label={t("settings.language")}
          >
            {LANGUAGE_OPTIONS.map((option) => {
              const active = settings.language === option.value;
              return (
                <button
                  key={option.value}
                  type="button"
                  className={`option-card${active ? " option-card--active" : ""}`}
                  aria-pressed={active}
                  onClick={() => void update({ language: option.value })}
                >
                  <span className="option-card__body">
                    <span className="option-card__title">{t(option.labelKey)}</span>
                  </span>
                </button>
              );
            })}
          </div>
        </div>

        <div className="setting-block">
          <h3 className="setting-block__label">{t("settings.accentColor")}</h3>
          <div className="category-chips">
            {["#4f46e5", "#0e7490", "#15803d", "#b45309", "#dc2626", "#7c3aed"].map((hex) => (
              <button
                key={hex}
                type="button"
                className={`color-dot${settings.customAccentColor === hex ? " color-dot--active" : ""}`}
                style={{ background: hex }}
                onClick={() => void update({ customAccentColor: hex })}
                aria-label={hex}
              />
            ))}
            <input
              type="color"
              value={settings.customAccentColor ?? "#4f46e5"}
              onChange={(e) => void update({ customAccentColor: e.target.value })}
              aria-label={t("settings.accentColor")}
            />
            {settings.customAccentColor ? (
              <button
                type="button"
                className="button"
                onClick={() => void update({ customAccentColor: null })}
              >
                {t("settings.resetAccent")}
              </button>
            ) : null}
          </div>
        </div>

        <p className="muted-note">
          <CircleAlert size={14} aria-hidden="true" />
          {t("settings.autoSaved")}
        </p>
      </SectionCard>

      <SectionCard
        title={t("settings.modulesSection")}
        description={t("settings.modulesDescription")}
      >
        <div className="subtask-list">
          {primaryNav
            .filter((entry) => entry.key !== "dashboard")
            .map((entry) => {
              const visible = !settings.hiddenModules.includes(entry.key);
              return (
                <label key={entry.key} className="checkbox-inline">
                  <input
                    type="checkbox"
                    checked={visible}
                    onChange={(e) => {
                      const next = e.target.checked
                        ? settings.hiddenModules.filter((k) => k !== entry.key)
                        : [...settings.hiddenModules, entry.key];
                      void update({ hiddenModules: next });
                    }}
                  />
                  <span>{t(entry.labelKey)}</span>
                </label>
              );
            })}
        </div>
      </SectionCard>

      <SectionCard
        title={t("settings.notificationsSection")}
        description={t("settings.notificationsDescription")}
      >
        <div className="subtask-list">
          <label className="checkbox-inline">
            <input
              type="checkbox"
              checked={settings.notificationsEnabled}
              onChange={(e) => void update({ notificationsEnabled: e.target.checked })}
            />
            <span>{t("settings.notificationsEnabled")}</span>
          </label>
          <label className="checkbox-inline">
            <input
              type="checkbox"
              checked={settings.notificationSoundEnabled}
              disabled={!settings.notificationsEnabled}
              onChange={(e) => void update({ notificationSoundEnabled: e.target.checked })}
            />
            <span>{t("settings.notificationSoundEnabled")}</span>
          </label>
          <label className="checkbox-inline">
            <input
              type="checkbox"
              checked={settings.notificationPopupEnabled}
              disabled={!settings.notificationsEnabled}
              onChange={(e) => void update({ notificationPopupEnabled: e.target.checked })}
            />
            <span>{t("settings.notificationPopupEnabled")}</span>
          </label>
          <label className="checkbox-inline">
            <input
              type="checkbox"
              checked={settings.scheduleNotificationsEnabled}
              disabled={!settings.notificationsEnabled}
              onChange={(e) => void update({ scheduleNotificationsEnabled: e.target.checked })}
            />
            <span>{t("settings.scheduleNotificationsEnabled")}</span>
          </label>
          <label className="checkbox-inline">
            <input
              type="checkbox"
              checked={settings.habitNotificationsEnabled}
              disabled={!settings.notificationsEnabled}
              onChange={(e) => void update({ habitNotificationsEnabled: e.target.checked })}
            />
            <span>{t("settings.habitNotificationsEnabled")}</span>
          </label>
        </div>
        <div style={{ marginTop: "12px" }}>
          <button
            type="button"
            className="button"
            onClick={() => {
              if (settings.notificationSoundEnabled) {
                playAlertTone();
              }
              void api.sendTestNotification(
                t("app.name"),
                t("settings.testNotificationBody"),
              );
            }}
          >
            <Bell size={14} aria-hidden="true" />
            {t("settings.testNotification")}
          </button>
        </div>
      </SectionCard>

      <SectionCard
        title={t("settings.dashboardWidgetsSection")}
        description={t("settings.dashboardWidgetsDescription")}
      >
        <div className="subtask-list">
          {(["dailyHub", "focusTimer", "taskSummary", "systemStatus", "modules"] as const).map(
            (widgetKey) => {
              const visible = !settings.hiddenDashboardWidgets.includes(widgetKey);
              return (
                <label key={widgetKey} className="checkbox-inline">
                  <input
                    type="checkbox"
                    checked={visible}
                    onChange={(e) => {
                      const next = e.target.checked
                        ? settings.hiddenDashboardWidgets.filter((k) => k !== widgetKey)
                        : [...settings.hiddenDashboardWidgets, widgetKey];
                      void update({ hiddenDashboardWidgets: next });
                    }}
                  />
                  <span>{t(`settings.widgets.${widgetKey}`)}</span>
                </label>
              );
            },
          )}
        </div>
      </SectionCard>

      <SectionCard title={t("settings.traySection")}>
        <div className="subtask-list">
          <label className="checkbox-inline">
            <input
              type="checkbox"
              checked={settings.minimizeToTray}
              onChange={(e) => void update({ minimizeToTray: e.target.checked })}
            />
            <span>{t("settings.minimizeToTray")}</span>
          </label>
          <p className="muted-text" style={{ marginTop: "2px" }}>
            {t("settings.minimizeToTrayHint")}
          </p>
          <label className="checkbox-inline" style={{ marginTop: "6px" }}>
            <input
              type="checkbox"
              checked={autostartEnabled}
              onChange={async (e) => {
                const next = e.target.checked;
                setAutostartEnabled(next);
                try {
                  await api.setAutostartEnabled(next);
                } catch (err) {
                  setAutostartEnabled(!next);
                  setDataError(errorMessage(err));
                }
              }}
            />
            <span>{t("settings.autostart")}</span>
          </label>
          <p className="muted-text" style={{ marginTop: "2px" }}>
            {t("settings.autostartHint")}
          </p>
        </div>
      </SectionCard>

      <SectionCard title={t("settings.data")} description={t("settings.dataDescription")}>
        {infoError ? (
          <div className="alert" role="alert">
            <TriangleAlert size={18} aria-hidden="true" />
            <div className="alert__body">
              <p className="alert__title">{t("settings.infoFailed")}</p>
              <p className="alert__detail">{infoError}</p>
            </div>
          </div>
        ) : (
          <dl className="facts">
            <div className="facts__row">
              <dt>{t("dashboard.appVersion")}</dt>
              <dd>{info?.appVersion ?? "—"}</dd>
            </div>
            <div className="facts__row">
              <dt>{t("dashboard.schemaVersion")}</dt>
              <dd>{info ? String(info.schemaVersion) : "—"}</dd>
            </div>
            <div className="facts__row">
              <dt>{t("dashboard.dbSize")}</dt>
              <dd>{info ? formatBytes(info.dbSizeBytes, localeTag(i18n.language)) : "—"}</dd>
            </div>
            <div className="facts__row">
              <dt>{t("dashboard.dbPath")}</dt>
              <dd className="facts__mono">{info?.dbPath ?? "—"}</dd>
            </div>
            <div className="facts__row">
              <dt>{t("dashboard.platform")}</dt>
              <dd>{info?.os ?? "—"}</dd>
            </div>
          </dl>
        )}

        <div className="subtasks-panel" style={{ marginTop: "16px" }}>
          <h3>{t("settings.backupExportTitle")}</h3>
          {dataError ? (
            <div className="alert" role="alert" style={{ marginBottom: "10px" }}>
              <p className="alert__detail">{dataError}</p>
            </div>
          ) : null}
          {dataMessage ? (
            <p className="muted-text" style={{ marginBottom: "10px" }}>
              {dataMessage}
            </p>
          ) : null}

          <div className="inline-form" style={{ marginBottom: "10px" }}>
            <input
              type="password"
              className="input"
              value={backupPassword}
              onChange={(e) => setBackupPassword(e.target.value)}
              placeholder={t("settings.backupPasswordPlaceholder")}
            />
            <button
              type="button"
              className="button button--primary"
              disabled={!backupPassword}
              onClick={async () => {
                setDataError(null);
                setDataMessage(null);
                try {
                  const dest = await api.createEncryptedBackup(backupPassword);
                  setDataMessage(`${t("settings.backupCreated")}: ${dest}`);
                } catch (err) {
                  setDataError(errorMessage(err));
                }
              }}
            >
              <Lock size={14} aria-hidden="true" />
              {t("settings.createBackup")}
            </button>
          </div>

          <div className="inline-form" style={{ marginBottom: "12px" }}>
            <input
              type="text"
              className="input"
              value={restorePath}
              onChange={(e) => setRestorePath(e.target.value)}
              placeholder={t("settings.restorePathPlaceholder")}
            />
            <button
              type="button"
              className="button"
              disabled={!restorePath.trim() || !backupPassword}
              onClick={async () => {
                setDataError(null);
                setDataMessage(null);
                try {
                  await api.restoreEncryptedBackup(restorePath.trim(), backupPassword);
                  setDataMessage(t("settings.restoreDone"));
                } catch (err) {
                  setDataError(errorMessage(err));
                }
              }}
            >
              {t("settings.restoreBackup")}
            </button>
          </div>

          <div className="snooze-row" style={{ marginBottom: "12px" }}>
            {(["json", "csv", "markdown"] as const).map((fmt) => (
              <button
                key={fmt}
                type="button"
                className="button"
                onClick={async () => {
                  setDataError(null);
                  setDataMessage(null);
                  try {
                    const dest = await api.exportData(fmt);
                    setDataMessage(`${t("settings.exportDone")}: ${dest}`);
                  } catch (err) {
                    setDataError(errorMessage(err));
                  }
                }}
              >
                <Download size={14} aria-hidden="true" />
                {t(`settings.export_${fmt}`)}
              </button>
            ))}
          </div>

          <div className="inline-form">
            <input
              type="text"
              className="input"
              value={importJsonText}
              onChange={(e) => setImportJsonText(e.target.value)}
              placeholder={t("settings.importJsonPlaceholder")}
            />
            <button
              type="button"
              className="button"
              disabled={!importJsonText.trim()}
              onClick={async () => {
                setDataError(null);
                setDataMessage(null);
                try {
                  const report = await api.importJson(importJsonText);
                  const total =
                    report.tasks +
                    report.subtasks +
                    report.notes +
                    report.habits +
                    report.flashcards +
                    report.scheduleBlocks +
                    report.focusSessions;
                  setDataMessage(t("settings.importDone", { count: total }));
                  setImportJsonText("");
                } catch (err) {
                  setDataError(errorMessage(err));
                }
              }}
            >
              <Upload size={14} aria-hidden="true" />
              {t("settings.importJson")}
            </button>
          </div>
        </div>
      </SectionCard>

      <SectionCard title={t("settings.about")} description={t("settings.aboutDescription")}>
        <p className="about-text">{t("settings.aboutTagline")}</p>
        <p className="about-brand">
          <strong>{t("app.name")}</strong> · v{info?.appVersion ?? "0.1.0"}
        </p>
      </SectionCard>
    </div>
  );
}
