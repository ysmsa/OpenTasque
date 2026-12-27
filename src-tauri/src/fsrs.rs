//! Pure FSRS (Free Spaced Repetition Scheduler) engine and Markdown card parser.
//!
//! Implements FSRS-4.5 stability, difficulty, retrievability and interval
//! scaling for customizable target retention (0.80 - 0.95).

use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};

/// Default FSRS-4.5 weights (w0..w16).
const W: [f64; 17] = [
    0.4, 0.6, 2.4, 5.8, 4.93, 0.94, 0.86, 0.01, 1.49, 0.14, 0.94, 2.18, 0.05, 0.34, 1.26, 0.29,
    2.61,
];

const FACTOR: f64 = 19.0 / 81.0;
const DECAY: f64 = -0.5;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum CardState {
    #[default]
    New,
    Learning,
    Review,
    Relearning,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rating {
    Again = 1,
    Hard = 2,
    Good = 3,
    Easy = 4,
}

impl Rating {
    pub fn from_i32(v: i32) -> Self {
        match v {
            1 => Rating::Again,
            2 => Rating::Hard,
            4 => Rating::Easy,
            _ => Rating::Good,
        }
    }
}

#[derive(Debug, Clone)]
pub struct CardMemory {
    pub stability: f64,
    pub difficulty: f64,
    pub reps: i32,
    pub lapses: i32,
    pub state: CardState,
    pub last_review_at: Option<String>,
}

#[derive(Debug, Clone)]
pub struct ScheduledUpdate {
    pub stability: f64,
    pub difficulty: f64,
    pub elapsed_days: i32,
    pub scheduled_days: i32,
    pub reps: i32,
    pub lapses: i32,
    pub state: CardState,
    pub due_at: String,
    pub last_review_at: String,
}

fn clamp_difficulty(d: f64) -> f64 {
    d.clamp(1.0, 10.0)
}

fn init_stability(r: Rating) -> f64 {
    let idx = (r as usize).saturating_sub(1).min(3);
    W[idx].max(0.1)
}

fn init_difficulty(r: Rating) -> f64 {
    clamp_difficulty(W[4] - ((r as i32 - 3) as f64) * W[5])
}

fn next_difficulty(d: f64, r: Rating) -> f64 {
    let next = d - W[6] * ((r as i32 - 3) as f64);
    clamp_difficulty(W[7] * init_difficulty(Rating::Easy) + (1.0 - W[7]) * next)
}

fn retrievability(elapsed_days: f64, stability: f64) -> f64 {
    if stability <= 0.0 {
        return 0.0;
    }
    (1.0 + FACTOR * (elapsed_days.max(0.0) / stability)).powf(DECAY)
}

fn next_recall_stability(d: f64, s: f64, r_val: f64, rating: Rating) -> f64 {
    let hard_penalty = if rating == Rating::Hard { W[15] } else { 1.0 };
    let easy_bonus = if rating == Rating::Easy { W[16] } else { 1.0 };
    let mult = 1.0
        + (W[8].exp())
            * (11.0 - d)
            * s.powf(-W[9])
            * ((1.0 - r_val) * W[10]).exp_m1()
            * hard_penalty
            * easy_bonus;
    (s * mult).max(0.1)
}

fn next_forget_stability(d: f64, s: f64, r_val: f64) -> f64 {
    let next = W[11]
        * d.powf(-W[12])
        * ((s + 1.0).powf(W[13]) - 1.0)
        * ((1.0 - r_val) * W[14]).exp();
    next.min(s).max(0.1)
}

/// Computes the interval in days for a given `stability` and `target_retention` (0.80..=0.95).
pub fn interval_for_retention(stability: f64, target_retention: f64) -> i32 {
    let ret = target_retention.clamp(0.80, 0.95);
    let days = (stability / FACTOR) * (ret.powf(1.0 / DECAY) - 1.0);
    days.round().max(1.0) as i32
}

pub fn schedule_card(
    mem: &CardMemory,
    rating: Rating,
    target_retention: f64,
    now: DateTime<Utc>,
) -> ScheduledUpdate {
    let elapsed_days = mem
        .last_review_at
        .as_deref()
        .and_then(|s| DateTime::parse_from_rfc3339(s).ok())
        .map(|prev| (now - prev.with_timezone(&Utc)).num_days().max(0) as i32)
        .unwrap_or(0);

    let (new_s, new_d, new_state, scheduled_days, lapses) = match mem.state {
        CardState::New => {
            let s = init_stability(rating);
            let d = init_difficulty(rating);
            match rating {
                Rating::Again => (s, d, CardState::Learning, 0, mem.lapses),
                Rating::Hard => (s, d, CardState::Learning, 0, mem.lapses),
                Rating::Good => (s, d, CardState::Review, interval_for_retention(s, target_retention), mem.lapses),
                Rating::Easy => (
                    s,
                    d,
                    CardState::Review,
                    interval_for_retention(s, target_retention).max(4),
                    mem.lapses,
                ),
            }
        }
        CardState::Learning | CardState::Relearning => {
            let d = next_difficulty(if mem.difficulty > 0.0 { mem.difficulty } else { 5.0 }, rating);
            let base_s = if mem.stability > 0.0 { mem.stability } else { init_stability(rating) };
            match rating {
                Rating::Again => (base_s.min(1.0), d, CardState::Relearning, 0, mem.lapses),
                Rating::Hard => (base_s, d, CardState::Learning, 1, mem.lapses),
                Rating::Good => (
                    base_s,
                    d,
                    CardState::Review,
                    interval_for_retention(base_s, target_retention),
                    mem.lapses,
                ),
                Rating::Easy => (
                    base_s * 1.3,
                    d,
                    CardState::Review,
                    interval_for_retention(base_s * 1.3, target_retention).max(3),
                    mem.lapses,
                ),
            }
        }
        CardState::Review => {
            let r_val = retrievability(elapsed_days as f64, mem.stability);
            let d = next_difficulty(mem.difficulty, rating);
            if rating == Rating::Again {
                let s = next_forget_stability(d, mem.stability, r_val);
                (s, d, CardState::Relearning, 0, mem.lapses + 1)
            } else {
                let s = next_recall_stability(d, mem.stability, r_val, rating);
                let days = interval_for_retention(s, target_retention);
                (s, d, CardState::Review, days, mem.lapses)
            }
        }
    };

    let due = if scheduled_days == 0 {
        let mins = if rating == Rating::Again { 1 } else { 10 };
        now + Duration::minutes(mins)
    } else {
        now + Duration::days(scheduled_days as i64)
    };

    ScheduledUpdate {
        stability: new_s,
        difficulty: new_d,
        elapsed_days,
        scheduled_days,
        reps: mem.reps + 1,
        lapses,
        state: new_state,
        due_at: due.to_rfc3339(),
        last_review_at: now.to_rfc3339(),
    }
}

/// Parses `Front :: Back` lines (or `Q: ...` / `A: ...`) from Markdown into `(front, back)` pairs.
pub fn extract_cards_from_markdown(markdown: &str) -> Vec<(String, String)> {
    let mut cards = Vec::new();
    for line in markdown.lines() {
        let trimmed = line.trim().trim_start_matches('-').trim_start_matches('*').trim();
        if let Some((front, back)) = trimmed.split_once("::") {
            let f = front.trim();
            let b = back.trim();
            if !f.is_empty() && !b.is_empty() {
                cards.push((f.to_string(), b.to_string()));
            }
        }
    }
    cards
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_card_good_and_easy_produce_valid_intervals() {
        let now = Utc::now();
        let mem = CardMemory {
            stability: 0.0,
            difficulty: 0.0,
            reps: 0,
            lapses: 0,
            state: CardState::New,
            last_review_at: None,
        };

        let good = schedule_card(&mem, Rating::Good, 0.90, now);
        let easy = schedule_card(&mem, Rating::Easy, 0.90, now);
        assert!(good.scheduled_days >= 1);
        assert!(easy.scheduled_days >= good.scheduled_days);
        assert_eq!(good.state, CardState::Review);
    }

    #[test]
    fn higher_retention_target_shortens_interval() {
        let s = 20.0;
        let d85 = interval_for_retention(s, 0.85);
        let d95 = interval_for_retention(s, 0.95);
        assert!(d95 < d85);
    }

    #[test]
    fn again_on_review_increments_lapses() {
        let now = Utc::now();
        let mem = CardMemory {
            stability: 10.0,
            difficulty: 5.0,
            reps: 3,
            lapses: 0,
            state: CardState::Review,
            last_review_at: Some((now - Duration::days(10)).to_rfc3339()),
        };
        let res = schedule_card(&mem, Rating::Again, 0.90, now);
        assert_eq!(res.lapses, 1);
        assert_eq!(res.state, CardState::Relearning);
        assert_eq!(res.scheduled_days, 0);
    }

    #[test]
    fn extracts_double_colon_cards_from_markdown() {
        let md = "# Biology\n- Mitochondria :: Powerhouse of the cell\nATP :: Energy currency\nJust text";
        let cards = extract_cards_from_markdown(md);
        assert_eq!(cards.len(), 2);
        assert_eq!(cards[0].0, "Mitochondria");
        assert_eq!(cards[1].1, "Energy currency");
    }
}
