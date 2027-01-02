//! Shortlist from the player's actual filtered pool. The assistant never
//! names a slot or supplies text for the card face.

use super::{CardProfile, DeckBuilder, Goal, ROLE_CARD_DRAW, Zone, definition};
use baylee_cards::formats;
use baylee_cards_dsl::CardDef;
use baylee_cardtext::{Legality, ListStatus};
use baylee_core::color::Color;

/// Bound the work even on an unrestricted answer such as `is:playable`.
const SCAN: usize = 64;

impl Goal {
    fn fits(self, card: &CardProfile) -> bool {
        if card.land {
            return self == Self::Land && !card.enters_tapped;
        }
        match self {
            Self::Land => false,
            Self::Early => card.mana_value <= 2,
            Self::Answers => card.mana_value <= 3 && card.is_interaction(),
            Self::Ramp => card.mana_value <= 3 && card.is_ramp(),
            Self::Draw => card.mana_value <= 3 && card.roles & ROLE_CARD_DRAW != 0,
        }
    }
}

impl DeckBuilder {
    fn example_definition(
        &self,
        slot: usize,
        colours: Option<[bool; 5]>,
    ) -> Option<&'static CardDef> {
        let row = self.card(slot)?;
        if self.limited().is_some()
            || self.count_of(slot, Zone::Main) > 0
            || self.count_of(slot, Zone::Side) > 0
            || !self.fits_format(slot)
        {
            return None;
        }
        let def = definition(row)?;
        if let Some(colours) = colours
            && Color::ALL
                .into_iter()
                .zip(colours)
                .any(|(colour, allowed)| !allowed && def.color_identity.contains(colour))
        {
            return None;
        }
        Some(def)
    }

    /// Whether a card may be proposed for this deck: one a game takes, not
    /// blocked here, not banned by the deck's list, and legal in its format
    /// as far as that is known.
    fn fits_format(&self, slot: usize) -> bool {
        self.fits(slot, false)
    }

    /// The same for a card that replaces another. Offline no legality is known
    /// at all, and then any card may be one.
    pub(in crate::deckbuilder) fn may_replace(&self, slot: usize) -> bool {
        self.fits(slot, self.pool_facts.is_none())
    }

    fn fits(&self, slot: usize, unknown: bool) -> bool {
        let Some(row) = self.card(slot) else {
            return false;
        };
        let Some(def) = definition(row) else {
            return false;
        };
        if self.blocked(row.index).is_some()
            || self
                .list()
                .is_some_and(|list| list.rules.status(&row.oracle_id) == Some(ListStatus::Banned))
        {
            return false;
        }
        let format = self.held_format();
        if format == formats::FREEFORM {
            return true;
        }
        match formats::card_legality(def.index, format, self.pool_facts.as_deref()) {
            None => unknown,
            Some(Legality::NotLegal) => false,
            Some(Legality::Banned) => self.list().is_some(),
            Some(_) => true,
        }
    }

    /// Up to two new cards matching the chosen role in the current result
    /// order. Only run when a checked reply lands, never on a frame tick.
    #[must_use]
    pub fn advisor_examples(&self, goal: Goal) -> Vec<usize> {
        let colours = self.advisor_colours();
        self.results()
            .iter()
            .take(SCAN)
            .copied()
            .filter(|&slot| {
                self.example_definition(slot, colours)
                    .is_some_and(|def| goal.fits(&CardProfile::from_def(def)))
            })
            .take(2)
            .collect()
    }

    /// Recheck a shortlist after edits without profiling the pool again.
    /// Slots are valid for one pool revision only.
    #[must_use]
    pub fn current_examples(&self, revision: u64, slots: &[usize]) -> Vec<usize> {
        if revision != self.pool_revision() || slots.is_empty() {
            return Vec::new();
        }
        let colours = self.advisor_colours();
        slots
            .iter()
            .take(2)
            .copied()
            .filter(|&slot| {
                self.results().iter().take(SCAN).any(|&at| at == slot)
                    && self.example_definition(slot, colours).is_some()
            })
            .collect()
    }
}
