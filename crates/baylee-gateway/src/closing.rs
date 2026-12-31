//! What the people are told whose waiting table or draft an administrator
//! closed (`docs/protocol/administration.md` §"A table an administrator
//! closed").
//!
//! A game being played has an engine, which tells its seats why it ends
//! (`GameClosed`). A waiting room and a draft have none, and once they are
//! gone no list names them. So the lobby's listing carries a note for each
//! who sat there, and for nobody else, until [`TOLD_FOR`] has passed. It is
//! held in memory alone.

use std::time::{Duration, Instant};

use parking_lot::Mutex;
use serde::Serialize;

/// How long a note is given out: long enough for a client whose lobby socket
/// just broke to dial again.
const TOLD_FOR: Duration = Duration::from_mins(2);

/// Notes held at once. The client's door lets an administrator close ten
/// tables a minute, the console's any number: past this many the oldest go.
const MOST: usize = 256;

/// A table an administrator closed.
///
/// @description A waiting room or a draft that an administrator of this
/// gateway closed while the caller sat there.
/// @openapi
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub(crate) struct ClosedTable {
    /// @description The id the room or the draft had.
    pub(crate) id: String,
    /// @description The name it had; empty for a room without one.
    pub(crate) name: String,
    /// @description Why, in the administrator's words: one line of at most 200
    /// characters.
    pub(crate) reason: String,
}

struct Note {
    at: Instant,
    table: ClosedTable,
    seated: Vec<String>,
}

/// The notes that are still given out.
#[derive(Default)]
pub(crate) struct Closings(Mutex<Vec<Note>>);

impl Closings {
    /// Tells the accounts `seated` that `table` was closed.
    ///
    /// Called under the lock its table goes under, so that no listing is
    /// without both.
    pub(crate) fn note(&self, table: ClosedTable, seated: Vec<String>) {
        self.note_at(Instant::now(), table, seated);
    }

    /// The tables closed under `account`, in the order they were.
    pub(crate) fn of(&self, account: &str) -> Vec<ClosedTable> {
        self.of_at(Instant::now(), account)
    }

    fn note_at(&self, at: Instant, table: ClosedTable, seated: Vec<String>) {
        let mut notes = self.0.lock();
        notes.retain(|note| at.saturating_duration_since(note.at) < TOLD_FOR);
        if notes.len() >= MOST {
            notes.remove(0);
        }
        notes.push(Note { at, table, seated });
    }

    fn of_at(&self, now: Instant, account: &str) -> Vec<ClosedTable> {
        let mut notes = self.0.lock();
        notes.retain(|note| now.saturating_duration_since(note.at) < TOLD_FOR);
        notes
            .iter()
            .filter(|note| note.seated.iter().any(|who| who == account))
            .map(|note| note.table.clone())
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn table(id: &str) -> ClosedTable {
        ClosedTable {
            id: id.into(),
            name: "Evening".into(),
            reason: "maintenance".into(),
        }
    }

    #[test]
    fn only_who_sat_there_is_told_and_only_for_a_while() {
        let closings = Closings::default();
        let now = Instant::now();
        closings.note_at(now, table("one"), vec!["ava".into(), "bruno".into()]);
        closings.note_at(now, table("two"), vec!["ava".into()]);
        assert_eq!(closings.of_at(now, "ava"), [table("one"), table("two")]);
        assert_eq!(closings.of_at(now, "bruno"), [table("one")]);
        assert!(closings.of_at(now, "clio").is_empty());
        assert!(closings.of_at(now + TOLD_FOR, "ava").is_empty());
        assert!(closings.0.lock().is_empty(), "nothing of them is kept");
    }

    #[test]
    fn no_more_than_so_many_are_held() {
        let closings = Closings::default();
        let now = Instant::now();
        for n in 0..=MOST {
            closings.note_at(now, table(&n.to_string()), vec!["ava".into()]);
        }
        let told = closings.of_at(now, "ava");
        assert_eq!(told.len(), MOST);
        assert_eq!(told[0].id, "1", "the oldest goes first");
        closings.note_at(now + TOLD_FOR, table("next"), vec!["ava".into()]);
        assert_eq!(closings.0.lock().len(), 1, "what is told no longer goes");
    }
}
