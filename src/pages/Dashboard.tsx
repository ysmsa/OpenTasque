import { useCallback, useEffect, useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import { Link } from "react-router-dom";
import {
  Bell,
  CalendarCheck,
  CheckCircle2,
  CircleAlert,
  CircleCheck,
  Database,
  HardDrive,
  Layers,
  ListTodo,
  MonitorSmartphone,
  RefreshCw,
  TriangleAlert,
} from "lucide-react";
import { Badge, PageHeader, SectionCard, StatCard } from "../components/ui/primitives";
import { api } from "../lib/api";
import { errorMessage } from "../lib/errors";
import { formatBytes, localeTag } from "../lib/format";
import { getDailyHistory, getDailyWord } from "../lib/dailyInfo";
import { toIsoDate } from "../lib/taskViews";
import type { AppInfo } from "../lib/types";
import { primaryNav } from "../navigation/navigation";
import { useNoteStore } from "../stores/noteStore";
import { useSettingsStore } from "../stores/settingsStore";
import { useTaskStore } from "../stores/taskStore";

export function Dashboard() {
  const { t, i18n } = useTranslation();
  const [info, setInfo] = useState<AppInfo | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  const { tasks, allReminders, runtimeAvailable, loadAll, snoozeReminder, dismissReminder } =
    useTaskStore();
  const { createNote } = useNoteStore();
  const hiddenModules = useSettingsStore((s) => s.settings.hiddenModules);
  const [quickNote, setQuickNote] = useState("");
  const [quickNoteSaved, setQuickNoteSaved] = useState(false);
  const [nowClock, setNowClock] = useState(() => new Date());

  useEffect(() => {
    const id = window.setInterval(() => setNowClock(new Date()), 30_000);
    return () => window.clearInterval(id);
  }, []);

  const loadInfo = useCallback(async () => {
    setLoading(true);
    setError(null);
    try {
      setInfo(await api.getAppInfo());
    } catch (err) {
      setError(errorMessage(err));
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    void loadInfo();
    void loadAll();
  }, [loadInfo, loadAll]);

  const todayDate = new Date();
  const todayIso = toIsoDate(todayDate.getFullYear(), todayDate.getMonth(), todayDate.getDate());
  const today = new Intl.DateTimeFormat(localeTag(i18n.language), {
    weekday: "long",
    day: "numeric",
    month: "long",
    year: "numeric",
  }).format(todayDate);

  const wordOfDay = useMemo(() => getDailyWord(todayDate), [todayIso]);
  const historyOfDay = useMemo(() => getDailyHistory(todayDate), [todayIso]);
  const liveTime = new Intl.DateTimeFormat(localeTag(i18n.language), {
    hour: "2-digit",
    minute: "2-digit",
  }).format(nowClock);

  const handleSaveQuickNote = async () => {
    const text = quickNote.trim();
    if (!text || !runtimeAvailable) return;
    await createNote({
      title: `${t("dashboard.quickNote")} (${todayIso})`,
      content: text,
      tags: ["quick-note"],
    });
    setQuickNote("");
    setQuickNoteSaved(true);
    window.setTimeout(() => setQuickNoteSaved(false), 1800);
  };

  const taskStats = useMemo(() => {
    let dueToday = 0;
    let overdue = 0;
    let open = 0;
    let completed = 0;

    for (const task of tasks) {
      if (task.status === "completed") {
        completed += 1;
        continue;
      }
      if (task.status === "archived") continue;
      open += 1;
      const due = task.dueDate?.slice(0, 10);
      if (due === todayIso) dueToday += 1;
      else if (due && due < todayIso) overdue += 1;
    }
    return { dueToday, overdue, open, completed };
  }, [tasks, todayIso]);

  const taskTitleMap = useMemo(() => new Map(tasks.map((task) => [task.id, task.title])), [tasks]);

  const pendingReminders = useMemo(
    () =>
      allReminders
        .filter((r) => r.status === "pending" || r.status === "snoozed")
        .slice(0, 5),
    [allReminders],
  );

  return (
    <div className="page">
      <PageHeader
        title={t("dashboard.welcome")}
        description={t("dashboard.subtitle")}
        meta={
          <span className="page-header__date">
            {today} · <strong>{liveTime}</strong>
          </span>
        }
      />

      <section className="section" aria-labelledby="dashboard-daily-heading">
        <div className="section__head">
          <h2 id="dashboard-daily-heading">{t("dashboard.dailyHub")}</h2>
        </div>
        <div className="two-col-grid">
          <SectionCard title={t("dashboard.wordOfDay")}>
            <p style={{ margin: "0 0 6px", fontWeight: 700, fontSize: "1.05rem" }}>
              {wordOfDay.word}
            </p>
            <p className="muted-text" style={{ margin: 0 }}>
              {i18n.language === "en" ? wordOfDay.meaningEn : wordOfDay.meaningTr}
            </p>
          </SectionCard>

          <SectionCard title={t("dashboard.todayInHistory")}>
            <p style={{ margin: 0 }}>
              {i18n.language === "en" ? historyOfDay.en : historyOfDay.tr}
            </p>
          </SectionCard>
        </div>

        {runtimeAvailable ? (
          <SectionCard title={t("dashboard.quickNote")}>
            <div className="inline-form">
              <input
                type="text"
                className="input"
                value={quickNote}
                onChange={(e) => setQuickNote(e.target.value)}
                placeholder={t("dashboard.quickNotePlaceholder")}
              />
              <button
                type="button"
                className="button button--primary"
                onClick={() => void handleSaveQuickNote()}
              >
                {quickNoteSaved ? t("dashboard.quickNoteSaved") : t("dashboard.quickNoteSave")}
              </button>
            </div>
          </SectionCard>
        ) : null}
      </section>

      {runtimeAvailable ? (
        <section className="section" aria-labelledby="dashboard-tasks-heading">
          <div className="section__head">
            <h2 id="dashboard-tasks-heading">{t("dashboard.taskSummary")}</h2>
          </div>
          <div className="stat-grid">
            <StatCard
              label={t("dashboard.openTasks")}
              value={String(taskStats.open)}
              icon={<ListTodo size={16} />}
            />
            <StatCard
              label={t("dashboard.dueToday")}
              value={String(taskStats.dueToday)}
              icon={<CalendarCheck size={16} />}
            />
            <StatCard
              label={t("dashboard.overdue")}
              value={String(taskStats.overdue)}
              icon={<CircleAlert size={16} />}
            />
            <StatCard
              label={t("dashboard.completedTasks")}
              value={String(taskStats.completed)}
              icon={<CheckCircle2 size={16} />}
            />
          </div>

          <SectionCard title={t("dashboard.upcomingReminders")}>
            {pendingReminders.length === 0 ? (
              <p className="muted-text">{t("dashboard.noUpcomingReminders")}</p>
            ) : (
              <div className="subtask-list">
                {pendingReminders.map((rem) => (
                  <div key={rem.id} className="subtask-row">
                    <span>
                      <Bell size={14} style={{ marginRight: "6px", verticalAlign: "middle" }} />
                      <strong>{taskTitleMap.get(rem.taskId) ?? rem.taskId}</strong> ·{" "}
                      {new Date(rem.snoozeUntil ?? rem.triggerTime).toLocaleString()}
                    </span>
                    <div className="task-item__actions">
                      <button
                        type="button"
                        className="button"
                        onClick={() => void snoozeReminder(rem.id, 15)}
                      >
                        {t("tasks.snooze15")}
                      </button>
                      <button
                        type="button"
                        className="button"
                        onClick={() => void dismissReminder(rem.id)}
                      >
                        {t("tasks.dismiss")}
                      </button>
                    </div>
                  </div>
                ))}
              </div>
            )}
          </SectionCard>
        </section>
      ) : null}

      <section className="section" aria-labelledby="dashboard-status-heading">
        <div className="section__head">
          <h2 id="dashboard-status-heading">{t("dashboard.systemStatus")}</h2>
          {loading ? (
            <Badge>{t("dashboard.statusLoading")}</Badge>
          ) : error ? (
            <Badge tone="danger">{t("dashboard.statusError")}</Badge>
          ) : (
            <Badge tone="success">
              <CircleCheck size={12} aria-hidden="true" />
              {t("dashboard.statusReady")}
            </Badge>
          )}
        </div>

        {error ? (
          <div className="alert" role="alert">
            <TriangleAlert size={18} aria-hidden="true" />
            <div className="alert__body">
              <p className="alert__title">{t("dashboard.infoFailed")}</p>
              <p className="alert__detail">{error}</p>
              <button type="button" className="button" onClick={() => void loadInfo()}>
                <RefreshCw size={14} aria-hidden="true" />
                {t("common.retry")}
              </button>
            </div>
          </div>
        ) : (
          <>
            <div className="stat-grid">
              <StatCard
                label={t("dashboard.appVersion")}
                value={info?.appVersion ?? "—"}
                icon={<Layers size={16} />}
              />
              <StatCard
                label={t("dashboard.schemaVersion")}
                value={info ? String(info.schemaVersion) : "—"}
                icon={<Database size={16} />}
              />
              <StatCard
                label={t("dashboard.dbSize")}
                value={info ? formatBytes(info.dbSizeBytes, localeTag(i18n.language)) : "—"}
                icon={<HardDrive size={16} />}
              />
              <StatCard
                label={t("dashboard.platform")}
                value={info?.os ?? "—"}
                icon={<MonitorSmartphone size={16} />}
              />
            </div>
            <div className="kv-inline">
              <span className="kv-inline__label">{t("dashboard.dbPath")}</span>
              <code className="kv-inline__value">{info?.dbPath ?? "—"}</code>
            </div>
          </>
        )}
      </section>

      <section className="section" aria-labelledby="dashboard-modules-heading">
        <div className="section__head">
          <h2 id="dashboard-modules-heading">{t("dashboard.modules")}</h2>
          <p className="section__hint">{t("dashboard.modulesHint")}</p>
        </div>
        <div className="module-grid">
          {primaryNav
            .filter((entry) => entry.key !== "dashboard" && !hiddenModules.includes(entry.key))
            .map((entry) => {
              const Icon = entry.icon;
              return (
                <Link key={entry.key} to={entry.path} className="module-card">
                  <span className="module-card__icon" aria-hidden="true">
                    <Icon size={20} />
                  </span>
                  <span className="module-card__title">{t(`modules.${entry.key}.title`)}</span>
                  <span className="module-card__summary">{t(`modules.${entry.key}.summary`)}</span>
                  <span className="module-card__footer">
                    {entry.phase !== undefined ? (
                      <Badge tone="accent">
                        {t("common.phaseShort", { number: entry.phase })}
                      </Badge>
                    ) : (
                      <Badge tone="success">{t("dashboard.activeStatus")}</Badge>
                    )}
                    <span className="module-card__link">{t("dashboard.openModule")} →</span>
                  </span>
                </Link>
              );
            })}
        </div>
      </section>
    </div>
  );
}
