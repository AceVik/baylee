//! What happened to a drafter's pool between two readings.
//!
//! The gateway says what the pool holds, never who chose it. This desk knows
//! which card its player sent, so a card that arrived without that was the
//! house's: while the player looked on, or while they were away.

use baylee_cards::draft::{DraftPhase, DraftTable, DraftView};
use baylee_core::ids::CardIndex;

/// The newest card of the pool.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LastPick {
    /// Which card.
    pub card: CardIndex,
    /// The house took it because the time was up.
    pub house: bool,
}

/// The way through one draft, as this player went it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Journey {
    draft: String,
    seen: usize,
    /// The place in the pool a sent pick will take, and the card.
    sent: Option<(usize, CardIndex)>,
    last: Option<LastPick>,
    away: Vec<CardIndex>,
}

impl Journey {
    /// A pick of `card` was sent for the pack `view` shows.
    pub fn sent(&mut self, view: &DraftView, card: CardIndex) {
        self.sent = Some((view.pool.len(), card));
    }

    /// The gateway refused the pick: whatever lands in its place is not it.
    pub fn refused(&mut self) {
        self.sent = None;
    }

    /// Takes a reading in. `known` is how many cards of this draft an earlier
    /// visit had seen, if one is on record; it only counts for the first.
    /// `watched` is whether the player had the draft before them ever since
    /// the reading before.
    pub fn read(&mut self, table: &DraftTable, known: Option<usize>, watched: bool) {
        let Some(view) = &table.view else {
            return;
        };
        if table
            .room
            .product
            .as_ref()
            .is_some_and(|p| p.kind == baylee_cards::draft::ProductKind::Sealed)
        {
            *self = Self {
                draft: table.room.id.clone(),
                seen: view.pool.len(),
                ..Self::default()
            };
            return;
        }
        let first = self.draft != table.room.id;
        if first {
            *self = Self {
                draft: table.room.id.clone(),
                seen: known.unwrap_or(view.pool.len()).min(view.pool.len()),
                ..Self::default()
            };
        }
        // An older reading that overtook a newer one says nothing new.
        let Some(new) = view.pool.get(self.seen..).filter(|new| !new.is_empty()) else {
            if first {
                self.last = view
                    .pool
                    .last()
                    .map(|&card| LastPick { card, house: false });
            }
            return;
        };
        let mut taken = Vec::new();
        for (place, &card) in new.iter().enumerate() {
            let own = self.sent == Some((self.seen + place, card));
            if !own {
                taken.push(card);
            }
            self.last = Some(LastPick { card, house: !own });
        }
        self.sent = None;
        // One card the clock took before the player's eyes is said where the
        // last pick stands. More than one, or any while they were elsewhere,
        // happened out of sight.
        if first || !watched || taken.len() > 1 {
            self.away.extend(taken);
        }
        self.seen = view.pool.len();
    }

    /// The newest card of the pool, once there is one.
    #[must_use]
    pub const fn last(&self) -> Option<LastPick> {
        self.last
    }

    /// What the house took while nobody was looking, until it is dismissed.
    #[must_use]
    pub fn away(&self) -> &[CardIndex] {
        &self.away
    }

    /// The player read it.
    pub fn dismiss(&mut self) {
        self.away.clear();
    }

    /// What to keep for a visit after this one: the draft, and how much of
    /// its pool this player has seen.
    #[must_use]
    pub fn seen(&self) -> Option<(&str, usize)> {
        (!self.draft.is_empty()).then_some((self.draft.as_str(), self.seen))
    }
}

/// Which way packs go: the first, third and fifth to the left.
#[must_use]
pub const fn passes_left(round: u8) -> bool {
    !round.is_multiple_of(2)
}

/// The chair that gets this pack next. The left neighbour is the next chair.
#[must_use]
pub fn neighbour(view: &DraftView) -> Option<usize> {
    (view.phase == DraftPhase::Picking && view.seats > 1 && view.seat < view.seats).then(|| {
        if passes_left(view.round) {
            (view.seat + 1) % view.seats
        } else {
            (view.seat + view.seats - 1) % view.seats
        }
    })
}

#[cfg(test)]
mod tests;
