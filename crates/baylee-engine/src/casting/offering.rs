//! What a permanent sacrificed for a spell takes off its cost: emerge
//! (CR 702.119a), which goes by its mana value, and offering (CR 702.48),
//! which goes by its mana cost and lets the spell be cast whenever an instant
//! could be.

use super::{SpellAdjustment, timing_allows};
use crate::object::GameObject;
use crate::state::GameState;
use baylee_cards_dsl::{Emerge, FaceDef, KeywordSet};
use baylee_core::ids::PlayerId;
use baylee_core::mana::ManaCost;
use baylee_core::types::TypeSet;

/// What the sacrifice takes off the cost.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Discount {
    /// Generic mana alone: what it is worth for emerge, and how two of them
    /// are compared.
    pub generic: u32,
    /// Mana of each kind, the excess off the generic mana (CR 702.48c).
    mana: ManaCost,
}

impl Discount {
    /// What sacrificing `victim` takes off a spell of `face` cast this way.
    pub(crate) fn of(face: &FaceDef, way: &Emerge, victim: &GameObject) -> Self {
        let victim = victim.characteristics();
        if face.is_offering(way) {
            // An X of a permanent's mana cost is 0 (CR 202.3b).
            Self {
                generic: 0,
                mana: victim.mana_cost.with_x(0),
            }
        } else {
            Self {
                generic: victim.mana_value(),
                mana: ManaCost::ZERO,
            }
        }
    }
}

impl SpellAdjustment {
    /// The adjustment with what a sacrifice takes off the cost.
    pub(crate) fn discounted(mut self, by: Discount) -> Self {
        self.reduction = self.reduction.saturating_add(by.generic);
        self.mana_reduction = self.mana_reduction.combine(&by.mana);
        self
    }
}

/// Whether `face`'s offering lets `player` cast it now: whenever an instant
/// could be cast.
pub(crate) fn in_window(state: &GameState, player: PlayerId, face: &FaceDef) -> bool {
    face.offering.is_some() && timing_allows(state, player, TypeSet::INSTANT, KeywordSet::EMPTY)
}
