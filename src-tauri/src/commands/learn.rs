use chrono::Utc;
use serde::Deserialize;
use tauri::State;
use uuid::Uuid;

use crate::fsrs::CardState;
use crate::learn::{
    delete_deck, delete_flashcard, generate_cards_from_note, get_learn_stats, insert_deck,
    insert_flashcard, list_decks, list_due_flashcards, list_flashcards, preview_card_intervals,
    review_flashcard, update_deck, CardType, Deck, Flashcard, IntervalPreview, LearnStats,
};
use crate::state::AppState;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateDeckInput {
    pub name: String,
    pub description: Option<String>,
    pub target_retention: Option<f64>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateCardInput {
    pub deck_id: String,
    pub card_type: Option<String>,
    pub front: String,
    pub back: String,
    pub image_path: Option<String>,
}

#[tauri::command]
pub fn create_deck_command(state: State<'_, AppState>, input: CreateDeckInput) -> Result<Deck, String> {
    let conn = state.db.lock().map_err(|_| "database lock is poisoned".to_string())?;
    let deck = Deck {
        id: Uuid::new_v4().to_string(),
        name: input.name,
        description: input.description.unwrap_or_default(),
        target_retention: input.target_retention.unwrap_or(0.90).clamp(0.80, 0.95),
        created_at: Utc::now().to_rfc3339(),
        total_cards: 0,
        due_cards: 0,
    };
    insert_deck(&conn, &deck).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn update_deck_command(
    state: State<'_, AppState>,
    id: String,
    name: String,
    description: String,
    target_retention: f64,
) -> Result<(), String> {
    let conn = state.db.lock().map_err(|_| "database lock is poisoned".to_string())?;
    update_deck(&conn, &id, &name, &description, target_retention).map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn delete_deck_command(state: State<'_, AppState>, id: String) -> Result<(), String> {
    let conn = state.db.lock().map_err(|_| "database lock is poisoned".to_string())?;
    delete_deck(&conn, &id).map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn list_decks_command(state: State<'_, AppState>) -> Result<Vec<Deck>, String> {
    let conn = state.db.lock().map_err(|_| "database lock is poisoned".to_string())?;
    list_decks(&conn, &Utc::now().to_rfc3339()).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn create_flashcard_command(
    state: State<'_, AppState>,
    input: CreateCardInput,
) -> Result<Flashcard, String> {
    let conn = state.db.lock().map_err(|_| "database lock is poisoned".to_string())?;
    let now = Utc::now().to_rfc3339();
    let card = Flashcard {
        id: Uuid::new_v4().to_string(),
        deck_id: input.deck_id,
        card_type: match input.card_type.as_deref() {
            Some("vocab") => CardType::Vocab,
            Some("image") => CardType::Image,
            Some("note_auto") => CardType::NoteAuto,
            _ => CardType::Qa,
        },
        front: input.front,
        back: input.back,
        image_path: input.image_path.unwrap_or_default(),
        source_note_id: None,
        stability: 0.0,
        difficulty: 0.0,
        elapsed_days: 0,
        scheduled_days: 0,
        reps: 0,
        lapses: 0,
        state: CardState::New,
        due_at: now.clone(),
        last_review_at: None,
        created_at: now,
    };
    insert_flashcard(&conn, &card).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn list_flashcards_command(
    state: State<'_, AppState>,
    deck_id: String,
) -> Result<Vec<Flashcard>, String> {
    let conn = state.db.lock().map_err(|_| "database lock is poisoned".to_string())?;
    list_flashcards(&conn, &deck_id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn list_due_flashcards_command(
    state: State<'_, AppState>,
    deck_id: String,
) -> Result<Vec<Flashcard>, String> {
    let conn = state.db.lock().map_err(|_| "database lock is poisoned".to_string())?;
    list_due_flashcards(&conn, &deck_id, &Utc::now().to_rfc3339()).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn delete_flashcard_command(state: State<'_, AppState>, id: String) -> Result<(), String> {
    let conn = state.db.lock().map_err(|_| "database lock is poisoned".to_string())?;
    delete_flashcard(&conn, &id).map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn preview_card_intervals_command(
    state: State<'_, AppState>,
    card_id: String,
) -> Result<Option<IntervalPreview>, String> {
    let conn = state.db.lock().map_err(|_| "database lock is poisoned".to_string())?;
    preview_card_intervals(&conn, &card_id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn review_flashcard_command(
    state: State<'_, AppState>,
    card_id: String,
    rating: i32,
) -> Result<Option<Flashcard>, String> {
    let conn = state.db.lock().map_err(|_| "database lock is poisoned".to_string())?;
    review_flashcard(&conn, &card_id, rating).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn generate_cards_from_note_command(
    state: State<'_, AppState>,
    deck_id: String,
    note_id: String,
) -> Result<Vec<Flashcard>, String> {
    let conn = state.db.lock().map_err(|_| "database lock is poisoned".to_string())?;
    generate_cards_from_note(&conn, &deck_id, &note_id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_learn_stats_command(state: State<'_, AppState>) -> Result<LearnStats, String> {
    let conn = state.db.lock().map_err(|_| "database lock is poisoned".to_string())?;
    let now = Utc::now().to_rfc3339();
    let today = &now[..10];
    get_learn_stats(&conn, &now, today).map_err(|e| e.to_string())
}
