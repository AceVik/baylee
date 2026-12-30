//! What a seat keeps when its model changes in the middle of a match: the
//! notes of the models before, and that Central is told once the new one has
//! its first question.

use crate::mind::{Checked, Disclosure, Mind, Readiness, Request, Thinking};
use std::collections::VecDeque;
use std::fmt::Write as _;
use std::sync::{Arc, Mutex, PoisonError};

/// The latest notes kept, and the characters of each.
const KEPT: usize = 16;
const NOTE_CHARS: usize = 300;

/// The notes of a match's models, by the turn. They are a model's own words
/// about a table others write on as well: data for the next one.
#[derive(Clone, Debug, Default)]
pub struct Notes(Arc<Mutex<VecDeque<(u32, String)>>>);

impl Notes {
    /// Keeps `text`, noted in `turn`.
    pub fn keep(&self, turn: u32, text: &str) {
        let line = text.split_whitespace().collect::<Vec<_>>().join(" ");
        let line: String = line
            .chars()
            .filter(|c| !c.is_control())
            .take(NOTE_CHARS)
            .collect();
        if line.is_empty() {
            return;
        }
        let mut notes = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if notes.back().is_some_and(|(_, last)| *last == line) {
            return;
        }
        notes.push_back((turn, line));
        while notes.len() > KEPT {
            notes.pop_front();
        }
    }

    /// The notes as lines for the next model; `None` without any.
    #[must_use]
    pub fn told(&self) -> Option<Arc<str>> {
        let notes = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if notes.is_empty() {
            return None;
        }
        let mut out = String::new();
        for (turn, note) in &*notes {
            let _ = writeln!(out, "Turn {turn}: {note}");
        }
        Some(Arc::from(out.trim_end()))
    }
}

/// Told once, with the turn, when the mind gets its first question.
pub type First = Box<dyn FnOnce(u32) + Send>;

/// `mind`, whose notes are kept and whose first question is told of.
pub struct Telling {
    mind: Arc<dyn Mind>,
    notes: Notes,
    first: Mutex<Option<First>>,
}

impl Telling {
    /// Wraps `mind`; `first` is told of its first question.
    #[must_use]
    pub fn over(mind: Arc<dyn Mind>, notes: Notes, first: Option<First>) -> Arc<dyn Mind> {
        Arc::new(Self {
            mind,
            notes,
            first: Mutex::new(first),
        })
    }
}

/// What an answer's note says to the next model: what the model said, else
/// what it chose ([`crate::llm`] writes both).
fn said(note: &str) -> Option<String> {
    let note: serde_json::Value = serde_json::from_str(note).ok()?;
    let word = |key: &str| {
        note[key]
            .as_str()
            .map(str::trim)
            .filter(|text| !text.is_empty())
    };
    match (word("chose"), word("say")) {
        (Some(chose), Some(say)) => Some(format!("{chose}. {say}")),
        (one, other) => one.or(other).map(str::to_owned),
    }
}

impl Mind for Telling {
    fn decide(&self, request: Request) -> Thinking<'_> {
        let turn = request.view.turn;
        let first = self
            .first
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take();
        if let Some(first) = first {
            first(turn);
        }
        Box::pin(async move {
            let answer = self.mind.decide(request).await?;
            if let Some(note) = answer.note.as_deref().and_then(said) {
                self.notes.keep(turn, &note);
            }
            Ok(answer)
        })
    }

    fn disclosure(&self) -> Disclosure {
        self.mind.disclosure()
    }

    fn end_game(&self, game: &str, seat: u8) {
        self.mind.end_game(game, seat);
    }

    fn reports_stay_here(&self) -> bool {
        self.mind.reports_stay_here()
    }

    fn reports(&self, game: &str, seat: u8) -> Vec<crate::reports::Filed> {
        self.mind.reports(game, seat)
    }

    fn ready(&self) -> Readiness<'_> {
        self.mind.ready()
    }

    fn check(&self) -> Checked<'_> {
        self.mind.check()
    }
}

/// A mind that never answers: it stands at a table for the moment in which
/// the seat is handed to a program outside this one.
pub struct Leaving(pub Disclosure);

impl Mind for Leaving {
    fn decide(&self, _request: Request) -> Thinking<'_> {
        Box::pin(std::future::pending())
    }

    fn disclosure(&self) -> Disclosure {
        self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_latest_notes_are_handed_on_as_plain_lines() {
        let notes = Notes::default();
        assert_eq!(notes.told(), None);
        for turn in 1..=20 {
            notes.keep(turn, &format!("plan\n{turn}"));
            notes.keep(turn, &format!("plan {turn}"));
        }
        notes.keep(21, " \n");
        let told = notes.told().unwrap();
        assert_eq!(told.lines().count(), KEPT);
        assert!(told.starts_with("Turn 5: plan 5\n") && told.ends_with("Turn 20: plan 20"));
        notes.keep(22, &"x".repeat(1000));
        assert!(notes.told().unwrap().lines().last().unwrap().len() < 320);
    }

    #[test]
    fn a_note_says_what_was_chosen_and_why() {
        assert_eq!(
            said(r#"{"chose":"Pass","say":"I keep Shock for the flyer","tokens":null}"#).as_deref(),
            Some("Pass. I keep Shock for the flyer")
        );
        assert_eq!(said(r#"{"plan":"Attack"}"#), None);
        assert_eq!(said("no JSON"), None);
    }
}
