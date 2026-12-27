import { create } from "zustand";
import { api, isTauriRuntime } from "../lib/api";
import { errorMessage } from "../lib/errors";
import type { Deck, Flashcard, IntervalPreview, LearnStats } from "../lib/types";

interface LearnState {
  decks: Deck[];
  cards: Flashcard[];
  dueCards: Flashcard[];
  stats: LearnStats | null;
  preview: IntervalPreview | null;
  loading: boolean;
  error: string | null;
  runtimeAvailable: boolean;

  loadAll: () => Promise<void>;
  selectDeck: (deckId: string) => Promise<void>;
  createDeck: (name: string, description: string, targetRetention: number) => Promise<Deck>;
  deleteDeck: (id: string) => Promise<void>;
  createCard: (input: {
    deckId: string;
    cardType: string;
    front: string;
    back: string;
    imagePath?: string;
  }) => Promise<void>;
  deleteCard: (deckId: string, cardId: string) => Promise<void>;
  loadPreview: (cardId: string) => Promise<void>;
  reviewCard: (deckId: string, cardId: string, rating: number) => Promise<void>;
  importFromNote: (deckId: string, noteId: string) => Promise<number>;
}

export const useLearnStore = create<LearnState>((set, get) => ({
  decks: [],
  cards: [],
  dueCards: [],
  stats: null,
  preview: null,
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
      const [decks, stats] = await Promise.all([api.listDecks(), api.getLearnStats()]);
      set({ decks, stats, loading: false });
    } catch (err) {
      set({ error: errorMessage(err), loading: false });
    }
  },

  selectDeck: async (deckId) => {
    if (!isTauriRuntime()) return;
    const [cards, dueCards] = await Promise.all([
      api.listFlashcards(deckId),
      api.listDueFlashcards(deckId),
    ]);
    set({ cards, dueCards, preview: null });
    if (dueCards[0]) {
      await get().loadPreview(dueCards[0].id);
    }
  },

  createDeck: async (name, description, targetRetention) => {
    const deck = await api.createDeck({ name, description, targetRetention });
    await get().loadAll();
    return deck;
  },

  deleteDeck: async (id) => {
    await api.deleteDeck(id);
    set((s) => ({ decks: s.decks.filter((d) => d.id !== id), cards: [], dueCards: [] }));
    await get().loadAll();
  },

  createCard: async (input) => {
    await api.createFlashcard(input);
    await Promise.all([get().selectDeck(input.deckId), get().loadAll()]);
  },

  deleteCard: async (deckId, cardId) => {
    await api.deleteFlashcard(cardId);
    await Promise.all([get().selectDeck(deckId), get().loadAll()]);
  },

  loadPreview: async (cardId) => {
    const preview = await api.previewCardIntervals(cardId);
    set({ preview });
  },

  reviewCard: async (deckId, cardId, rating) => {
    await api.reviewFlashcard(cardId, rating);
    await Promise.all([get().selectDeck(deckId), get().loadAll()]);
  },

  importFromNote: async (deckId, noteId) => {
    const created = await api.generateCardsFromNote(deckId, noteId);
    await Promise.all([get().selectDeck(deckId), get().loadAll()]);
    return created.length;
  },
}));
