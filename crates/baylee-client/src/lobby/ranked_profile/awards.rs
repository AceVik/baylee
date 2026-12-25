//! The awards Central keeps: the account's own through its session, those of
//! a player whose book is open through their public page.
//!
//! A Central without the question refuses it (`Rejected`), and so does one
//! that knows no such player. Neither says anything about the session: there
//! are no awards to show then, and nothing else changes.

use super::{Book, Inbox, LIFETIME, RETRY, central, delivered};
use baylee_account::Error;
use baylee_client_core::awards::{Awards, Medal, best};
use std::sync::{Mutex, mpsc};

pub(super) type Answer = Result<Awards, Error>;

/// What is held of somebody's awards.
#[derive(Clone, Default, PartialEq, Debug)]
pub(super) struct Collection {
    pub awards: Option<Awards>,
    pub failed: bool,
}

impl Collection {
    /// Takes an answer in and says whether anything changed. A read that did
    /// not come through keeps what stood before.
    pub fn merge(&mut self, answer: Answer) -> bool {
        let before = self.clone();
        self.failed = false;
        match answer {
            Ok(awards) => self.awards = Some(awards),
            Err(Error::Rejected) => self.awards = None,
            Err(_) => self.failed = true,
        }
        before != *self
    }

    /// The one the book on the table is sealed with: the first of those its
    /// first page shows.
    pub fn best(&self) -> Option<Medal> {
        best(&self.awards.as_ref()?.medals, 1).first().copied()
    }
}

/// The awards of the player whose book was opened last.
pub(super) struct Visited {
    pub handle: String,
    pub held: Collection,
    /// No answer has come yet.
    pub first: bool,
    due: f64,
    inbox: Option<Inbox<Answer>>,
}

#[cfg(test)]
impl Visited {
    /// The awards of this player after one answer.
    pub fn answered(handle: &str, answer: Answer) -> Self {
        let mut held = Collection::default();
        held.merge(answer);
        Self {
            handle: handle.to_owned(),
            held,
            first: false,
            due: 0.0,
            inbox: None,
        }
    }
}

/// Reads the awards of whoever's book lies open, unless it is the reader's
/// own.
pub(super) fn visit(book: &mut Book, handle: Option<&str>, now: f64) {
    let handle = handle.filter(|h| super::valid_handle(h) && book.mine.as_deref() != Some(*h));
    let Some(handle) = handle else {
        return;
    };
    if book.visited.as_ref().is_none_or(|v| v.handle != handle) {
        book.visited = Some(Visited {
            handle: handle.to_owned(),
            held: Collection::default(),
            first: true,
            due: 0.0,
            inbox: None,
        });
    }
    let Some(visited) = &mut book.visited else {
        return;
    };
    if let Some(inbox) = &mut visited.inbox {
        let Some(answer) = delivered(inbox, || Err(Error::Unavailable)) else {
            return;
        };
        visited.inbox = None;
        let changed = visited.held.merge(answer);
        if changed || visited.first {
            book.revision = book.revision.wrapping_add(1);
        }
        visited.first = false;
        visited.due = now + if visited.held.failed { RETRY } else { LIFETIME };
    } else if now >= visited.due {
        let (tx, rx) = mpsc::sync_channel(1);
        let who = visited.handle.clone();
        // A thread that cannot start drops the sender, which reads as a
        // failure.
        let _thread = std::thread::Builder::new()
            .name("public-awards-read".into())
            .spawn(move || {
                let answer = central::endpoint()
                    .and_then(|ep| baylee_account::player_awards(&ep, &who))
                    .map(|player| player.awards);
                let _ = tx.send(answer);
            });
        visited.inbox = Some(Mutex::new(rx));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_client_core::awards::MedalKind;
    use baylee_client_core::challenges::api::Tier;

    fn awards(kind: MedalKind, count: u64) -> Awards {
        Awards {
            medals: vec![Medal {
                kind,
                count,
                tier: Some(Tier::Gold),
                next: None,
            }],
            ..Awards::default()
        }
    }

    #[test]
    fn a_failed_read_keeps_the_awards_and_a_refusal_means_there_are_none() {
        let mut held = Collection::default();
        assert!(held.merge(Ok(awards(MedalKind::Weekly, 4))));
        assert!(held.merge(Err(Error::Unavailable)));
        assert!(held.failed && held.awards.is_some());
        assert!(!held.merge(Err(Error::Unavailable)), "nothing new");
        assert!(held.merge(Err(Error::Rejected)));
        assert_eq!(held, Collection::default());
    }

    #[test]
    fn the_highest_metal_seals_the_book_on_the_table() {
        let mut all = awards(MedalKind::EchoesAscents, 9);
        all.medals.insert(
            0,
            Medal {
                kind: MedalKind::Daily,
                count: 3,
                tier: Some(Tier::Bronze),
                next: Some(10),
            },
        );
        let held = Collection {
            awards: Some(all),
            failed: false,
        };
        let best = held.best().map(|medal| (medal.kind, medal.tier));
        assert_eq!(best, Some((MedalKind::EchoesAscents, Some(Tier::Gold))));
        assert_eq!(Collection::default().best(), None);
    }
}
