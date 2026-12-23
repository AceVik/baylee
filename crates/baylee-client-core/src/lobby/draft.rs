//! Editing one Limited deck, independently of the saved-deck library.

pub mod grid;
pub mod journey;
pub mod pool;
mod shelf;

use super::{Lobby, LobbyRequest};
use baylee_cards::draft::{
    DraftAction, DraftLobby, DraftPhase, DraftRequest, DraftTable, DraftView, MAX_MAIN, MIN_MAIN,
};
use baylee_core::ids::CardIndex;
pub use shelf::SetShelf;

/// Private desk for the latest seated player. The shell resets it when a
/// session ends, and feeds it the snapshot returned by each draft request.
#[derive(Clone, Debug, Default)]
pub struct DraftDesk {
    room: String,
    view: Option<DraftView>,
    main: Vec<CardIndex>,
}

fn pending(view: &DraftView, phase: DraftPhase) -> bool {
    view.phase == phase && view.ready.get(view.seat) == Some(&false)
}

fn progress(view: &DraftView) -> (u8, u8, u8, bool) {
    let phase = match view.phase {
        DraftPhase::Picking => 0,
        DraftPhase::Building => 1,
        DraftPhase::Complete => 2,
    };
    (
        phase,
        view.round,
        view.pick,
        view.ready.get(view.seat) == Some(&true),
    )
}

/// A pick from the pack as it is `shown`: the page can be behind this desk,
/// which also hears what arrives while the player sits at a table. Pass the
/// resulting request through unchanged so it can never target a later pack.
#[must_use]
pub fn pick(shown: &DraftTable, index: usize) -> Option<DraftRequest> {
    let view = shown.view.as_ref()?;
    (pending(view, DraftPhase::Picking) && index < view.pack.len()).then(|| DraftRequest::Act {
        id: shown.room.id.clone(),
        action: DraftAction::Pick {
            round: view.round,
            pick: view.pick,
            index,
        },
    })
}

impl DraftDesk {
    /// Keep edits across polls and other players' submissions. A changed
    /// pool, a new chair or a server-locked deck replaces local edits.
    pub fn sync(&mut self, lobby: &DraftLobby) {
        let Some((id, next)) = lobby
            .current
            .as_ref()
            .and_then(|table| Some((&table.room.id, table.view.as_ref()?)))
        else {
            *self = Self::default();
            return;
        };
        let same = self
            .view
            .as_ref()
            .filter(|prev| self.room == *id && prev.seat == next.seat);
        if same.is_some_and(|prev| progress(next) < progress(prev)) {
            return;
        }
        let keep = same.is_some_and(|prev| {
            pending(prev, DraftPhase::Building)
                && pending(next, DraftPhase::Building)
                && prev.pool == next.pool
                && prev.basics == next.basics
        });
        if !keep {
            self.main.clone_from(&next.main);
        }
        self.room.clone_from(id);
        self.view = Some(next.clone());
    }

    /// The draft this desk is at, empty while there is none.
    #[must_use]
    pub fn room(&self) -> &str {
        &self.room
    }

    /// Main deck in its current order, one index per copy.
    #[must_use]
    pub fn main(&self) -> &[CardIndex] {
        &self.main
    }

    /// Whether this player is still choosing the deck.
    #[must_use]
    pub fn editable(&self) -> bool {
        self.view
            .as_ref()
            .is_some_and(|v| pending(v, DraftPhase::Building))
    }

    /// Whether the deck differs from the one the server registers by itself
    /// once the time is up.
    #[must_use]
    pub fn changed(&self) -> bool {
        let sorted = |deck: &[CardIndex]| {
            let mut deck = deck.to_vec();
            deck.sort_unstable();
            deck
        };
        self.view
            .as_ref()
            .is_some_and(|view| sorted(&self.main) != sorted(&view.main))
    }

    /// Main-deck copies of a card.
    #[must_use]
    pub fn count(&self, card: CardIndex) -> usize {
        self.main.iter().filter(|&&c| c == card).count()
    }

    /// How many more copies can be added, including the land station.
    #[must_use]
    pub fn available(&self, card: CardIndex) -> usize {
        let Some(view) = self
            .view
            .as_ref()
            .filter(|v| pending(v, DraftPhase::Building))
        else {
            return 0;
        };
        let capacity = MAX_MAIN.saturating_sub(self.main.len());
        if view.basics.contains(&card) {
            return capacity;
        }
        let drafted = view.pool.iter().filter(|&&c| c == card).count();
        capacity.min(drafted.saturating_sub(self.count(card)))
    }

    /// Move one copy to the main deck.
    pub fn add(&mut self, card: CardIndex) -> bool {
        if self.available(card) == 0 {
            return false;
        }
        self.main.push(card);
        true
    }

    /// Return one copy to the pool or the land station.
    pub fn remove(&mut self, card: CardIndex) -> bool {
        if self.editable()
            && let Some(at) = self.main.iter().rposition(|&c| c == card)
        {
            self.main.remove(at);
            return true;
        }
        false
    }

    /// Take the deck over from the editor it is built in. The server checks
    /// every copy again, so this holds whatever the editor laid out.
    pub fn compose(&mut self, main: Vec<CardIndex>) {
        if self.editable() {
            self.main = main;
        }
    }

    /// Go on with a deck from before the client was closed. One with a copy
    /// this player did not draft is let go.
    pub fn restore(&mut self, main: Vec<CardIndex>) {
        let Some(view) = self
            .view
            .as_ref()
            .filter(|v| pending(v, DraftPhase::Building))
        else {
            return;
        };
        let copies = |deck: &[CardIndex], card| deck.iter().filter(|&&c| c == card).count();
        let had = |&card: &CardIndex| {
            view.basics.contains(&card) || copies(&main, card) <= copies(&view.pool, card)
        };
        if main.len() <= MAX_MAIN && main.iter().all(had) {
            self.main = main;
        }
    }

    /// Restore the suggested deck without submitting it.
    pub fn reset(&mut self) {
        if let Some(view) = self
            .view
            .as_ref()
            .filter(|v| pending(v, DraftPhase::Building))
        {
            self.main.clone_from(&view.main);
        }
    }

    /// Register the edited main deck once it reaches Limited size.
    #[must_use]
    pub fn submit(&self) -> Option<DraftRequest> {
        (self.editable() && (MIN_MAIN..=MAX_MAIN).contains(&self.main.len())).then(|| {
            DraftRequest::Act {
                id: self.room.clone(),
                action: DraftAction::Submit {
                    main: self.main.clone(),
                },
            }
        })
    }
}

impl Lobby {
    /// Take the authenticated assignment from the draft response. That
    /// match is already live and may not appear in the public listing.
    pub fn draft_seat(&mut self, game_id: &str) -> Option<LobbyRequest> {
        if !self.can_play_online()
            || self.awaiting.is_some()
            || game_id.is_empty()
            || !game_id
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_'))
        {
            return None;
        }
        let request = self.return_to_game(game_id)?;
        self.asked_for = None;
        self.resume_seat(game_id, true);
        self.reclaimed.push(game_id.to_owned());
        Some(request)
    }
}

#[cfg(test)]
mod tests;
