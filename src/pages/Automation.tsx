import { useEffect, useState, type FormEvent } from "react";
import { useTranslation } from "react-i18next";
import { ArrowRight, Play, Plus, Trash2, TriangleAlert, Workflow, Zap } from "lucide-react";
import { Badge, PageHeader, SectionCard } from "../components/ui/primitives";
import { useAutomationStore } from "../stores/automationStore";

export function Automation() {
  const { t } = useTranslation();
  const { rules, logs, runtimeAvailable, loadAll, createRule, toggleRule, deleteRule, runNow } =
    useAutomationStore();

  const [name, setName] = useState("");
  const [triggerType, setTriggerType] = useState("time_of_day");
  const [triggerValue, setTriggerValue] = useState("14:00");
  const [conditionType, setConditionType] = useState("always");
  const [actionType, setActionType] = useState("open_route");
  const [actionValue, setActionValue] = useState("/learn");

  useEffect(() => {
    void loadAll();
  }, [loadAll]);

  const handleCreate = async (e: FormEvent) => {
    e.preventDefault();
    if (!name.trim()) return;
    await createRule({
      name: name.trim(),
      triggerType,
      triggerValue: triggerValue.trim(),
      conditionType,
      actionType,
      actionValue: actionValue.trim(),
    });
    setName("");
  };

  const addPreset = async (preset: "daily_fsrs" | "idle_break" | "focus_afternoon") => {
    if (!runtimeAvailable) return;
    if (preset === "daily_fsrs") {
      await createRule({
        name: t("automation.presetFsrs"),
        triggerType: "time_of_day",
        triggerValue: "14:00",
        conditionType: "has_due_cards",
        actionType: "open_route",
        actionValue: "/learn",
      });
    } else if (preset === "idle_break") {
      await createRule({
        name: t("automation.presetIdle"),
        triggerType: "idle_minutes",
        triggerValue: "15",
        conditionType: "always",
        actionType: "send_notification",
        actionValue: t("automation.presetIdleBody"),
      });
    } else {
      await createRule({
        name: t("automation.presetFocus"),
        triggerType: "time_of_day",
        triggerValue: "09:00",
        conditionType: "weekday_only",
        actionType: "start_focus_mode",
        actionValue: "/schedule",
      });
    }
  };

  return (
    <div className="page">
      <PageHeader title={t("automation.title")} description={t("automation.subtitle")} />

      {!runtimeAvailable ? (
        <div className="alert" role="status">
          <TriangleAlert size={18} aria-hidden="true" />
          <div className="alert__body">
            <p className="alert__title">{t("automation.runtimeRequired")}</p>
          </div>
        </div>
      ) : null}

      <SectionCard
        title={t("automation.builderTitle")}
        description={t("automation.builderSubtitle")}
      >
        <div className="category-chips" style={{ marginBottom: "14px" }}>
          <button
            type="button"
            className="tag-chip"
            disabled={!runtimeAvailable}
            onClick={() => void addPreset("daily_fsrs")}
          >
            <Zap size={12} aria-hidden="true" /> {t("automation.presetFsrs")}
          </button>
          <button
            type="button"
            className="tag-chip"
            disabled={!runtimeAvailable}
            onClick={() => void addPreset("idle_break")}
          >
            <Zap size={12} aria-hidden="true" /> {t("automation.presetIdle")}
          </button>
          <button
            type="button"
            className="tag-chip"
            disabled={!runtimeAvailable}
            onClick={() => void addPreset("focus_afternoon")}
          >
            <Zap size={12} aria-hidden="true" /> {t("automation.presetFocus")}
          </button>
        </div>

        <form
          onSubmit={(e) => void handleCreate(e)}
          style={{ display: "flex", flexDirection: "column", gap: "12px" }}
        >
          <label className="field">
            <span>{t("automation.ruleName")}</span>
            <input
              type="text"
              className="input"
              required
              value={name}
              onChange={(e) => setName(e.target.value)}
              placeholder={t("automation.ruleNamePlaceholder")}
            />
          </label>

          <div className="form-grid">
            <label className="field">
              <span>{t("automation.triggerLabel")}</span>
              <select
                className="select"
                value={triggerType}
                onChange={(e) => {
                  const val = e.target.value;
                  setTriggerType(val);
                  if (val === "time_of_day") setTriggerValue("14:00");
                  else if (val === "idle_minutes") setTriggerValue("15");
                  else setTriggerValue("startup");
                }}
              >
                <option value="time_of_day">{t("automation.triggers.time_of_day")}</option>
                <option value="idle_minutes">{t("automation.triggers.idle_minutes")}</option>
                <option value="app_start">{t("automation.triggers.app_start")}</option>
              </select>
            </label>

            <label className="field">
              <span>{t("automation.triggerValueLabel")}</span>
              <input
                type={triggerType === "time_of_day" ? "time" : "text"}
                className="input"
                value={triggerValue}
                onChange={(e) => setTriggerValue(e.target.value)}
              />
            </label>

            <label className="field">
              <span>{t("automation.conditionLabel")}</span>
              <select
                className="select"
                value={conditionType}
                onChange={(e) => setConditionType(e.target.value)}
              >
                <option value="always">{t("automation.conditions.always")}</option>
                <option value="has_due_cards">{t("automation.conditions.has_due_cards")}</option>
                <option value="has_open_tasks">{t("automation.conditions.has_open_tasks")}</option>
                <option value="weekday_only">{t("automation.conditions.weekday_only")}</option>
              </select>
            </label>

            <label className="field">
              <span>{t("automation.actionLabel")}</span>
              <select
                className="select"
                value={actionType}
                onChange={(e) => {
                  const val = e.target.value;
                  setActionType(val);
                  if (val === "open_route") setActionValue("/learn");
                  else setActionValue("");
                }}
              >
                <option value="open_route">{t("automation.actions.open_route")}</option>
                <option value="send_notification">{t("automation.actions.send_notification")}</option>
                <option value="start_focus_mode">{t("automation.actions.start_focus_mode")}</option>
              </select>
            </label>

            <label className="field">
              <span>{t("automation.actionValueLabel")}</span>
              {actionType === "open_route" ? (
                <select
                  className="select"
                  value={actionValue}
                  onChange={(e) => setActionValue(e.target.value)}
                >
                  <option value="/learn">/learn</option>
                  <option value="/tasks">/tasks</option>
                  <option value="/schedule">/schedule</option>
                  <option value="/notes">/notes</option>
                  <option value="/habits">/habits</option>
                </select>
              ) : (
                <input
                  type="text"
                  className="input"
                  value={actionValue}
                  onChange={(e) => setActionValue(e.target.value)}
                  placeholder={t("automation.actionMessagePlaceholder")}
                />
              )}
            </label>
          </div>

          <button
            type="submit"
            className="button button--primary"
            disabled={!runtimeAvailable}
            style={{ alignSelf: "flex-start" }}
          >
            <Plus size={14} aria-hidden="true" />
            {t("automation.createRule")}
          </button>
        </form>
      </SectionCard>

      <SectionCard title={t("automation.rulesTitle")}>
        {rules.length === 0 ? (
          <p className="muted-text">{t("automation.noRules")}</p>
        ) : (
          <div className="subtask-list">
            {rules.map((rule) => (
              <div key={rule.id} className="subtask-row">
                <div style={{ display: "flex", flexDirection: "column", gap: "4px" }}>
                  <div style={{ display: "flex", alignItems: "center", gap: "8px" }}>
                    <Workflow size={15} />
                    <strong>{rule.name}</strong>
                    <Badge tone={rule.enabled ? "success" : "neutral"}>
                      {rule.enabled ? t("automation.enabled") : t("automation.disabled")}
                    </Badge>
                  </div>
                  <span className="muted-text" style={{ fontSize: "0.8rem" }}>
                    {t(`automation.triggers.${rule.triggerType}`)} ({rule.triggerValue}){" "}
                    <ArrowRight size={11} style={{ verticalAlign: "middle" }} />{" "}
                    {t(`automation.conditions.${rule.conditionType}`)}{" "}
                    <ArrowRight size={11} style={{ verticalAlign: "middle" }} />{" "}
                    {t(`automation.actions.${rule.actionType}`)} ({rule.actionValue || "—"})
                  </span>
                </div>

                <div className="task-item__actions">
                  <button
                    type="button"
                    className="button"
                    onClick={() => void runNow(rule.id)}
                    aria-label={t("automation.runNow")}
                  >
                    <Play size={13} aria-hidden="true" />
                    {t("automation.runNow")}
                  </button>
                  <button
                    type="button"
                    className="button"
                    onClick={() => void toggleRule(rule.id, !rule.enabled)}
                  >
                    {rule.enabled ? t("automation.pause") : t("automation.enable")}
                  </button>
                  <button
                    type="button"
                    className="icon-button"
                    onClick={() => void deleteRule(rule.id)}
                    aria-label={t("tasks.deleteTask")}
                  >
                    <Trash2 size={14} />
                  </button>
                </div>
              </div>
            ))}
          </div>
        )}
      </SectionCard>

      <SectionCard title={t("automation.logsTitle")}>
        {logs.length === 0 ? (
          <p className="muted-text">{t("automation.noLogs")}</p>
        ) : (
          <div className="subtask-list">
            {logs.map((log) => (
              <div key={log.id} className="subtask-row">
                <span>
                  <strong>{log.ruleName}</strong> — {log.summary}
                </span>
                <span className="muted-text">{new Date(log.executedAt).toLocaleString()}</span>
              </div>
            ))}
          </div>
        )}
      </SectionCard>
    </div>
  );
}
