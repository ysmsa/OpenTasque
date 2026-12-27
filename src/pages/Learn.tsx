import { useEffect, useState, type FormEvent } from "react";
import { useTranslation } from "react-i18next";
import {
  BookOpen,
  FileDown,
  Layers,
  Plus,
  RotateCcw,
  Trash2,
  TriangleAlert,
  X,
} from "lucide-react";
import { Badge, PageHeader, SectionCard, StatCard } from "../components/ui/primitives";
import type { CardType } from "../lib/types";
import { useLearnStore } from "../stores/learnStore";
import { useNoteStore } from "../stores/noteStore";

export function Learn() {
  const { t } = useTranslation();
  const {
    decks,
    cards,
    dueCards,
    stats,
    preview,
    runtimeAvailable,
    loadAll,
    selectDeck,
    createDeck,
    deleteDeck,
    createCard,
    deleteCard,
    reviewCard,
    importFromNote,
  } = useLearnStore();
  const { notes, loadAll: loadNotes } = useNoteStore();

  const [activeDeckId, setActiveDeckId] = useState<string | null>(null);
  const [studying, setStudying] = useState(false);
  const [flipped, setFlipped] = useState(false);

  // Create deck modal
  const [deckModal, setDeckModal] = useState(false);
  const [deckName, setDeckName] = useState("");
  const [deckDesc, setDeckDesc] = useState("");
  const [deckRetention, setDeckRetention] = useState("90");

  // Create card form
  const [cardType, setCardType] = useState<CardType>("qa");
  const [front, setFront] = useState("");
  const [back, setBack] = useState("");

  // Import from notes
  const [importNoteId, setImportNoteId] = useState("");
  const [importCount, setImportCount] = useState<number | null>(null);

  useEffect(() => {
    void loadAll();
    void loadNotes();
  }, [loadAll, loadNotes]);

  const activeDeck = decks.find((d) => d.id === activeDeckId) ?? null;
  const currentDue = dueCards[0] ?? null;

  const handleSelectDeck = async (id: string) => {
    setActiveDeckId(id);
    setStudying(false);
    setFlipped(false);
    setImportCount(null);
    await selectDeck(id);
  };

  const handleCreateDeck = async (e: FormEvent) => {
    e.preventDefault();
    if (!deckName.trim()) return;
    const ret = Math.min(95, Math.max(80, Number.parseInt(deckRetention, 10) || 90)) / 100;
    const deck = await createDeck(deckName.trim(), deckDesc.trim(), ret);
    setDeckName("");
    setDeckDesc("");
    setDeckModal(false);
    await handleSelectDeck(deck.id);
  };

  const handleCreateCard = async (e: FormEvent) => {
    e.preventDefault();
    if (!activeDeck || !front.trim() || !back.trim()) return;
    await createCard({
      deckId: activeDeck.id,
      cardType,
      front: front.trim(),
      back: back.trim(),
    });
    setFront("");
    setBack("");
  };

  const handleReview = async (rating: number) => {
    if (!activeDeck || !currentDue) return;
    setFlipped(false);
    await reviewCard(activeDeck.id, currentDue.id, rating);
  };

  const handleImportNote = async () => {
    if (!activeDeck || !importNoteId) return;
    const count = await importFromNote(activeDeck.id, importNoteId);
    setImportCount(count);
  };

  useEffect(() => {
    if (!studying || !currentDue) return;
    const onKey = (e: KeyboardEvent) => {
      if (e.code === "Space" && !flipped) {
        e.preventDefault();
        setFlipped(true);
      } else if (flipped) {
        if (e.key === "1") void handleReview(1);
        else if (e.key === "2") void handleReview(2);
        else if (e.key === "3") void handleReview(3);
        else if (e.key === "4") void handleReview(4);
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  });

  const formatInterval = (days: number) =>
    days <= 0 ? t("learn.todayShort") : `${days} ${t("learn.daysShort")}`;

  return (
    <div className="page">
      <PageHeader
        title={t("learn.title")}
        description={t("learn.subtitle")}
        meta={
          <button
            type="button"
            className="button button--primary"
            onClick={() => setDeckModal(true)}
            disabled={!runtimeAvailable}
          >
            <Plus size={16} aria-hidden="true" />
            {t("learn.newDeck")}
          </button>
        }
      />

      {!runtimeAvailable ? (
        <div className="alert" role="status">
          <TriangleAlert size={18} aria-hidden="true" />
          <div className="alert__body">
            <p className="alert__title">{t("learn.runtimeRequired")}</p>
          </div>
        </div>
      ) : null}

      <div className="stat-grid">
        <StatCard label={t("learn.statsTotal")} value={String(stats?.totalCards ?? 0)} />
        <StatCard label={t("learn.statsDue")} value={String(stats?.dueToday ?? 0)} />
        <StatCard label={t("learn.statsReviewed")} value={String(stats?.reviewedToday ?? 0)} />
        <StatCard label={t("learn.statsAccuracy")} value={`${stats?.successRate ?? 100}%`} />
      </div>

      <div className="learn-layout">
        <aside className="card learn-decks">
          <div className="card__head">
            <h2 className="card__title">
              <Layers size={16} style={{ marginRight: "6px", verticalAlign: "middle" }} />
              {t("learn.decksTitle")}
            </h2>
          </div>
          <div className="card__body">
            {decks.length === 0 ? (
              <p className="muted-text">{t("learn.noDecks")}</p>
            ) : (
              <div className="notes-list">
                {decks.map((deck) => (
                  <div key={deck.id} className="notes-folder-row">
                    <button
                      type="button"
                      className={`notes-list__item${
                        activeDeckId === deck.id ? " notes-list__item--active" : ""
                      }`}
                      style={{ flex: 1 }}
                      onClick={() => void handleSelectDeck(deck.id)}
                    >
                      <span className="notes-list__title">{deck.name}</span>
                      <span className="muted-text">
                        {deck.dueCards} / {deck.totalCards} {t("learn.dueLabel")} ·{" "}
                        {Math.round(deck.targetRetention * 100)}%
                      </span>
                    </button>
                    <button
                      type="button"
                      className="icon-button"
                      onClick={() => {
                        if (window.confirm(t("learn.deleteDeckConfirm"))) {
                          void deleteDeck(deck.id);
                          if (activeDeckId === deck.id) setActiveDeckId(null);
                        }
                      }}
                      aria-label={t("tasks.deleteTask")}
                    >
                      <Trash2 size={14} />
                    </button>
                  </div>
                ))}
              </div>
            )}
          </div>
        </aside>

        <section className="card learn-main">
          {!activeDeck ? (
            <div className="empty-state">
              <h3>{t("learn.selectDeckTitle")}</h3>
              <p>{t("learn.selectDeckDescription")}</p>
            </div>
          ) : studying ? (
            <div className="card__body study-stage">
              <div className="study-stage__head">
                <Badge tone="accent">
                  {activeDeck.name} · {dueCards.length} {t("learn.remaining")}
                </Badge>
                <button type="button" className="button" onClick={() => setStudying(false)}>
                  {t("learn.exitStudy")}
                </button>
              </div>

              {!currentDue ? (
                <div className="empty-state">
                  <h3>{t("learn.sessionCompleteTitle")}</h3>
                  <p>{t("learn.sessionCompleteBody")}</p>
                </div>
              ) : (
                <div className="flashcard-box">
                  <div className="flashcard-box__meta">
                    <Badge>{t(`learn.cardTypes.${currentDue.cardType}`)}</Badge>
                    <span className="muted-text">
                      {t("learn.reps")}: {currentDue.reps} · S: {currentDue.stability.toFixed(1)}
                    </span>
                  </div>

                  <div className="flashcard-box__front">{currentDue.front}</div>

                  {flipped ? (
                    <>
                      <hr className="flashcard-box__divider" />
                      <div className="flashcard-box__back">{currentDue.back}</div>
                      <div className="rating-grid">
                        <button
                          type="button"
                          className="button button--danger"
                          onClick={() => void handleReview(1)}
                        >
                          1 · {t("learn.again")} (
                          {formatInterval(preview?.againDays ?? 0)})
                        </button>
                        <button type="button" className="button" onClick={() => void handleReview(2)}>
                          2 · {t("learn.hard")} (
                          {formatInterval(preview?.hardDays ?? 1)})
                        </button>
                        <button
                          type="button"
                          className="button button--primary"
                          onClick={() => void handleReview(3)}
                        >
                          3 · {t("learn.good")} (
                          {formatInterval(preview?.goodDays ?? 1)})
                        </button>
                        <button type="button" className="button" onClick={() => void handleReview(4)}>
                          4 · {t("learn.easy")} (
                          {formatInterval(preview?.easyDays ?? 4)})
                        </button>
                      </div>
                    </>
                  ) : (
                    <button
                      type="button"
                      className="button button--primary"
                      onClick={() => setFlipped(true)}
                    >
                      <RotateCcw size={14} aria-hidden="true" />
                      {t("learn.showAnswer")}
                    </button>
                  )}
                </div>
              )}
            </div>
          ) : (
            <div className="card__body" style={{ display: "flex", flexDirection: "column", gap: "16px" }}>
              <div className="study-stage__head">
                <div>
                  <h2 style={{ margin: 0 }}>{activeDeck.name}</h2>
                  {activeDeck.description ? (
                    <p className="muted-text" style={{ margin: "4px 0 0" }}>
                      {activeDeck.description}
                    </p>
                  ) : null}
                </div>
                <button
                  type="button"
                  className="button button--primary"
                  disabled={dueCards.length === 0}
                  onClick={() => {
                    setFlipped(false);
                    setStudying(true);
                  }}
                >
                  <BookOpen size={15} aria-hidden="true" />
                  {t("learn.startReview")} ({dueCards.length})
                </button>
              </div>

              <SectionCard title={t("learn.addCardTitle")}>
                <form
                  onSubmit={(e) => void handleCreateCard(e)}
                  style={{ display: "flex", flexDirection: "column", gap: "10px" }}
                >
                  <select
                    className="select"
                    value={cardType}
                    onChange={(e) => setCardType(e.target.value as CardType)}
                  >
                    <option value="qa">{t("learn.cardTypes.qa")}</option>
                    <option value="vocab">{t("learn.cardTypes.vocab")}</option>
                    <option value="image">{t("learn.cardTypes.image")}</option>
                  </select>
                  <input
                    type="text"
                    className="input"
                    required
                    value={front}
                    onChange={(e) => setFront(e.target.value)}
                    placeholder={t("learn.frontPlaceholder")}
                  />
                  <textarea
                    className="textarea"
                    rows={2}
                    required
                    value={back}
                    onChange={(e) => setBack(e.target.value)}
                    placeholder={t("learn.backPlaceholder")}
                  />
                  <button type="submit" className="button button--primary" style={{ alignSelf: "flex-start" }}>
                    <Plus size={14} aria-hidden="true" />
                    {t("learn.addCard")}
                  </button>
                </form>
              </SectionCard>

              <SectionCard
                title={t("learn.importFromNoteTitle")}
                description={t("learn.importFromNoteHint")}
              >
                <div className="inline-form">
                  <select
                    className="select"
                    value={importNoteId}
                    onChange={(e) => setImportNoteId(e.target.value)}
                  >
                    <option value="">{t("learn.selectNote")}</option>
                    {notes.map((n) => (
                      <option key={n.id} value={n.id}>
                        {n.title}
                      </option>
                    ))}
                  </select>
                  <button
                    type="button"
                    className="button"
                    disabled={!importNoteId}
                    onClick={() => void handleImportNote()}
                  >
                    <FileDown size={14} aria-hidden="true" />
                    {t("learn.importButton")}
                  </button>
                </div>
                {importCount !== null ? (
                  <p className="muted-text" style={{ marginTop: "6px" }}>
                    {t("learn.importedCount", { count: importCount })}
                  </p>
                ) : null}
              </SectionCard>

              <div className="subtask-list">
                {cards.map((card) => (
                  <div key={card.id} className="subtask-row">
                    <div>
                      <strong>{card.front}</strong>
                      <div className="muted-text">{card.back}</div>
                    </div>
                    <div className="task-item__actions">
                      <Badge>{card.state}</Badge>
                      <button
                        type="button"
                        className="icon-button"
                        onClick={() => void deleteCard(activeDeck.id, card.id)}
                        aria-label={t("tasks.deleteTask")}
                      >
                        <Trash2 size={14} />
                      </button>
                    </div>
                  </div>
                ))}
              </div>
            </div>
          )}
        </section>
      </div>

      {deckModal ? (
        <div className="modal-backdrop" role="dialog" aria-modal="true">
          <div className="modal">
            <div className="modal__head">
              <h2>{t("learn.newDeck")}</h2>
              <button
                type="button"
                className="icon-button"
                onClick={() => setDeckModal(false)}
                aria-label={t("tasks.cancel")}
              >
                <X size={18} />
              </button>
            </div>
            <form className="modal__body" onSubmit={(e) => void handleCreateDeck(e)}>
              <label className="field">
                <span>{t("learn.deckName")}</span>
                <input
                  type="text"
                  className="input"
                  required
                  value={deckName}
                  onChange={(e) => setDeckName(e.target.value)}
                  placeholder={t("learn.deckNamePlaceholder")}
                />
              </label>

              <label className="field">
                <span>{t("learn.deckDesc")}</span>
                <input
                  type="text"
                  className="input"
                  value={deckDesc}
                  onChange={(e) => setDeckDesc(e.target.value)}
                />
              </label>

              <label className="field">
                <span>
                  {t("learn.targetRetention")}: {deckRetention}%
                </span>
                <input
                  type="range"
                  min={80}
                  max={95}
                  value={deckRetention}
                  onChange={(e) => setDeckRetention(e.target.value)}
                />
              </label>

              <div className="modal__foot">
                <button type="button" className="button" onClick={() => setDeckModal(false)}>
                  {t("tasks.cancel")}
                </button>
                <button type="submit" className="button button--primary">
                  {t("tasks.saveTask")}
                </button>
              </div>
            </form>
          </div>
        </div>
      ) : null}
    </div>
  );
}
