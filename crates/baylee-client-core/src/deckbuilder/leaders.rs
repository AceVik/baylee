//! The commander's own place, for the builder's list and its numbers.
//!
//! A commander is one of the deck's stored cards ([`DeckBuilder::entries`],
//! [`DeckBuilder::rows`], [`DeckBuilder::counts`]), and the builder draws it
//! in a place of its own above the list. The list, its sections and every
//! number beside them therefore leave out the one copy that leads. A further
//! copy stays in the list: a deck holds one, so the player has to see it.

use super::{Counts, DeckBuilder, Entry, Zone};
use crate::deckled::Led;

impl DeckBuilder {
    /// The copies of a row its list shows: all of them, and one fewer on the
    /// main deck's row a commander stands on ([`Self::commander_row`], the
    /// row its own place draws). At nought the row is not drawn.
    #[must_use]
    pub fn listed(&self, at: usize, zone: Zone) -> u16 {
        let Some(entry) = self.entries(zone).get(at) else {
            return 0;
        };
        let leads = zone == Zone::Main
            && self.is_commander(entry.slot)
            && self.commander_row(entry.slot) == Some(at);
        entry.count.saturating_sub(u16::from(leads))
    }

    /// The copies of a card a zone's list shows, over every printing.
    #[must_use]
    pub fn listed_of(&self, slot: usize, zone: Zone) -> u16 {
        let leads =
            zone == Zone::Main && self.is_commander(slot) && self.commander_row(slot).is_some();
        self.count_of(slot, zone).saturating_sub(u16::from(leads))
    }

    /// The main deck without its commanders: each row the list shows, and the
    /// copies it shows of it.
    pub(super) fn beside_leaders(&self) -> impl Iterator<Item = (&Entry, u16)> {
        self.entries(Zone::Main)
            .iter()
            .enumerate()
            .map(|(at, entry)| (entry, self.listed(at, Zone::Main)))
            .filter(|(_, copies)| *copies > 0)
    }

    /// What the cards beside the commanders add up to: [`Self::counts`]
    /// without them.
    #[must_use]
    pub fn library_counts(&self) -> Counts {
        Counts {
            side: self.counts().side,
            ..self.tally(self.beside_leaders())
        }
    }

    /// Coloured mana symbols in the commanders' own costs, in `WUBRG` order.
    /// [`Self::pips`] leaves them out, and the library has to pay them all
    /// the same: a colour only a commander asks for is still one to have
    /// sources of.
    #[must_use]
    pub fn leader_pips(&self) -> [u16; 5] {
        self.pips_of(self.commanders().iter().map(|slot| (*slot, 1)))
    }

    /// The deck's size as its player reads it. A commander the rows do not
    /// hold leads the deck all the same, and is counted here as the server
    /// seats it.
    #[must_use]
    pub fn led(&self) -> Led {
        Led {
            cards: self.library_counts().main,
            leaders: u32::try_from(self.commanders().len()).unwrap_or(u32::MAX),
        }
    }
}
