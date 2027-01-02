//! Flashcards, Decks and FSRS review persistence layer.

use chrono::Utc;
use rusqlite::{Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::fsrs::{
    extract_cards_from_markdown, schedule_card, CardMemory, CardState, Rating,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum CardType {
    #[default]
    Qa,
    Vocab,
    Image,
    NoteAuto,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct Deck {
    pub id: String,
    pub name: String,
    pub description: String,
    pub target_retention: f64,
    pub created_at: String,
    pub total_cards: i32,
    pub due_cards: i32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct Flashcard {
    pub id: String,
    pub deck_id: String,
    pub card_type: CardType,
    pub front: String,
    pub back: String,
    pub image_path: String,
    pub source_note_id: Option<String>,
    pub stability: f64,
    pub difficulty: f64,
    pub elapsed_days: i32,
    pub scheduled_days: i32,
    pub reps: i32,
    pub lapses: i32,
    pub state: CardState,
    pub due_at: String,
    pub last_review_at: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct LearnStats {
    pub total_cards: i32,
    pub due_today: i32,
    pub reviewed_today: i32,
    pub success_rate: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct IntervalPreview {
    pub again_days: i32,
    pub hard_days: i32,
    pub good_days: i32,
    pub easy_days: i32,
}

fn card_type_key(ct: CardType) -> &'static str {
    match ct {
        CardType::Qa => "qa",
        CardType::Vocab => "vocab",
        CardType::Image => "image",
        CardType::NoteAuto => "note_auto",
    }
}

fn card_type_from_key(raw: &str) -> CardType {
    match raw {
        "vocab" => CardType::Vocab,
        "image" => CardType::Image,
        "note_auto" => CardType::NoteAuto,
        _ => CardType::Qa,
    }
}

fn state_key(s: CardState) -> &'static str {
    match s {
        CardState::New => "new",
        CardState::Learning => "learning",
        CardState::Review => "review",
        CardState::Relearning => "relearning",
    }
}

fn state_from_key(raw: &str) -> CardState {
    match raw {
        "learning" => CardState::Learning,
        "review" => CardState::Review,
        "relearning" => CardState::Relearning,
        _ => CardState::New,
    }
}

fn map_card_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<Flashcard> {
    Ok(Flashcard {
        id: row.get(0)?,
        deck_id: row.get(1)?,
        card_type: card_type_from_key(&row.get::<_, String>(2)?),
        front: row.get(3)?,
        back: row.get(4)?,
        image_path: row.get(5)?,
        source_note_id: row.get(6)?,
        stability: row.get(7)?,
        difficulty: row.get(8)?,
        elapsed_days: row.get(9)?,
        scheduled_days: row.get(10)?,
        reps: row.get(11)?,
        lapses: row.get(12)?,
        state: state_from_key(&row.get::<_, String>(13)?),
        due_at: row.get(14)?,
        last_review_at: row.get(15)?,
        created_at: row.get(16)?,
    })
}

pub fn insert_deck(conn: &Connection, deck: &Deck) -> rusqlite::Result<Deck> {
    conn.execute(
        "INSERT INTO decks (id, name, description, target_retention, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        (
            &deck.id,
            &deck.name,
            &deck.description,
            deck.target_retention.clamp(0.80, 0.95),
            &deck.created_at,
        ),
    )?;
    Ok(deck.clone())
}

pub fn update_deck(
    conn: &Connection,
    id: &str,
    name: &str,
    description: &str,
    target_retention: f64,
) -> rusqlite::Result<usize> {
    conn.execute(
        "UPDATE decks SET name = ?2, description = ?3, target_retention = ?4 WHERE id = ?1",
        (id, name, description, target_retention.clamp(0.80, 0.95)),
    )
}

pub fn delete_deck(conn: &Connection, id: &str) -> rusqlite::Result<usize> {
    conn.execute("DELETE FROM decks WHERE id = ?1", [id])
}

pub fn list_decks(conn: &Connection, now_iso: &str) -> rusqlite::Result<Vec<Deck>> {
    let mut stmt = conn.prepare(
        "SELECT d.id, d.name, d.description, d.target_retention, d.created_at,
                (SELECT COUNT(*) FROM flashcards f WHERE f.deck_id = d.id) AS total_cards,
                (SELECT COUNT(*) FROM flashcards f WHERE f.deck_id = d.id AND f.due_at <= ?1) AS due_cards
         FROM decks d
         ORDER BY d.created_at ASC",
    )?;
    let rows = stmt.query_map([now_iso], |row| {
        Ok(Deck {
            id: row.get(0)?,
            name: row.get(1)?,
            description: row.get(2)?,
            target_retention: row.get(3)?,
            created_at: row.get(4)?,
            total_cards: row.get(5)?,
            due_cards: row.get(6)?,
        })
    })?;
    let mut out = Vec::new();
    for r in rows {
        out.push(r?);
    }
    Ok(out)
}

pub fn insert_flashcard(conn: &Connection, card: &Flashcard) -> rusqlite::Result<Flashcard> {
    conn.execute(
        "INSERT INTO flashcards (id, deck_id, card_type, front, back, image_path, source_note_id,
             stability, difficulty, elapsed_days, scheduled_days, reps, lapses, state, due_at, last_review_at, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17)",
        rusqlite::params![
            &card.id,
            &card.deck_id,
            card_type_key(card.card_type),
            &card.front,
            &card.back,
            &card.image_path,
            &card.source_note_id,
            card.stability,
            card.difficulty,
            card.elapsed_days,
            card.scheduled_days,
            card.reps,
            card.lapses,
            state_key(card.state),
            &card.due_at,
            &card.last_review_at,
            &card.created_at,
        ],
    )?;
    Ok(card.clone())
}

pub fn list_all_flashcards(conn: &Connection) -> rusqlite::Result<Vec<Flashcard>> {
    let mut stmt = conn.prepare(
        "SELECT id, deck_id, card_type, front, back, image_path, source_note_id,
                stability, difficulty, elapsed_days, scheduled_days, reps, lapses, state,
                due_at, last_review_at, created_at
         FROM flashcards ORDER BY created_at ASC",
    )?;
    let rows = stmt.query_map([], map_card_row)?;
    let mut out = Vec::new();
    for r in rows {
        out.push(r?);
    }
    Ok(out)
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct ReviewLogEntry {
    pub id: String,
    pub card_id: String,
    pub rating: i32,
    pub reviewed_at: String,
    pub elapsed_days: i32,
    pub scheduled_days: i32,
}

pub fn list_all_review_logs(conn: &Connection) -> rusqlite::Result<Vec<ReviewLogEntry>> {
    let mut stmt = conn.prepare(
        "SELECT id, card_id, rating, reviewed_at, elapsed_days, scheduled_days
         FROM review_logs ORDER BY reviewed_at ASC",
    )?;
    let rows = stmt.query_map([], |r| {
        Ok(ReviewLogEntry {
            id: r.get(0)?,
            card_id: r.get(1)?,
            rating: r.get(2)?,
            reviewed_at: r.get(3)?,
            elapsed_days: r.get(4)?,
            scheduled_days: r.get(5)?,
        })
    })?;
    let mut out = Vec::new();
    for r in rows {
        out.push(r?);
    }
    Ok(out)
}

pub fn list_flashcards(conn: &Connection, deck_id: &str) -> rusqlite::Result<Vec<Flashcard>> {
    let mut stmt = conn.prepare(
        "SELECT id, deck_id, card_type, front, back, image_path, source_note_id,
                stability, difficulty, elapsed_days, scheduled_days, reps, lapses, state,
                due_at, last_review_at, created_at
         FROM flashcards WHERE deck_id = ?1 ORDER BY created_at DESC",
    )?;
    let rows = stmt.query_map([deck_id], map_card_row)?;
    let mut out = Vec::new();
    for r in rows {
        out.push(r?);
    }
    Ok(out)
}

pub fn list_due_flashcards(
    conn: &Connection,
    deck_id: &str,
    now_iso: &str,
) -> rusqlite::Result<Vec<Flashcard>> {
    let mut stmt = conn.prepare(
        "SELECT id, deck_id, card_type, front, back, image_path, source_note_id,
                stability, difficulty, elapsed_days, scheduled_days, reps, lapses, state,
                due_at, last_review_at, created_at
         FROM flashcards
         WHERE deck_id = ?1 AND due_at <= ?2
         ORDER BY due_at ASC",
    )?;
    let rows = stmt.query_map([deck_id, now_iso], map_card_row)?;
    let mut out = Vec::new();
    for r in rows {
        out.push(r?);
    }
    Ok(out)
}

pub fn delete_flashcard(conn: &Connection, id: &str) -> rusqlite::Result<usize> {
    conn.execute("DELETE FROM flashcards WHERE id = ?1", [id])
}

pub fn preview_card_intervals(
    conn: &Connection,
    card_id: &str,
) -> rusqlite::Result<Option<IntervalPreview>> {
    let row: Option<(Flashcard, f64)> = conn
        .query_row(
            "SELECT f.id, f.deck_id, f.card_type, f.front, f.back, f.image_path, f.source_note_id,
                    f.stability, f.difficulty, f.elapsed_days, f.scheduled_days, f.reps, f.lapses, f.state,
                    f.due_at, f.last_review_at, f.created_at, d.target_retention
             FROM flashcards f
             INNER JOIN decks d ON d.id = f.deck_id
             WHERE f.id = ?1",
            [card_id],
            |row| Ok((map_card_row(row)?, row.get(17)?)),
        )
        .optional()?;

    let Some((card, retention)) = row else {
        return Ok(None);
    };

    let mem = CardMemory {
        stability: card.stability,
        difficulty: card.difficulty,
        reps: card.reps,
        lapses: card.lapses,
        state: card.state,
        last_review_at: card.last_review_at,
    };
    let now = Utc::now();
    Ok(Some(IntervalPreview {
        again_days: schedule_card(&mem, Rating::Again, retention, now).scheduled_days,
        hard_days: schedule_card(&mem, Rating::Hard, retention, now).scheduled_days,
        good_days: schedule_card(&mem, Rating::Good, retention, now).scheduled_days,
        easy_days: schedule_card(&mem, Rating::Easy, retention, now).scheduled_days,
    }))
}

pub fn review_flashcard(
    conn: &Connection,
    card_id: &str,
    rating_val: i32,
) -> rusqlite::Result<Option<Flashcard>> {
    let row: Option<(Flashcard, f64)> = conn
        .query_row(
            "SELECT f.id, f.deck_id, f.card_type, f.front, f.back, f.image_path, f.source_note_id,
                    f.stability, f.difficulty, f.elapsed_days, f.scheduled_days, f.reps, f.lapses, f.state,
                    f.due_at, f.last_review_at, f.created_at, d.target_retention
             FROM flashcards f
             INNER JOIN decks d ON d.id = f.deck_id
             WHERE f.id = ?1",
            [card_id],
            |row| Ok((map_card_row(row)?, row.get(17)?)),
        )
        .optional()?;

    let Some((mut card, retention)) = row else {
        return Ok(None);
    };

    let mem = CardMemory {
        stability: card.stability,
        difficulty: card.difficulty,
        reps: card.reps,
        lapses: card.lapses,
        state: card.state,
        last_review_at: card.last_review_at.clone(),
    };
    let now = Utc::now();
    let updated = schedule_card(&mem, Rating::from_i32(rating_val), retention, now);

    conn.execute(
        "UPDATE flashcards
         SET stability = ?2, difficulty = ?3, elapsed_days = ?4, scheduled_days = ?5,
             reps = ?6, lapses = ?7, state = ?8, due_at = ?9, last_review_at = ?10
         WHERE id = ?1",
        (
            &card.id,
            updated.stability,
            updated.difficulty,
            updated.elapsed_days,
            updated.scheduled_days,
            updated.reps,
            updated.lapses,
            state_key(updated.state),
            &updated.due_at,
            &updated.last_review_at,
        ),
    )?;

    conn.execute(
        "INSERT INTO review_logs (id, card_id, rating, reviewed_at, elapsed_days, scheduled_days)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        (
            Uuid::new_v4().to_string(),
            &card.id,
            rating_val.clamp(1, 4),
            &updated.last_review_at,
            updated.elapsed_days,
            updated.scheduled_days,
        ),
    )?;

    card.stability = updated.stability;
    card.difficulty = updated.difficulty;
    card.elapsed_days = updated.elapsed_days;
    card.scheduled_days = updated.scheduled_days;
    card.reps = updated.reps;
    card.lapses = updated.lapses;
    card.state = updated.state;
    card.due_at = updated.due_at;
    card.last_review_at = Some(updated.last_review_at);

    Ok(Some(card))
}

pub fn generate_cards_from_note(
    conn: &Connection,
    deck_id: &str,
    note_id: &str,
) -> rusqlite::Result<Vec<Flashcard>> {
    let content: Option<String> = conn
        .query_row("SELECT content FROM notes WHERE id = ?1", [note_id], |row| row.get(0))
        .optional()?;
    let Some(md) = content else {
        return Ok(Vec::new());
    };

    let pairs = extract_cards_from_markdown(&md);
    let now = Utc::now().to_rfc3339();
    let mut created = Vec::with_capacity(pairs.len());
    for (front, back) in pairs {
        let card = Flashcard {
            id: Uuid::new_v4().to_string(),
            deck_id: deck_id.to_string(),
            card_type: CardType::NoteAuto,
            front,
            back,
            image_path: String::new(),
            source_note_id: Some(note_id.to_string()),
            stability: 0.0,
            difficulty: 0.0,
            elapsed_days: 0,
            scheduled_days: 0,
            reps: 0,
            lapses: 0,
            state: CardState::New,
            due_at: now.clone(),
            last_review_at: None,
            created_at: now.clone(),
        };
        insert_flashcard(conn, &card)?;
        created.push(card);
    }
    Ok(created)
}

pub fn get_learn_stats(conn: &Connection, now_iso: &str, today_prefix: &str) -> rusqlite::Result<LearnStats> {
    let total_cards: i32 =
        conn.query_row("SELECT COUNT(*) FROM flashcards", [], |row| row.get(0))?;
    let due_today: i32 = conn.query_row(
        "SELECT COUNT(*) FROM flashcards WHERE due_at <= ?1",
        [now_iso],
        |row| row.get(0),
    )?;
    let reviewed_today: i32 = conn.query_row(
        "SELECT COUNT(*) FROM review_logs WHERE substr(reviewed_at, 1, 10) = ?1",
        [today_prefix],
        |row| row.get(0),
    )?;
    let total_reviews: i32 =
        conn.query_row("SELECT COUNT(*) FROM review_logs", [], |row| row.get(0))?;
    let passed_reviews: i32 = conn.query_row(
        "SELECT COUNT(*) FROM review_logs WHERE rating >= 2",
        [],
        |row| row.get(0),
    )?;

    let success_rate = if total_reviews > 0 {
        ((passed_reviews as f64 / total_reviews as f64) * 100.0).round() as i32
    } else {
        100
    };

    Ok(LearnStats {
        total_cards,
        due_today,
        reviewed_today,
        success_rate,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::open_in_memory;
    use crate::notes::{insert_note, Note};

    #[test]
    fn deck_card_review_and_note_import_flow() {
        let conn = open_in_memory();
        let now = Utc::now().to_rfc3339();
        insert_deck(
            &conn,
            &Deck {
                id: "d1".into(),
                name: "CS".into(),
                target_retention: 0.90,
                created_at: now.clone(),
                ..Default::default()
            },
        )
        .unwrap();

        insert_note(
            &conn,
            &Note {
                id: "n1".into(),
                title: "Algorithms".into(),
                content: "- Binary Search :: O(log n)\n- Merge Sort :: O(n log n)".into(),
                created_at: now.clone(),
                updated_at: now.clone(),
                ..Default::default()
            },
        )
        .unwrap();

        let imported = generate_cards_from_note(&conn, "d1", "n1").unwrap();
        assert_eq!(imported.len(), 2);

        let due = list_due_flashcards(&conn, "d1", &Utc::now().to_rfc3339()).unwrap();
        assert_eq!(due.len(), 2);

        let reviewed = review_flashcard(&conn, &due[0].id, 3).unwrap().unwrap();
        assert_eq!(reviewed.reps, 1);
        assert!(reviewed.scheduled_days >= 1);

        let stats = get_learn_stats(&conn, &Utc::now().to_rfc3339(), &now[..10]).unwrap();
        assert_eq!(stats.total_cards, 2);
        assert_eq!(stats.reviewed_today, 1);
    }
}
